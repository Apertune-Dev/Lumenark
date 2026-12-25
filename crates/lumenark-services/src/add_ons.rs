//! Looks, camera profiles, and plugins in backups. Photos need them to look the same on another
//! computer.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{ErrorKind, Read, Write};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use flate2::Compression;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use lumenark_catalog::{Catalog, ExtraFile};
use lumenark_core::{EditGraph, Layer, LayerType};
use lumenark_image::look_file_problem;
use tracing::warn;

use crate::error::ServiceError;
use crate::look_library::{self, LookLibrary};
use crate::plugins::{self, Plugins};

/// Start of the names in a backup.
const LOOKS: &str = "looks/";
const PLUGINS: &str = "plugins/";
const PACKED: &str = ".gz";
/// Much more than any file has. A damaged backup must not fill the memory.
const MAX_SIZE: u64 = 256 << 20;

/// Folders with files that the user added to the app.
#[derive(Debug, Clone)]
pub struct AddOns {
    pub looks: PathBuf,
    pub plugins: PathBuf,
}

/// What happened to looks, camera profiles, and plugins when a backup was restored.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RestoredAddOns {
    /// How many were added. Those that were there before stay as they are.
    pub added: usize,
    /// Names of those that are damaged in the backup, or that could not be written.
    pub failed: Vec<String>,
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
        let plugins = plugins::stored_files(&self.plugins)?;
        let looks = looks.into_iter().map(|path| (LOOKS, path));
        let mut files = Vec::new();
        for (folder, path) in looks.chain(plugins.into_iter().map(|path| (PLUGINS, path))) {
            let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
                continue;
            };
            let content = match std::fs::read(&path) {
                Err(e) if e.kind() == ErrorKind::NotFound => continue,
                content => content?,
            };
            files.push(ExtraFile {
                name: format!("{folder}{name}{PACKED}"),
                content: pack(&content)?,
            });
        }
        Ok(files)
    }

    /// When something was added or changed the last time.
    pub(crate) fn modified(&self) -> Option<SystemTime> {
        let lists = [
            self.looks.join(look_library::INDEX),
            self.plugins.join(plugins::DISABLED),
        ];
        let paths = [&self.looks, &self.plugins].into_iter().chain(&lists);
        paths
            .filter_map(|path| path.metadata().ok()?.modified().ok())
            .max()
    }

    /// Add what is in a backup and not on this computer. Nothing is replaced or removed, so this
    /// is safe even if the user wants to keep the settings. `with_settings` also restores the
    /// camera profiles for new photos.
    pub(crate) fn restore(&self, files: &[ExtraFile], with_settings: bool) -> RestoredAddOns {
        let mut report = RestoredAddOns::default();
        let looks = unpack_all(files, LOOKS, &mut report);
        if !looks.is_empty() {
            LookLibrary::load(self.looks.clone()).restore(&looks, with_settings, &mut report);
        }
        let plugins = unpack_all(files, PLUGINS, &mut report);
        if !plugins.is_empty() {
            Plugins::load(self.plugins.clone()).restore(plugins, &mut report);
        }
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
    let mut unpacked = Vec::new();
    let mut decoder = GzDecoder::new(content).take(MAX_SIZE + 1);
    decoder.read_to_end(&mut unpacked)?;
    if unpacked.len() as u64 > MAX_SIZE {
        return Err(ErrorKind::FileTooLarge.into());
    }
    Ok(unpacked)
}

/// All files of a folder in the backup.
fn unpack_all(files: &[ExtraFile], folder: &str, report: &mut RestoredAddOns) -> Files {
    let mut unpacked = Files::new();
    for file in files {
        let name = file.name.strip_prefix(folder);
        let Some(name) = name.and_then(|name| name.strip_suffix(PACKED)) else {
            continue;
        };
        match unpack(&file.content) {
            Ok(content) => {
                unpacked.insert(name.to_string(), content);
            }
            Err(e) => {
                warn!(name, error = %e, "The backup contains a damaged file");
                // Looks are reported with their own names.
                if folder == PLUGINS {
                    report.failed.push(name.to_string());
                }
            }
        }
    }
    unpacked
}
