//! Files that users add to the app: looks, camera profiles, lens profiles, color profiles,
//! plugins, and logos for watermarks.
//!
//! The modules below import and keep each kind. This file puts them into backups, because photos
//! need them to look the same on another computer.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{ErrorKind, Read, Write};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use flate2::Compression;
use flate2::read::MultiGzDecoder;
use flate2::write::GzEncoder;
use lumenark_catalog::{Catalog, ExtraFile};
use lumenark_core::{EditGraph, Layer, LayerType};
use lumenark_image::{effect_problem, look_file_problem};
use tracing::warn;

use crate::error::ServiceError;
use crate::export::watermark;

pub(crate) mod color_profiles;
mod lens_profiles;
pub(crate) mod look_library;
mod plugins;
mod profile_check;

pub use lens_profiles::{
    CheckedLensProfiles, LensProfileImportReport, LensProfileLibrary, MAX_INPUT_BYTES,
    MAX_LIBRARY_FILES, MAX_LIBRARY_XML_BYTES, MAX_XML_BYTES,
};
pub use look_library::{CheckedLook, ImportedLook, LookFileKind, LookLibrary, LookPreviews};
pub use plugins::{InstalledPlugin, Plugins, UnusableFile, new_effect};
pub use profile_check::ProfileCheck;

/// Start of the names in a backup.
const LOOKS: &str = "looks/";
const LENS_PROFILES: &str = "lens-profiles/";
const PLUGINS: &str = "plugins/";
const LOGOS: &str = "logos/";
const PACKED: &str = ".gz";
/// Much more than any file has. A damaged backup must not fill the memory.
const MAX_SIZE: u64 = 256 << 20;
/// Aggregate bounds for looks and plugins in a backup, so a crafted backup cannot
/// exhaust memory with many highly-compressed entries (CWE-409).
const MAX_ADDON_FILES: usize = 1024;
const MAX_ADDON_TOTAL_BYTES: u64 = 256 << 20;

/// Folders with files that the user added to the app.
#[derive(Debug, Clone)]
pub struct AddOns {
    pub looks: PathBuf,
    pub lens_profiles: PathBuf,
    pub plugins: PathBuf,
    /// For watermarks.
    pub logos: PathBuf,
}

/// One failure in an add-on restore report. Raw names stay data; the two
/// list failures are stable domain identities so the app never has to match
/// their English display text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AddOnFailure {
    /// A raw look, profile, plugin, ICC, or archive name/token.
    Raw(String),
    /// The index/list of looks could not be read or saved.
    LookList,
    /// The list of plugins that are switched off could not be saved.
    PluginDisabledList,
}

/// What happened to looks, camera profiles, lens profiles, and plugins when a backup was restored.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RestoredAddOns {
    /// Aggregate how many were added, across looks, profiles, plugins, and ICC files.
    /// Those that were there before stay as they are. This is not a per-kind count;
    /// the app must not infer per-kind structure from it.
    pub added: usize,
    /// Raw names/tokens and stable list-failure identities for items that
    /// were damaged in the backup or could not be written.
    pub failed: Vec<AddOnFailure>,
    /// Names of plugins that are installed in another version, which stays.
    pub other_versions: Vec<String>,
    /// What photos use, but is not there.
    pub missing: Vec<MissingAddOn>,
}

/// Something that photos use, but that is not on this computer.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct MissingAddOn {
    pub kind: AddOnKind,
    pub name: String,
    pub photo_count: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum AddOnKind {
    Look,
    CameraProfile,
    Plugin,
}

impl AddOnKind {
    /// Stable, language-neutral key for the app boundary.
    pub fn key(self) -> &'static str {
        match self {
            Self::Look => "look",
            Self::CameraProfile => "camera-profile",
            Self::Plugin => "plugin",
        }
    }

    /// Legacy English display name. New UI code uses `key()` and the app catalog.
    pub fn name(self) -> &'static str {
        match self {
            Self::Look => "Look",
            Self::CameraProfile => "Camera profile",
            Self::Plugin => "Plugin",
        }
    }
}

/// The content of files by name.
pub(crate) type Files = BTreeMap<String, Vec<u8>>;

impl AddOns {
    /// Everything for a backup. Compressed, because color tables are long texts.
    pub(crate) fn read(&self) -> Result<Vec<ExtraFile>, ServiceError> {
        let looks = look_library::stored_files(&self.looks)?;
        // Lens profiles return the exact bytes that were validated, not paths to read again.
        let profiles = LensProfileLibrary::stored_files(&self.lens_profiles)?;
        let plugins = plugins::stored_files(&self.plugins)?;
        let read_path =
            |folder: &'static str, path: PathBuf| -> Result<Option<ExtraFile>, ServiceError> {
                let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
                    return Ok(None);
                };
                let content = match std::fs::read(&path) {
                    Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
                    content => content?,
                };
                Ok(Some(ExtraFile {
                    name: format!("{folder}{name}{PACKED}"),
                    content: pack(&content)?,
                }))
            };
        let mut files = Vec::new();
        for path in looks {
            if let Some(file) = read_path(LOOKS, path)? {
                files.push(file);
            }
        }
        for (name, content) in profiles {
            files.push(ExtraFile {
                name: format!("{LENS_PROFILES}{name}{PACKED}"),
                content: pack(&content)?,
            });
        }
        for path in plugins {
            if let Some(file) = read_path(PLUGINS, path)? {
                files.push(file);
            }
        }
        for path in watermark::stored_logos(&self.logos)? {
            if let Some(file) = read_path(LOGOS, path)? {
                files.push(file);
            }
        }
        Ok(files)
    }

    /// When something was added or changed the last time.
    pub(crate) fn modified(&self) -> Option<SystemTime> {
        let lists = [
            self.looks.join(look_library::INDEX),
            self.plugins.join(plugins::DISABLED),
        ];
        let paths = [&self.looks, &self.lens_profiles, &self.plugins, &self.logos]
            .into_iter()
            .chain(&lists);
        paths
            .filter_map(|path| path.metadata().ok()?.modified().ok())
            .max()
    }

    /// Add what is in a backup and not on this computer. Nothing is replaced or removed, so this
    /// is safe even if the user wants to keep the settings. `with_settings` also restores the
    /// camera profiles for new photos.
    pub(crate) fn restore(&self, files: &[ExtraFile], with_settings: bool) -> RestoredAddOns {
        let mut report = RestoredAddOns::default();
        let looks = unpack_all(
            files,
            LOOKS,
            &mut report,
            MAX_ADDON_TOTAL_BYTES,
            MAX_ADDON_FILES,
        );
        if !looks.is_empty() {
            LookLibrary::load(self.looks.clone()).restore(&looks, with_settings, &mut report);
        }
        let profiles = unpack_all_limited(
            files,
            LENS_PROFILES,
            &mut report,
            MAX_LIBRARY_XML_BYTES,
            MAX_LIBRARY_FILES,
        );
        if !profiles.is_empty() {
            let mut library = LensProfileLibrary::load(self.lens_profiles.clone());
            library.restore(profiles, &mut report);
        }
        let plugins = unpack_all(
            files,
            PLUGINS,
            &mut report,
            MAX_ADDON_TOTAL_BYTES,
            MAX_ADDON_FILES,
        );
        if !plugins.is_empty() {
            Plugins::load(self.plugins.clone()).restore(plugins, &mut report);
        }
        let logos = unpack_all(
            files,
            LOGOS,
            &mut report,
            MAX_ADDON_TOTAL_BYTES,
            MAX_ADDON_FILES,
        );
        watermark::restore_logos(&self.logos, &logos, &mut report);
        report
    }

    /// What photos of a catalog use, but is not there.
    pub(crate) fn missing(&self, catalog: &Path) -> Result<Vec<MissingAddOn>, ServiceError> {
        let catalog = Catalog::open(catalog)?;
        // By what identifies them, because different ones can have the same name.
        let mut missing: BTreeMap<_, MissingAddOn> = BTreeMap::new();
        let mut plugins = None;
        for image in catalog.list_images()? {
            let (_, graph) = catalog.get_image(image.id)?;
            for (kind, id, name) in used_by(&graph) {
                let is_missing = match kind {
                    AddOnKind::Plugin => !plugins
                        .get_or_insert_with(|| plugins::ids(&self.plugins))
                        .contains(&id),
                    AddOnKind::Look | AddOnKind::CameraProfile => look_file_problem(&id).is_some(),
                };
                if is_missing {
                    let add_on = missing.entry((kind, id)).or_insert(MissingAddOn {
                        kind,
                        name,
                        photo_count: 0,
                    });
                    add_on.photo_count += 1;
                }
            }
        }
        let mut missing: Vec<_> = missing.into_values().collect();
        missing.sort();
        Ok(missing)
    }
}

/// Names of the looks, camera profiles, and plugins that these edits need, but this computer does
/// not have. The photo looks different without them.
pub fn missing_add_ons(graph: &EditGraph) -> Vec<String> {
    let is_missing = |kind: AddOnKind, id: &str| match kind {
        AddOnKind::Plugin => effect_problem(id).is_some(),
        AddOnKind::Look | AddOnKind::CameraProfile => look_file_problem(id).is_some(),
    };
    let used = used_by(graph).into_iter();
    let missing = used.filter(|(kind, id, _)| is_missing(*kind, id));
    missing.map(|(_, _, name)| name).collect()
}

/// The kinds, IDs, and names of everything that the edits of a photo need. Each of them once.
fn used_by(graph: &EditGraph) -> BTreeSet<(AddOnKind, String, String)> {
    fn add_plugins(layers: &[Layer], used: &mut BTreeSet<(AddOnKind, String, String)>) {
        for layer in layers {
            if let LayerType::Effect(effect) = &layer.layer_type {
                let (id, name) = (effect.plugin.clone(), effect.name.clone());
                used.insert((AddOnKind::Plugin, id, name));
            }
            add_plugins(layer.children(), used);
        }
    }

    let mut used = BTreeSet::new();
    if let Some(look) = &graph.look
        && let Some(file) = look.file()
    {
        used.insert((AddOnKind::Look, file.to_string(), look.name.clone()));
    }
    if let Some(file) = graph.profile.file() {
        let name = graph.profile.name().to_string();
        used.insert((AddOnKind::CameraProfile, file.to_string(), name));
    }
    add_plugins(&graph.layers, &mut used);
    used
}

/// Write a file completely or not at all, for example if the disk is full.
pub(crate) fn write_whole(path: &Path, content: &[u8]) -> std::io::Result<()> {
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let temporary = path.with_extension("part");
    let written =
        std::fs::write(&temporary, content).and_then(|()| std::fs::rename(&temporary, path));
    written.inspect_err(|_| {
        // Fails if it could not be created.
        let _ = std::fs::remove_file(&temporary);
    })
}

pub(crate) fn pack(content: &[u8]) -> std::io::Result<Vec<u8>> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::fast());
    encoder.write_all(content)?;
    encoder.finish()
}

pub(crate) fn unpack(content: &[u8]) -> std::io::Result<Vec<u8>> {
    unpack_limited(content, MAX_SIZE)
}

/// Decode every gzip member and reject trailing data, with a bound on the output.
pub(crate) fn unpack_limited(content: &[u8], limit: u64) -> std::io::Result<Vec<u8>> {
    let mut unpacked = Vec::new();
    let mut decoder = MultiGzDecoder::new(content).take(limit.saturating_add(1));
    decoder.read_to_end(&mut unpacked)?;
    if unpacked.len() as u64 > limit {
        return Err(ErrorKind::FileTooLarge.into());
    }
    Ok(unpacked)
}

/// All files of a folder in the backup, with aggregate bounds on total bytes and
/// entry count so a crafted backup cannot exhaust memory (CWE-409).
fn unpack_all(
    files: &[ExtraFile],
    folder: &str,
    report: &mut RestoredAddOns,
    total_limit: u64,
    file_limit: usize,
) -> Files {
    let mut unpacked = Files::new();
    let mut total = 0u64;
    let mut count = 0usize;
    for file in files {
        let name = file.name.strip_prefix(folder);
        let Some(name) = name.and_then(|name| name.strip_suffix(PACKED)) else {
            continue;
        };
        if count >= file_limit {
            // Looks are reported with their own names.
            if folder == PLUGINS || folder == LOGOS {
                report.failed.push(AddOnFailure::Raw(name.to_string()));
            }
            break;
        }
        count += 1;
        let remaining = total_limit.saturating_sub(total);
        match unpack_limited(&file.content, remaining) {
            Ok(content) => {
                total = total.saturating_add(content.len() as u64);
                unpacked.insert(name.to_string(), content);
            }
            Err(e) => {
                warn!(name, error = %e, "The backup contains a damaged file");
                // Looks are reported with their own names.
                if folder == PLUGINS || folder == LOGOS {
                    report.failed.push(AddOnFailure::Raw(name.to_string()));
                }
                if e.kind() == ErrorKind::FileTooLarge {
                    break;
                }
            }
        }
    }
    unpacked
}

/// All files of one size-bounded folder. The total includes every decoded member.
fn unpack_all_limited(
    files: &[ExtraFile],
    folder: &str,
    report: &mut RestoredAddOns,
    total_limit: u64,
    file_limit: usize,
) -> Files {
    let mut unpacked = Files::new();
    let mut total = 0u64;
    let mut count = 0usize;
    for file in files {
        let name = file.name.strip_prefix(folder);
        let Some(name) = name.and_then(|name| name.strip_suffix(PACKED)) else {
            continue;
        };
        if count >= file_limit {
            report.failed.push(AddOnFailure::Raw(name.to_string()));
            break;
        }
        count += 1;
        let remaining = total_limit.saturating_sub(total);
        match unpack_limited(&file.content, remaining) {
            Ok(content) => {
                total = total.saturating_add(content.len() as u64);
                unpacked.insert(name.to_string(), content);
            }
            Err(e) => {
                warn!(name, error = %e, "The backup contains a damaged file");
                report.failed.push(AddOnFailure::Raw(name.to_string()));
                if e.kind() == ErrorKind::FileTooLarge {
                    break;
                }
            }
        }
    }
    unpacked
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)] // clippy.toml only exempts #[test] functions

    use super::*;

    fn files() -> Vec<ExtraFile> {
        ["a", "b"]
            .into_iter()
            .map(|name| ExtraFile {
                name: format!("lens-profiles/{name}.gz"),
                content: pack(b"1234").unwrap(),
            })
            .collect()
    }

    #[test]
    fn add_on_kind_keys_keep_legacy_english_names() {
        for (value, key, name) in [
            (AddOnKind::Look, "look", "Look"),
            (AddOnKind::CameraProfile, "camera-profile", "Camera profile"),
            (AddOnKind::Plugin, "plugin", "Plugin"),
        ] {
            assert_eq!(value.key(), key);
            assert_eq!(value.name(), name);
        }
        assert_ne!(
            AddOnFailure::LookList,
            AddOnFailure::Raw("the list of looks".into())
        );
    }

    #[test]
    fn test_missing_add_ons() {
        let mut graph = EditGraph::new(lumenark_core::ImageId::new());
        assert!(missing_add_ons(&graph).is_empty());
        graph.look = Some(lumenark_core::CreativeLook::new(
            "Old film",
            lumenark_core::LookStyle::Table {
                file: "a file that is on no computer".into(),
            },
        ));
        assert_eq!(missing_add_ons(&graph), ["Old film"]);
    }

    #[test]
    fn limited_unpack_enforces_total_bytes_and_file_count() {
        let mut report = RestoredAddOns::default();
        let unpacked = unpack_all_limited(&files(), "lens-profiles/", &mut report, 5, 10);
        assert_eq!(unpacked.len(), 1);
        assert_eq!(report.failed.len(), 1);

        let mut report = RestoredAddOns::default();
        let unpacked = unpack_all_limited(&files(), "lens-profiles/", &mut report, 100, 1);
        assert_eq!(unpacked.len(), 1);
        assert_eq!(report.failed.len(), 1);
    }

    fn two_files(folder: &str) -> Vec<ExtraFile> {
        ["a", "b"]
            .into_iter()
            .map(|name| ExtraFile {
                name: format!("{folder}{name}.gz"),
                content: pack(b"1234").unwrap(),
            })
            .collect()
    }

    #[test]
    fn unpack_all_enforces_total_bytes_and_file_count() {
        for folder in [PLUGINS, LOGOS] {
            // Total bytes bound: only the first file fits in 5 bytes.
            let mut report = RestoredAddOns::default();
            let unpacked = unpack_all(&two_files(folder), folder, &mut report, 5, 10);
            assert_eq!(unpacked.len(), 1);
            assert_eq!(report.failed.len(), 1);

            // File count bound: only the first file is accepted.
            let mut report = RestoredAddOns::default();
            let unpacked = unpack_all(&two_files(folder), folder, &mut report, 100, 1);
            assert_eq!(unpacked.len(), 1);
            assert_eq!(report.failed.len(), 1);
        }
    }

    #[test]
    fn unpack_all_does_not_report_look_failures() {
        // Looks are reported with their own names by LookLibrary::restore,
        // so unpack_all must not push look failures into the report.
        let look_files: Vec<ExtraFile> = ["a", "b"]
            .into_iter()
            .map(|name| ExtraFile {
                name: format!("looks/{name}.gz"),
                content: pack(b"1234").unwrap(),
            })
            .collect();

        let mut report = RestoredAddOns::default();
        let unpacked = unpack_all(&look_files, LOOKS, &mut report, 5, 10);
        assert_eq!(unpacked.len(), 1);
        assert_eq!(report.failed.len(), 0);
    }
}
