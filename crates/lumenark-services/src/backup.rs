//! Backups of the catalog: when to offer them, which ones to keep, and restoring.
//!
//! A backup is a complete catalog that also contains the settings and presets of the app, and the
//! looks, camera profiles, plugins, and ICC files of the user. Its name says when and why it was created, so
//! nothing else has to be stored, and backups can be moved or deleted at any time.

use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use chrono::{DateTime, NaiveDateTime, TimeDelta, Utc};
use lumenark_catalog::{
    ExtraFile, check_catalog, copy_catalog, extra_files, image_count, is_intact, last_change,
    needs_update, replace_catalog,
};
use serde::{Deserialize, Serialize};
use tracing::{info, warn};

use crate::add_ons::color_profiles::{self, RestoredProfiles};
use crate::add_ons::{AddOnFailure, AddOns, RestoredAddOns};
use crate::error::ServiceError;

mod recovery;

pub use recovery::{RepairOutcome, UsableBackup};

/// How many backups from before an update to keep, so that the user can go back to an older version.
const KEPT_BEFORE_UPDATE: usize = 3;
const EXTENSION: &str = "lumcat";
const PREFIX: &str = "catalog-";
/// In UTC, so that names stay in order when the clocks change.
const TIME: &str = "%Y-%m-%d-%H%M%S";

/// Settings for backups when the app closes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct BackupSettings {
    pub interval: BackupInterval,
    /// How many backups to keep, without those that the user created in the window for them.
    pub keep: usize,
    /// `None` is a folder next to the catalog.
    pub folder: Option<PathBuf>,
}

impl Default for BackupSettings {
    fn default() -> Self {
        Self {
            interval: BackupInterval::Always,
            keep: 10,
            folder: None,
        }
    }
}

impl BackupSettings {
    /// Fewer could leave only backups of a catalog that already has the problem.
    pub const KEEP_RANGE: std::ops::RangeInclusive<usize> = 3..=100;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
/// How often to ask for a backup when the app closes.
pub enum BackupInterval {
    Always,
    Daily,
    Weekly,
    Never,
}

impl BackupInterval {
    pub const ALL: [Self; 4] = [Self::Always, Self::Daily, Self::Weekly, Self::Never];

    /// Stable, language-neutral key for the app boundary.
    pub fn key(self) -> &'static str {
        match self {
            Self::Always => "always",
            Self::Daily => "daily",
            Self::Weekly => "weekly",
            Self::Never => "never",
        }
    }

    /// Legacy English display name. New UI code uses `key()` and the app catalog.
    pub fn name(self) -> &'static str {
        match self {
            Self::Always => "Every time",
            Self::Daily => "Once a day",
            Self::Weekly => "Once a week",
            Self::Never => "Never",
        }
    }

    fn length(self) -> Option<TimeDelta> {
        match self {
            Self::Always => Some(TimeDelta::zero()),
            Self::Never => None,
            Self::Daily => Some(TimeDelta::days(1)),
            Self::Weekly => Some(TimeDelta::weeks(1)),
        }
    }
}

/// Why a backup was created.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackupKind {
    /// The user agreed to it when the app closed.
    OnExit,
    /// Created in the window for backups. Never deleted by the app.
    Manual,
    BeforeRestore,
    /// A newer version of the app changes the format of the catalog or of saved edits. Not deleted because of newer
    /// backups of other kinds, which older versions cannot open.
    BeforeUpdate,
}

impl BackupKind {
    const ALL: [Self; 4] = [
        Self::OnExit,
        Self::Manual,
        Self::BeforeRestore,
        Self::BeforeUpdate,
    ];

    /// Stable, language-neutral key for the app boundary.
    pub fn key(self) -> &'static str {
        match self {
            Self::OnExit => "on-exit",
            Self::Manual => "manual",
            Self::BeforeRestore => "before-restore",
            Self::BeforeUpdate => "before-update",
        }
    }

    /// Legacy English display name. New UI code uses `key()` and the app catalog.
    pub fn name(self) -> &'static str {
        match self {
            Self::OnExit => "When closing",
            Self::Manual => "Manual",
            Self::BeforeRestore => "Before restoring",
            Self::BeforeUpdate => "Before an update",
        }
    }

    fn in_file_name(self) -> &'static str {
        match self {
            // The first backups were created without asking.
            Self::OnExit => "automatic",
            Self::Manual => "manual",
            Self::BeforeRestore => "before-restore",
            Self::BeforeUpdate => "before-update",
        }
    }
}

/// An existing backup.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupFile {
    pub path: PathBuf,
    pub created: DateTime<Utc>,
    pub kind: BackupKind,
    /// In bytes.
    pub size: u64,
}

impl BackupFile {
    /// `None` if it is not a backup. Files with other names are never touched.
    fn read(path: PathBuf) -> Option<Self> {
        let name = path.file_name()?.to_str()?;
        let name = name.strip_suffix(EXTENSION)?.strip_suffix('.')?;
        let (kind, name) = BackupKind::ALL.into_iter().find_map(|kind| {
            let rest = name.strip_suffix(kind.in_file_name())?;
            Some((kind, rest.strip_suffix('-')?))
        })?;
        let time = NaiveDateTime::parse_from_str(name.strip_prefix(PREFIX)?, TIME).ok()?;
        let metadata = path.metadata().ok()?;
        metadata.is_file().then(|| Self {
            created: time.and_utc(),
            kind,
            size: metadata.len(),
            path,
        })
    }
}

/// What happened when a backup was restored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestoreReport {
    pub image_count: usize,
    /// Where the damaged catalog is, if it was one.
    pub damaged: Option<PathBuf>,
    pub settings: RestoredSettings,
    pub add_ons: RestoredAddOns,
}

/// What happened to the settings and presets when a backup was restored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RestoredSettings {
    /// They are still the ones from before, as the user wanted.
    Kept,
    /// The backup does not contain any usable ones.
    Missing,
    Restored,
    /// Some or all of them could not be written. The string is a raw I/O
    /// diagnostic, not app-owned translatable prose; the app keeps it as
    /// technical details at its display boundary.
    Failed(String),
}

/// Files of the app that belong into a backup.
#[derive(Debug, Clone)]
pub struct AppFiles {
    pub settings: PathBuf,
    pub presets: PathBuf,
    pub export_presets: PathBuf,
    pub import_presets: PathBuf,
    pub layer_templates: PathBuf,
    pub settings_profiles: PathBuf,
    pub themes: PathBuf,
    pub add_ons: AddOns,
    /// Folder for restored ICC files.
    pub color_profiles: PathBuf,
}

impl AppFiles {
    /// Names in the backup, which do not depend on the system.
    fn named(&self) -> [(&'static str, &Path); 7] {
        [
            ("settings.json", &self.settings),
            ("presets.json", &self.presets),
            ("export-presets.json", &self.export_presets),
            ("import-presets.json", &self.import_presets),
            ("layer-templates.json", &self.layer_templates),
            ("settings-profiles.json", &self.settings_profiles),
            ("themes.json", &self.themes),
        ]
    }

    fn read(&self) -> Result<Vec<ExtraFile>, ServiceError> {
        let mut files = Vec::new();
        for (name, path) in self.named() {
            match std::fs::read(path) {
                Ok(content) => files.push(ExtraFile {
                    name: name.into(),
                    content,
                }),
                Err(e) if e.kind() == ErrorKind::NotFound => {}
                Err(e) => return Err(e.into()),
            }
        }
        files.extend(color_profiles::collect(&files)?);
        files.extend(self.add_ons.read()?);
        Ok(files)
    }

    /// Replace the files with those of a backup. The current ones are kept as `*.previous.json`,
    /// because there is no backup of them if the catalog is damaged.
    fn restore(&self, files: &[ExtraFile], profiles: &RestoredProfiles) -> RestoredSettings {
        let mut result = RestoredSettings::Missing;
        for (name, path) in self.named() {
            let Some(file) = files.iter().find(|file| file.name == name) else {
                continue;
            };
            // The app would use defaults instead.
            let Ok(content) = serde_json::from_slice::<serde_json::Value>(&file.content) else {
                warn!(name, "The backup contains a damaged file");
                continue;
            };
            let updated = profiles
                .are_used()
                .then(|| serde_json::to_vec_pretty(&profiles.update(content)));
            let replaced = match updated {
                Some(updated) => updated
                    .map_err(std::io::Error::from)
                    .and_then(|content| replace_file(path, &content)),
                None => replace_file(path, &file.content),
            };
            if let Err(e) = replaced {
                return RestoredSettings::Failed(e.to_string());
            }
            result = RestoredSettings::Restored;
        }
        result
    }
}

fn replace_file(path: &Path, content: &[u8]) -> std::io::Result<()> {
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    if path.exists() {
        std::fs::copy(path, path.with_extension("previous.json"))?;
    }
    let partial = path.with_extension("partial");
    std::fs::write(&partial, content)?;
    std::fs::rename(partial, path)
}

/// The backups of one catalog.
#[derive(Debug, Clone)]
pub struct Backups {
    catalog: PathBuf,
    files: AppFiles,
    folder: PathBuf,
}

impl Backups {
    pub fn new(catalog: PathBuf, files: AppFiles, settings: &BackupSettings) -> Self {
        let folder = settings.folder.clone();
        let folder = folder.unwrap_or_else(|| default_folder(&catalog));
        Self {
            catalog,
            files,
            folder,
        }
    }

    pub fn folder(&self) -> &Path {
        &self.folder
    }

    /// All backups, starting with the latest one.
    pub fn list(&self) -> Result<Vec<BackupFile>, ServiceError> {
        list(&self.folder)
    }

    /// Create a backup and make sure that it can be read.
    pub fn create(&self, kind: BackupKind) -> Result<BackupFile, ServiceError> {
        self.create_at(kind, Utc::now())
    }

    fn create_at(&self, kind: BackupKind, time: DateTime<Utc>) -> Result<BackupFile, ServiceError> {
        create(&self.catalog, &self.folder, &self.files.read()?, kind, time)
    }

    /// Create a backup if opening the catalog changes its format or that of saved edits, and delete
    /// the oldest ones of this kind. Returns `None` if it does not.
    pub fn create_before_update(&self) -> Result<Option<BackupFile>, ServiceError> {
        if !needs_update(&self.catalog)? {
            return Ok(None);
        }
        let backup = self.create(BackupKind::BeforeUpdate)?;
        delete_old_before_update(&self.folder);
        Ok(Some(backup))
    }

    /// Create a backup because the app closes, and then delete old ones.
    pub fn create_on_exit(&self, settings: &BackupSettings) -> Result<BackupFile, ServiceError> {
        self.create_on_exit_at(settings, Utc::now())
    }

    fn create_on_exit_at(
        &self,
        settings: &BackupSettings,
        now: DateTime<Utc>,
    ) -> Result<BackupFile, ServiceError> {
        let backup = self.create_at(BackupKind::OnExit, now)?;
        self.delete_old(settings.keep)?;
        Ok(backup)
    }

    /// Whether to ask for a backup when the app closes.
    pub fn is_due(&self, settings: &BackupSettings) -> Result<bool, ServiceError> {
        self.is_due_at(settings.interval, Utc::now())
    }

    fn is_due_at(
        &self,
        interval: BackupInterval,
        now: DateTime<Utc>,
    ) -> Result<bool, ServiceError> {
        let Some(interval) = interval.length() else {
            return Ok(false);
        };
        // An empty catalog may have taken the place of a lost one. Its backups must not
        // replace good ones.
        if image_count(&self.catalog)? == 0 {
            return Ok(false);
        }
        let backups = self.list()?;
        // Backups from the future come from a wrong clock.
        let Some(last) = backups.iter().find(|backup| backup.created <= now) else {
            return Ok(true);
        };
        let mut changed = last_change(&self.catalog)?;
        // Settings do not count. They also contain the size of panels, which changes all the time.
        for (name, path) in self.files.named() {
            if name == "settings.json" {
                continue;
            }
            if let Ok(presets) = path.metadata() {
                changed = changed.max(presets.modified()?);
            }
        }
        if let Some(modified) = self.files.add_ons.modified() {
            changed = changed.max(modified);
        }
        // File names have whole seconds, and edits are often saved right before a backup.
        let is_changed = changed >= SystemTime::from(last.created + TimeDelta::seconds(1));
        Ok(is_changed && now - last.created >= interval)
    }

    /// Delete the oldest backups, except for manual ones and those from before an update.
    fn delete_old(&self, keep: usize) -> Result<(), ServiceError> {
        let range = BackupSettings::KEEP_RANGE;
        let keep = keep.clamp(*range.start(), *range.end());
        let backups = self.list()?.into_iter();
        let own = backups
            .filter(|backup| !matches!(backup.kind, BackupKind::Manual | BackupKind::BeforeUpdate));
        for backup in own.skip(keep) {
            std::fs::remove_file(&backup.path)?;
            info!(path = %backup.path.display(), "Deleted old backup");
        }
        Ok(())
    }

    /// Replace the catalog with a backup. The current one is backed up first, or moved aside
    /// if it is damaged. `with_settings` also restores the settings and presets. Looks, camera
    /// profiles, and plugins that are missing are always added, because photos need them.
    pub fn restore(
        &self,
        backup: &Path,
        with_settings: bool,
    ) -> Result<RestoreReport, ServiceError> {
        let is_catalog = same_file::is_same_file(backup, &self.catalog).unwrap_or(false);
        if is_catalog {
            return Err(ServiceError::RestoreFromItself);
        }
        let image_count = check_catalog(backup)?;
        let files = extra_files(backup)?;
        if self.catalog.exists() && is_intact(&self.catalog)? {
            self.create(BackupKind::BeforeRestore)?;
        }
        let damaged = replace_catalog(&self.catalog, backup)?;
        self.discard_repaired();
        self.forget_imports();
        let mut add_ons = self.files.add_ons.restore(&files, with_settings);
        let settings = if with_settings {
            // Only settings need ICC files.
            let profiles = color_profiles::restore(&files, &self.files.color_profiles);
            let settings = self.files.restore(&files, &profiles);
            add_ons.added += profiles.added;
            add_ons
                .failed
                .extend(profiles.failed.into_iter().map(AddOnFailure::Raw));
            settings
        } else {
            RestoredSettings::Kept
        };
        match self.files.add_ons.missing(&self.catalog) {
            Ok(missing) => add_ons.missing = missing,
            // The catalog is restored anyway.
            Err(e) => warn!(error = %e, "Failed to look for missing looks and plugins"),
        }
        Ok(RestoreReport {
            image_count,
            damaged,
            settings,
            add_ons,
        })
    }
}

/// Back up a catalog before opening it changes its format or that of saved edits. This is for programs without the
/// settings of the app, so the backup contains only the catalog and is next to it.
///
/// Returns `None` if this version of the app does not change the formats, or there is no catalog.
pub fn back_up_before_update(catalog: &Path) -> Result<Option<BackupFile>, ServiceError> {
    if !catalog.exists() || !needs_update(catalog)? {
        return Ok(None);
    }
    let folder = default_folder(catalog);
    let backup = create(catalog, &folder, &[], BackupKind::BeforeUpdate, Utc::now())?;
    delete_old_before_update(&folder);
    Ok(Some(backup))
}

fn default_folder(catalog: &Path) -> PathBuf {
    catalog.with_file_name("backups")
}

fn list(folder: &Path) -> Result<Vec<BackupFile>, ServiceError> {
    let entries = match std::fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e.into()),
    };
    let mut backups = Vec::new();
    for entry in entries {
        backups.extend(BackupFile::read(entry?.path()));
    }
    backups.sort_by(|a, b| b.path.file_name().cmp(&a.path.file_name()));
    Ok(backups)
}

fn create(
    catalog: &Path,
    folder: &Path,
    files: &[ExtraFile],
    kind: BackupKind,
    mut time: DateTime<Utc>,
) -> Result<BackupFile, ServiceError> {
    let path_at = |kind: BackupKind, time: DateTime<Utc>| {
        let (time, kind) = (time.format(TIME), kind.in_file_name());
        folder.join(format!("{PREFIX}{time}-{kind}.{EXTENSION}"))
    };
    // Different times keep them in order.
    while BackupKind::ALL
        .iter()
        .any(|kind| path_at(*kind, time).exists())
    {
        time += TimeDelta::seconds(1);
    }
    let path = path_at(kind, time);
    copy_catalog(catalog, &path, files)?;
    if !is_intact(&path)? {
        // It would look like a good one.
        let _ = std::fs::remove_file(&path);
        return Err(ServiceError::DamagedCopy);
    }
    info!(path = %path.display(), "Backed up catalog");
    BackupFile::read(path.clone()).ok_or(ServiceError::BackupMissing(path))
}

/// The new backup is good, so a failure is not a reason to stop.
fn delete_old_before_update(folder: &Path) {
    let result = list(folder).and_then(|backups| {
        let before_update = |backup: &BackupFile| backup.kind == BackupKind::BeforeUpdate;
        let old = backups.into_iter().filter(before_update);
        for backup in old.skip(KEPT_BEFORE_UPDATE) {
            std::fs::remove_file(&backup.path)?;
            info!(path = %backup.path.display(), "Deleted old backup");
        }
        Ok(())
    });
    if let Err(e) = result {
        warn!(error = %e, "Failed to delete old backups");
    }
}

#[cfg(test)]
mod tests {
    use lumenark_catalog::Catalog;
    use lumenark_core::{EditGraph, ImageFormat, ImageRef};

    use super::*;

    struct Setup {
        dir: tempfile::TempDir,
        backups: Backups,
        settings: BackupSettings,
    }

    impl Setup {
        fn new() -> Self {
            let dir = tempfile::tempdir().unwrap();
            let settings = BackupSettings {
                keep: 3,
                interval: BackupInterval::Daily,
                folder: None,
            };
            let files = AppFiles {
                settings: dir.path().join("config/settings.json"),
                presets: dir.path().join("config/presets.json"),
                export_presets: dir.path().join("config/export-presets.json"),
                import_presets: dir.path().join("config/import-presets.json"),
                layer_templates: dir.path().join("config/layer-templates.json"),
                settings_profiles: dir.path().join("config/settings-profiles.json"),
                themes: dir.path().join("config/themes.json"),
                add_ons: AddOns {
                    looks: dir.path().join("looks"),
                    lens_profiles: dir.path().join("lens-profiles"),
                    plugins: dir.path().join("plugins"),
                    logos: dir.path().join("logos"),
                },
                color_profiles: dir.path().join("color-profiles"),
            };
            let backups = Backups::new(dir.path().join("default.lumcat"), files, &settings);
            Self {
                dir,
                backups,
                settings,
            }
        }

        fn open(&self) -> Catalog {
            Catalog::open_or_create(&self.backups.catalog).unwrap()
        }

        fn add_photo(&self, name: &str) {
            let path = PathBuf::from(format!("/photos/{name}"));
            let image = ImageRef::new(path, 60, 40, ImageFormat::Jpeg, name.into());
            self.open().insert_image(&image).unwrap();
        }

        fn count(&self) -> usize {
            self.open().count().unwrap()
        }

        /// Make it look like a catalog of the previous version of the app.
        fn make_older(&self) {
            let catalog = rusqlite::Connection::open(&self.backups.catalog).unwrap();
            let version = "UPDATE schema_version SET version = version - 1";
            catalog.execute(version, []).unwrap();
        }

        /// Make it look like a catalog of a version of the app with the same tables, but an older
        /// format of saved edits.
        fn make_edits_older(&self) {
            let catalog = rusqlite::Connection::open(&self.backups.catalog).unwrap();
            let version = EditGraph::CURRENT_VERSION - 1;
            catalog
                .pragma_update(None, "user_version", version)
                .unwrap();
        }

        /// Create a backup if one is due at a time. Returns whether it was.
        fn run(&self, time: DateTime<Utc>) -> bool {
            let interval = self.settings.interval;
            let is_due = self.backups.is_due_at(interval, time).unwrap();
            if is_due {
                let result = self.backups.create_on_exit_at(&self.settings, time);
                result.unwrap();
            }
            is_due
        }

        fn kinds(&self) -> Vec<BackupKind> {
            let backups = self.backups.list().unwrap();
            backups.iter().map(|backup| backup.kind).collect()
        }
    }

    #[test]
    fn test_backups_on_exit() {
        let setup = Setup::new();
        // The catalog changes after all these times.
        let start = Utc::now() - TimeDelta::days(100);
        let day = |day: i64| start + TimeDelta::days(day);
        setup.open();
        assert!(!setup.run(day(0)), "empty");
        setup.add_photo("a");
        assert!(setup.run(day(0)));
        assert!(!setup.run(day(1) - TimeDelta::seconds(1)), "too early");
        assert!(setup.run(day(1)));

        // Old ones are deleted, except for those that the user wanted. Other files stay.
        let folder = setup.backups.folder().to_path_buf();
        setup.backups.create_at(BackupKind::Manual, start).unwrap();
        std::fs::write(folder.join("catalog-automatic.lumcat"), "").unwrap();
        assert!(setup.run(day(2)) && setup.run(day(3)) && setup.run(day(4)));
        let (on_exit, manual) = (BackupKind::OnExit, BackupKind::Manual);
        assert_eq!(setup.kinds(), [on_exit, on_exit, on_exit, manual]);
        assert_eq!(setup.backups.list().unwrap()[0].created, {
            let time = day(4).format(TIME).to_string();
            NaiveDateTime::parse_from_str(&time, TIME)
                .unwrap()
                .and_utc()
        });
        assert_eq!(std::fs::read_dir(folder).unwrap().count(), 5);

        // Nothing changed since this one.
        assert!(setup.run(Utc::now() + TimeDelta::seconds(5)));
        assert!(!setup.run(Utc::now() + TimeDelta::days(5)), "unchanged");
    }

    #[test]
    fn stable_keys_keep_legacy_names_and_filename_tokens() {
        for (value, key, name) in [
            (BackupInterval::Always, "always", "Every time"),
            (BackupInterval::Daily, "daily", "Once a day"),
            (BackupInterval::Weekly, "weekly", "Once a week"),
            (BackupInterval::Never, "never", "Never"),
        ] {
            assert_eq!(value.key(), key);
            assert_eq!(value.name(), name);
        }
        for (value, key, name, file_name) in [
            (BackupKind::OnExit, "on-exit", "When closing", "automatic"),
            (BackupKind::Manual, "manual", "Manual", "manual"),
            (
                BackupKind::BeforeRestore,
                "before-restore",
                "Before restoring",
                "before-restore",
            ),
            (
                BackupKind::BeforeUpdate,
                "before-update",
                "Before an update",
                "before-update",
            ),
        ] {
            assert_eq!(value.key(), key);
            assert_eq!(value.name(), name);
            assert_eq!(value.in_file_name(), file_name);
        }
    }

    #[test]
    fn test_intervals() {
        let mut setup = Setup::new();
        setup.add_photo("a");
        let start = Utc::now() - TimeDelta::days(100);
        setup.settings.interval = BackupInterval::Never;
        assert!(!setup.run(start));
        setup.settings.interval = BackupInterval::Weekly;
        assert!(setup.run(start));
        assert!(!setup.run(start + TimeDelta::days(6)));
        assert!(setup.run(start + TimeDelta::days(8)));
        setup.settings.interval = BackupInterval::Always;
        assert!(setup.run(start + TimeDelta::days(9)));
        assert!(setup.run(start + TimeDelta::days(9) + TimeDelta::seconds(1)));
    }

    #[test]
    fn test_restore() {
        let setup = Setup::new();
        setup.add_photo("a");
        let backup = setup.backups.create(BackupKind::Manual).unwrap();
        setup.add_photo("b");
        // An import whose finished photos are not in the backup.
        let jobs = setup.dir.path().join("import-jobs");
        std::fs::create_dir(&jobs).unwrap();
        std::fs::write(jobs.join("job.json"), "{}").unwrap();
        let report = setup.backups.restore(&backup.path, true).unwrap();
        assert_eq!((report.image_count, report.damaged), (1, None));
        assert_eq!(setup.count(), 1);
        assert!(!jobs.exists());

        // The state before can be restored as well.
        let before = setup.backups.list().unwrap();
        let before = before.iter().find(|b| b.kind == BackupKind::BeforeRestore);
        setup.backups.restore(&before.unwrap().path, true).unwrap();
        assert_eq!(setup.count(), 2);

        let catalog = setup.dir.path().join("default.lumcat");
        let result = setup.backups.restore(&catalog, true);
        assert!(matches!(result, Err(ServiceError::RestoreFromItself)));
        assert_eq!(setup.count(), 2);
    }

    #[test]
    fn test_icc_files_on_a_new_computer() {
        let setup = Setup::new();
        setup.add_photo("a");
        let icc = setup.dir.path().join("Lab.icc");
        let mut content = vec![0; 128];
        content[36..40].copy_from_slice(b"acsp");
        std::fs::write(&icc, &content).unwrap();
        let files = &setup.backups.files;
        std::fs::create_dir_all(files.settings.parent().unwrap()).unwrap();
        let settings = serde_json::json!({"export_color_space": {"profile": icc}, "a": 0.1});
        std::fs::write(&files.settings, settings.to_string()).unwrap();
        let presets = serde_json::json!([{"color_space": {"profile": icc}}]);
        std::fs::write(&files.export_presets, presets.to_string()).unwrap();
        let backup = setup.backups.create(BackupKind::Manual).unwrap();
        std::fs::remove_file(&icc).unwrap();

        // The settings that stay do not need it.
        let report = setup.backups.restore(&backup.path, false).unwrap();
        assert_eq!(report.add_ons.added, 0);
        assert!(!files.color_profiles.exists());

        let report = setup.backups.restore(&backup.path, true).unwrap();
        assert_eq!(report.settings, RestoredSettings::Restored);
        assert_eq!((report.add_ons.added, report.add_ons.failed.len()), (1, 0));
        let read = |path: &Path| -> serde_json::Value {
            serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
        };
        let restored = read(&files.settings);
        assert_eq!(restored["a"], 0.1);
        let path = restored["export_color_space"]["profile"].as_str().unwrap();
        assert_eq!(std::fs::read(path).unwrap(), content);
        assert_eq!(Path::new(path).file_name(), icc.file_name());
        assert_eq!(
            read(&files.export_presets)[0]["color_space"]["profile"],
            path
        );
    }

    #[test]
    fn test_settings_and_presets() {
        let setup = Setup::new();
        setup.add_photo("a");
        let AppFiles {
            settings,
            presets,
            export_presets,
            import_presets,
            layer_templates,
            settings_profiles,
            themes,
            add_ons: _,
            color_profiles: _,
        } = &setup.backups.files;
        let read = |path: &Path| std::fs::read_to_string(path).unwrap();
        let write = |text: &str| {
            std::fs::create_dir_all(settings.parent().unwrap()).unwrap();
            std::fs::write(settings, format!("\"settings {text}\"")).unwrap();
            std::fs::write(presets, format!("\"presets {text}\"")).unwrap();
            std::fs::write(export_presets, format!("\"exports {text}\"")).unwrap();
            std::fs::write(import_presets, format!("\"imports {text}\"")).unwrap();
            std::fs::write(layer_templates, format!("\"layers {text}\"")).unwrap();
            std::fs::write(settings_profiles, format!("\"profiles {text}\"")).unwrap();
            std::fs::write(themes, format!("\"themes {text}\"")).unwrap();
        };
        let without = setup.backups.create(BackupKind::Manual).unwrap();
        write("old");
        let backup = setup.backups.create(BackupKind::Manual).unwrap();
        write("new");

        let restore = |backup: &BackupFile, with_settings| {
            let report = setup.backups.restore(&backup.path, with_settings);
            report.unwrap().settings
        };
        assert_eq!(restore(&backup, false), RestoredSettings::Kept);
        assert_eq!(restore(&without, true), RestoredSettings::Missing);
        assert_eq!(read(presets), "\"presets new\"");
        assert_eq!(restore(&backup, true), RestoredSettings::Restored);
        assert_eq!(read(settings), "\"settings old\"");
        assert_eq!(read(presets), "\"presets old\"");
        assert_eq!(read(export_presets), "\"exports old\"");
        assert_eq!(read(import_presets), "\"imports old\"");
        assert_eq!(read(layer_templates), "\"layers old\"");
        assert_eq!(read(settings_profiles), "\"profiles old\"");
        assert_eq!(read(themes), "\"themes old\"");
        let previous = settings.with_file_name("settings.previous.json");
        assert_eq!(read(&previous), "\"settings new\"");

        // The backup from before restoring contains them as well.
        let before = &setup.backups.list().unwrap()[0];
        assert_eq!(restore(before, true), RestoredSettings::Restored);
        assert_eq!(read(presets), "\"presets new\"");

        // Damaged files are not restored.
        write("damaged\"");
        let damaged = setup.backups.create(BackupKind::Manual).unwrap();
        write("new");
        assert_eq!(restore(&damaged, true), RestoredSettings::Missing);
        assert_eq!(read(settings), "\"settings new\"");
    }

    #[test]
    fn test_new_presets_are_a_change() {
        let setup = Setup::new();
        setup.add_photo("a");
        let later = Utc::now() + TimeDelta::seconds(5);
        assert!(setup.run(later));
        let is_due = || {
            let time = later + TimeDelta::days(5);
            setup.backups.is_due_at(BackupInterval::Daily, time)
        };
        assert!(!is_due().unwrap());
        let files = &setup.backups.files;
        std::fs::create_dir_all(files.presets.parent().unwrap()).unwrap();
        for path in [
            &files.presets,
            &files.export_presets,
            &files.import_presets,
            &files.layer_templates,
            &files.settings_profiles,
        ] {
            let file = std::fs::File::create(path).unwrap();
            file.set_modified((later + TimeDelta::days(1)).into())
                .unwrap();
            assert!(is_due().unwrap());
            std::fs::remove_file(path).unwrap();
        }
        assert!(!is_due().unwrap());
        let list = files.add_ons.looks.join("index.json");
        std::fs::create_dir_all(&files.add_ons.looks).unwrap();
        let file = std::fs::File::create(list).unwrap();
        file.set_modified((later + TimeDelta::days(1)).into())
            .unwrap();
        assert!(is_due().unwrap());
    }

    #[test]
    fn test_catalog_of_a_newer_version_is_kept() {
        let setup = Setup::new();
        setup.add_photo("a");
        let backup = setup.backups.create(BackupKind::Manual).unwrap();
        // Any other change of the version would do.
        let catalog = setup.dir.path().join("default.lumcat");
        let newer = rusqlite::Connection::open(&catalog).unwrap();
        newer
            .execute("UPDATE schema_version SET version = 1000", [])
            .unwrap();
        drop(newer);
        assert!(Catalog::open(&catalog).is_err());

        let report = setup.backups.restore(&backup.path, true).unwrap();
        assert_eq!(report.damaged, None);
        assert_eq!(setup.count(), 1);
        assert_eq!(
            setup.kinds(),
            [BackupKind::BeforeRestore, BackupKind::Manual]
        );
    }

    /// Replace pages of a file, but not the first one.
    fn damage(path: &Path, pages: std::ops::Range<usize>) {
        let mut content = std::fs::read(path).unwrap();
        content[pages.start * 4096..pages.end * 4096].fill(0xA5);
        std::fs::write(path, content).unwrap();
    }

    fn page_count(path: &Path) -> usize {
        std::fs::metadata(path).unwrap().len() as usize / 4096
    }

    #[test]
    fn test_damaged_catalog_is_repaired_or_replaced() {
        let setup = Setup::new();
        setup.add_photo("a");
        let old = setup.backups.create(BackupKind::Manual).unwrap();
        setup.add_photo("b");
        let newer = setup.backups.create(BackupKind::Manual).unwrap();
        let catalog = &setup.backups.catalog;
        // Move everything from the log to the file.
        drop(setup.open());
        assert!(setup.backups.damage().unwrap().is_none());
        // The latest backup is damaged as well.
        damage(&newer.path, 1..page_count(&newer.path));
        let intact = std::fs::read(catalog).unwrap();

        // Without its last page, which belongs to an index or table that is empty.
        damage(catalog, 1..page_count(catalog));
        assert!(setup.backups.damage().unwrap().is_some());
        let RepairOutcome::Failed { backup, .. } = setup.backups.repair() else {
            panic!("repaired");
        };
        let backup = backup.unwrap();
        assert_eq!(
            (backup.file.path, backup.image_count),
            (old.path.clone(), 1)
        );
        assert!(setup.backups.damage().unwrap().is_some(), "nothing changed");
        let report = setup.backups.restore(&old.path, false).unwrap();
        assert!(report.damaged.unwrap().exists());
        assert_eq!(setup.count(), 1);

        // Damage only in an index costs nothing.
        std::fs::write(catalog, intact).unwrap();
        let conn = rusqlite::Connection::open(catalog).unwrap();
        let find = "SELECT rootpage FROM sqlite_schema WHERE name = 'idx_images_hash'";
        let page: i64 = conn.query_row(find, [], |row| row.get(0)).unwrap();
        drop(conn);
        damage(catalog, page as usize - 1..page as usize);
        assert!(setup.backups.damage().unwrap().is_some());
        let RepairOutcome::Repaired { report, damaged } = setup.backups.repair() else {
            panic!("not repaired");
        };
        assert_eq!(report.photos, 2);
        assert!(damaged.unwrap().exists());
        assert_eq!(setup.count(), 2);
        assert!(setup.backups.damage().unwrap().is_none());
    }

    #[test]
    fn test_incomplete_repair_waits_for_the_user() {
        let setup = Setup::new();
        for name in ["a", "b"] {
            setup.add_photo(name);
        }
        let catalog = &setup.backups.catalog;
        let conn = rusqlite::Connection::open(catalog).unwrap();
        conn.execute(
            "UPDATE images SET imported_at = 'x' WHERE filename = 'a'",
            [],
        )
        .unwrap();
        drop(conn);
        assert!(setup.backups.damage().unwrap().is_some());
        let RepairOutcome::Incomplete { report, backup } = setup.backups.repair() else {
            panic!("not incomplete");
        };
        assert_eq!((report.photos, report.lost_photos), (1, 1));
        assert_eq!(backup, None);
        let repaired = catalog.with_extension("repaired");
        assert!(repaired.exists());
        assert!(setup.backups.damage().unwrap().is_some());
        assert!(
            setup
                .backups
                .use_repaired(&report)
                .unwrap()
                .unwrap()
                .exists()
        );
        assert!(!repaired.exists());
        assert!(setup.backups.damage().unwrap().is_none());
        assert_eq!(setup.count(), 1);
    }

    #[test]
    fn test_starting_empty_keeps_the_damaged_catalog() {
        let setup = Setup::new();
        std::fs::write(&setup.backups.catalog, "no catalog").unwrap();
        let outcome = setup.backups.repair();
        assert!(matches!(
            outcome,
            RepairOutcome::Failed { backup: None, .. }
        ));
        let damaged = setup.backups.start_empty().unwrap().unwrap();
        assert_eq!(std::fs::read(damaged).unwrap(), b"no catalog");
        assert_eq!(setup.count(), 0);
    }

    #[test]
    fn test_backups_before_an_update_are_kept_longer() {
        let mut setup = Setup::new();
        setup.settings.interval = BackupInterval::Always;
        setup.add_photo("a");
        assert_eq!(setup.backups.create_before_update().unwrap(), None);
        setup.make_older();
        for _ in 0..KEPT_BEFORE_UPDATE + 2 {
            assert!(setup.backups.create_before_update().unwrap().is_some());
        }
        let old = setup.backups.list().unwrap();
        assert_eq!(old.len(), KEPT_BEFORE_UPDATE);
        assert!(
            old.iter()
                .all(|backup| backup.kind == BackupKind::BeforeUpdate)
        );
        for day in 1..=5 {
            let time = Utc::now() + TimeDelta::days(day);
            setup
                .backups
                .create_on_exit_at(&setup.settings, time)
                .unwrap();
        }
        let all = setup.backups.list().unwrap();
        assert!(old.iter().all(|backup| all.contains(backup)));
        assert_eq!(all.len(), old.len() + setup.settings.keep);
    }

    #[test]
    fn test_only_older_catalogs_are_backed_up_before_opening() {
        let setup = Setup::new();
        let catalog = &setup.backups.catalog;
        assert_eq!(back_up_before_update(catalog).unwrap(), None);
        setup.add_photo("a");
        assert_eq!(back_up_before_update(catalog).unwrap(), None);

        setup.make_older();
        let backup = back_up_before_update(catalog).unwrap().unwrap();
        assert_eq!(setup.backups.list().unwrap(), std::slice::from_ref(&backup));
        // It still has the old format.
        assert!(needs_update(&backup.path).unwrap());
        assert_eq!(check_catalog(&backup.path).unwrap(), 1);
    }

    #[test]
    fn test_older_edits_are_backed_up_once() {
        let setup = Setup::new();
        setup.add_photo("a");
        setup.make_edits_older();
        let backup = setup.backups.create_before_update().unwrap().unwrap();
        assert_eq!(backup.kind, BackupKind::BeforeUpdate);
        assert!(needs_update(&backup.path).unwrap());
        assert_eq!(check_catalog(&backup.path).unwrap(), 1);

        assert_eq!(setup.count(), 1);
        assert_eq!(setup.backups.create_before_update().unwrap(), None);
        assert_eq!(setup.kinds(), [BackupKind::BeforeUpdate]);

        // The same for programs without the settings of the app.
        let catalog = &setup.backups.catalog;
        setup.make_edits_older();
        assert!(back_up_before_update(catalog).unwrap().is_some());
        setup.open();
        assert_eq!(back_up_before_update(catalog).unwrap(), None);
    }

    #[test]
    fn test_damaged_catalog() {
        let setup = Setup::new();
        setup.add_photo("a");
        let backup = setup.backups.create(BackupKind::OnExit).unwrap();
        let catalog = setup.dir.path().join("default.lumcat");
        std::fs::write(&catalog, "damaged").unwrap();

        let later = Utc::now() + TimeDelta::days(50);
        let result = setup.backups.create_on_exit_at(&setup.settings, later);
        assert!(result.is_err());
        assert!(setup.backups.is_due(&setup.settings).is_err());
        assert_eq!(setup.kinds(), [BackupKind::OnExit]);

        let report = setup.backups.restore(&backup.path, true).unwrap();
        let damaged = std::fs::read_to_string(report.damaged.unwrap()).unwrap();
        assert_eq!(damaged, "damaged");
        assert_eq!(setup.count(), 1);
    }
}
