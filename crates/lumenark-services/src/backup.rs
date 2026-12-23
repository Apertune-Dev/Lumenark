//! Backups of the catalog: when to create them, which ones to keep, and restoring.
//!
//! A backup is a complete catalog. Its name says when and why it was created, so nothing else
//! has to be stored, and backups can be moved or deleted at any time.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use chrono::{DateTime, NaiveDateTime, TimeDelta, Utc};
use lumenark_catalog::{
    Catalog, CatalogInfo, catalog_info, check_catalog, copy_catalog, is_intact, replace_catalog,
};
use serde::{Deserialize, Serialize};
use tracing::{info, warn};

use crate::error::ServiceError;

const EXTENSION: &str = "lumcat";
const PREFIX: &str = "catalog-";
/// In UTC, so that names stay in order when the clocks change.
const TIME: &str = "%Y-%m-%d-%H%M%S";

/// Settings for automatic backups.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct BackupSettings {
    pub interval: BackupInterval,
    /// How many backups to keep that the user did not ask for.
    pub keep: usize,
    /// `None` is a folder next to the catalog.
    pub folder: Option<PathBuf>,
}

impl Default for BackupSettings {
    fn default() -> Self {
        Self {
            interval: BackupInterval::Daily,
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
pub enum BackupInterval {
    Never,
    Daily,
    Weekly,
}

impl BackupInterval {
    pub const ALL: [Self; 3] = [Self::Never, Self::Daily, Self::Weekly];

    pub fn name(self) -> &'static str {
        match self {
            Self::Never => "Never",
            Self::Daily => "Every day",
            Self::Weekly => "Every week",
        }
    }

    fn length(self) -> Option<TimeDelta> {
        match self {
            Self::Never => None,
            Self::Daily => Some(TimeDelta::days(1)),
            Self::Weekly => Some(TimeDelta::weeks(1)),
        }
    }
}

/// Why a backup was created.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackupKind {
    Automatic,
    /// The user asked for it. Never deleted by the app.
    Manual,
    BeforeRestore,
    /// Before the format of the catalog changed.
    BeforeUpgrade,
}

impl BackupKind {
    const ALL: [Self; 4] = [
        Self::Automatic,
        Self::Manual,
        Self::BeforeRestore,
        Self::BeforeUpgrade,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Automatic => "Automatic",
            Self::Manual => "Manual",
            Self::BeforeRestore => "Before restoring",
            Self::BeforeUpgrade => "Before an update",
        }
    }

    fn in_file_name(self) -> &'static str {
        match self {
            Self::Automatic => "automatic",
            Self::Manual => "manual",
            Self::BeforeRestore => "before-restore",
            Self::BeforeUpgrade => "before-upgrade",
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
}

/// The backups of one catalog.
#[derive(Debug, Clone)]
pub struct Backups {
    catalog: PathBuf,
    folder: PathBuf,
}

impl Backups {
    pub fn new(catalog: PathBuf, settings: &BackupSettings) -> Self {
        let folder = settings.folder.clone();
        let folder = folder.unwrap_or_else(|| catalog.with_file_name("backups"));
        Self { catalog, folder }
    }

    pub fn folder(&self) -> &Path {
        &self.folder
    }

    /// Open the catalog, or create it. `previous` is where it was in older versions of the app.
    ///
    /// A catalog in an older format is backed up before it is changed.
    pub fn open_catalog(&self, previous: &Path) -> Result<Catalog, ServiceError> {
        if self.catalog.exists() && catalog_info(&self.catalog)?.needs_upgrade {
            // The upgrade itself is safe, so this must not lock the user out.
            if let Err(e) = self.create(BackupKind::BeforeUpgrade) {
                warn!(error = %e, "Failed to back up the catalog before upgrading it");
            }
        }
        Ok(Catalog::open_or_copy(&self.catalog, previous)?)
    }

    /// All backups, starting with the latest one.
    pub fn list(&self) -> Result<Vec<BackupFile>, ServiceError> {
        let entries = match std::fs::read_dir(&self.folder) {
            Ok(entries) => entries,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(e.into()),
        };
        let mut backups = Vec::new();
        for entry in entries {
            backups.extend(BackupFile::read(entry?.path()));
        }
        backups.sort_by(|a, b| b.path.file_name().cmp(&a.path.file_name()));
        Ok(backups)
    }

    /// Create a backup and make sure that it can be read.
    pub fn create(&self, kind: BackupKind) -> Result<BackupFile, ServiceError> {
        self.create_at(kind, Utc::now())
    }

    fn create_at(
        &self,
        kind: BackupKind,
        mut time: DateTime<Utc>,
    ) -> Result<BackupFile, ServiceError> {
        let path_at = |kind: BackupKind, time: DateTime<Utc>| {
            let (time, kind) = (time.format(TIME), kind.in_file_name());
            self.folder
                .join(format!("{PREFIX}{time}-{kind}.{EXTENSION}"))
        };
        // Different times keep them in order.
        while BackupKind::ALL
            .iter()
            .any(|kind| path_at(*kind, time).exists())
        {
            time += TimeDelta::seconds(1);
        }
        let path = path_at(kind, time);
        copy_catalog(&self.catalog, &path)?;
        if !is_intact(&path)? {
            // It would look like a good one.
            let _ = std::fs::remove_file(&path);
            return Err(ServiceError::DamagedCopy);
        }
        info!(path = %path.display(), "Backed up catalog");
        BackupFile::read(path.clone()).ok_or(ServiceError::BackupMissing(path))
    }

    /// Create a backup if it is time for one, and then delete old ones. Returns the new one.
    pub fn run_automatic(
        &self,
        settings: &BackupSettings,
    ) -> Result<Option<BackupFile>, ServiceError> {
        self.run_automatic_at(settings, Utc::now())
    }

    fn run_automatic_at(
        &self,
        settings: &BackupSettings,
        now: DateTime<Utc>,
    ) -> Result<Option<BackupFile>, ServiceError> {
        if !self.is_due(settings.interval, now)? {
            return Ok(None);
        }
        let backup = self.create_at(BackupKind::Automatic, now)?;
        self.delete_old(settings.keep)?;
        Ok(Some(backup))
    }

    fn is_due(&self, interval: BackupInterval, now: DateTime<Utc>) -> Result<bool, ServiceError> {
        let Some(interval) = interval.length() else {
            return Ok(false);
        };
        // An empty catalog may have taken the place of a lost one. Its backups must not
        // replace good ones.
        if catalog_info(&self.catalog)?.image_count == 0 {
            return Ok(false);
        }
        let backups = self.list()?;
        // Backups from the future come from a wrong clock.
        let Some(last) = backups.iter().find(|backup| backup.created <= now) else {
            return Ok(true);
        };
        let changed = self.catalog.metadata()?.modified()?;
        let is_changed = changed > SystemTime::from(last.created);
        Ok(is_changed && now - last.created >= interval)
    }

    /// Delete the oldest backups that the user did not ask for.
    fn delete_old(&self, keep: usize) -> Result<(), ServiceError> {
        let range = BackupSettings::KEEP_RANGE;
        let keep = keep.clamp(*range.start(), *range.end());
        let backups = self.list()?.into_iter();
        let own = backups.filter(|backup| backup.kind != BackupKind::Manual);
        for backup in own.skip(keep) {
            std::fs::remove_file(&backup.path)?;
            info!(path = %backup.path.display(), "Deleted old backup");
        }
        Ok(())
    }

    /// Replace the catalog with a backup. The current one is backed up first, or moved aside
    /// if it is damaged.
    pub fn restore(&self, backup: &Path) -> Result<RestoreReport, ServiceError> {
        let is_catalog = same_file::is_same_file(backup, &self.catalog).unwrap_or(false);
        if is_catalog {
            return Err(ServiceError::RestoreFromItself);
        }
        let CatalogInfo { image_count, .. } = check_catalog(backup)?;
        if self.catalog.exists() && is_intact(&self.catalog)? {
            self.create(BackupKind::BeforeRestore)?;
        }
        let damaged = replace_catalog(&self.catalog, backup)?;
        Ok(RestoreReport {
            image_count,
            damaged,
        })
    }
}

#[cfg(test)]
mod tests {
    use lumenark_core::{ImageFormat, ImageRef};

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
                ..BackupSettings::default()
            };
            let backups = Backups::new(dir.path().join("default.lumcat"), &settings);
            Self {
                dir,
                backups,
                settings,
            }
        }

        fn open(&self) -> Catalog {
            let previous = self.dir.path().join("none");
            self.backups.open_catalog(&previous).unwrap()
        }

        fn add_photo(&self, name: &str) {
            let path = PathBuf::from(format!("/photos/{name}"));
            let image = ImageRef::new(path, 60, 40, ImageFormat::Jpeg, name.into());
            self.open().insert_image(&image).unwrap();
        }

        fn count(&self) -> usize {
            self.open().count().unwrap()
        }

        /// Whether an automatic backup is created at a time.
        fn run(&self, time: DateTime<Utc>) -> bool {
            let result = self.backups.run_automatic_at(&self.settings, time);
            result.unwrap().is_some()
        }

        fn kinds(&self) -> Vec<BackupKind> {
            let backups = self.backups.list().unwrap();
            backups.iter().map(|backup| backup.kind).collect()
        }
    }

    #[test]
    fn test_automatic_backups() {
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
        let (automatic, manual) = (BackupKind::Automatic, BackupKind::Manual);
        assert_eq!(setup.kinds(), [automatic, automatic, automatic, manual]);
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
    }

    #[test]
    fn test_restore() {
        let setup = Setup::new();
        setup.add_photo("a");
        let backup = setup.backups.create(BackupKind::Manual).unwrap();
        setup.add_photo("b");
        let report = setup.backups.restore(&backup.path).unwrap();
        assert_eq!((report.image_count, report.damaged), (1, None));
        assert_eq!(setup.count(), 1);

        // The state before can be restored as well.
        let before = setup.backups.list().unwrap();
        let before = before.iter().find(|b| b.kind == BackupKind::BeforeRestore);
        setup.backups.restore(&before.unwrap().path).unwrap();
        assert_eq!(setup.count(), 2);

        let catalog = setup.dir.path().join("default.lumcat");
        let result = setup.backups.restore(&catalog);
        assert!(matches!(result, Err(ServiceError::RestoreFromItself)));
        assert_eq!(setup.count(), 2);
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
        assert!(setup.backups.open_catalog(Path::new("none")).is_err());

        let report = setup.backups.restore(&backup.path).unwrap();
        assert_eq!(report.damaged, None);
        assert_eq!(setup.count(), 1);
        assert_eq!(
            setup.kinds(),
            [BackupKind::BeforeRestore, BackupKind::Manual]
        );
    }

    #[test]
    fn test_damaged_catalog() {
        let setup = Setup::new();
        setup.add_photo("a");
        let backup = setup.backups.create(BackupKind::Automatic).unwrap();
        let catalog = setup.dir.path().join("default.lumcat");
        std::fs::write(&catalog, "damaged").unwrap();

        let later = Utc::now() + TimeDelta::days(50);
        let result = setup.backups.run_automatic_at(&setup.settings, later);
        assert!(result.is_err());
        assert_eq!(setup.kinds(), [BackupKind::Automatic]);

        let report = setup.backups.restore(&backup.path).unwrap();
        let damaged = std::fs::read_to_string(report.damaged.unwrap()).unwrap();
        assert_eq!(damaged, "damaged");
        assert_eq!(setup.count(), 1);
    }
}
