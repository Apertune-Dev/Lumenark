//! What to do with a damaged catalog: repair it, use the latest good backup, or start again.

use std::path::PathBuf;

use lumenark_catalog::{
    CatalogError, RepairReport, check_catalog, find_damage, repair_catalog, replace_damaged,
    reset_catalog,
};
use tracing::warn;

use super::{BackupFile, Backups};
use crate::error::ServiceError;
use crate::import::jobs::ImportJobStore;

/// A backup that was read completely, so that it can be restored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsableBackup {
    pub file: BackupFile,
    pub image_count: usize,
}

/// The result of trying to repair a catalog.
#[derive(Debug)]
pub enum RepairOutcome {
    /// Nothing was lost, and the repaired catalog is in use. The damaged one is at `damaged`.
    Repaired {
        report: RepairReport,
        damaged: Option<PathBuf>,
    },
    /// Something is lost, so the user decides between [`Backups::use_repaired`] and the backup.
    /// Nothing has changed yet.
    Incomplete {
        report: RepairReport,
        backup: Option<UsableBackup>,
    },
    /// Nothing has changed.
    Failed {
        /// The error that stopped the repair, kept structured for the app
        /// boundary instead of being flattened into an English string.
        reason: ServiceError,
        backup: Option<UsableBackup>,
    },
}

impl Backups {
    /// Read the whole catalog. Returns the error that proves the damage, or `None` if it is intact.
    pub fn damage(&self) -> Result<Option<CatalogError>, ServiceError> {
        Ok(find_damage(&self.catalog)?)
    }

    /// Try to repair a damaged catalog. No other connection may use it.
    pub fn repair(&self) -> RepairOutcome {
        let result = repair_catalog(&self.catalog, &self.repaired()).map_err(ServiceError::from);
        let result = result.and_then(|report| {
            let is_complete = report.is_complete();
            let damaged = if is_complete {
                self.use_repaired(&report)?
            } else {
                None
            };
            Ok((report, damaged))
        });
        match result {
            Ok((report, damaged)) if report.is_complete() => {
                RepairOutcome::Repaired { report, damaged }
            }
            Ok((report, _)) => RepairOutcome::Incomplete {
                report,
                backup: self.latest_usable(),
            },
            Err(e) => RepairOutcome::Failed {
                reason: e,
                backup: self.latest_usable(),
            },
        }
    }

    /// Put the repaired catalog in the place of the damaged one. Returns where that is then.
    pub fn use_repaired(&self, report: &RepairReport) -> Result<Option<PathBuf>, ServiceError> {
        let damaged = replace_damaged(&self.catalog, &self.repaired())?;
        self.discard_repaired();
        if !report.is_complete() {
            self.forget_imports();
        }
        Ok(damaged)
    }

    /// Delete a repaired catalog that the user did not want. The damaged one can be repaired again.
    pub fn discard_repaired(&self) {
        match std::fs::remove_file(self.repaired()) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                warn!(error = %e, "Failed to delete the copy of the repaired catalog");
            }
            _ => {}
        }
    }

    /// Put an empty catalog in the place of the damaged one. Returns where that is then.
    pub fn start_empty(&self) -> Result<Option<PathBuf>, ServiceError> {
        let damaged = reset_catalog(&self.catalog)?;
        self.discard_repaired();
        self.forget_imports();
        Ok(damaged)
    }

    /// The latest backup that is intact.
    pub fn latest_usable(&self) -> Option<UsableBackup> {
        let files = self.list().unwrap_or_else(|e| {
            warn!(error = %e, "Failed to read the backup folder");
            Vec::new()
        });
        files.into_iter().find_map(|file| {
            // This would also refuse one of a newer version, which cannot be opened.
            match check_catalog(&file.path) {
                Ok(image_count) => Some(UsableBackup { file, image_count }),
                Err(e) => {
                    warn!(path = %file.path.display(), error = %e, "A backup cannot be used");
                    None
                }
            }
        })
    }

    /// Where a repaired catalog waits until the user decides.
    fn repaired(&self) -> PathBuf {
        self.catalog.with_extension("repaired")
    }

    /// Photos that these imports have finished could be missing now.
    pub(super) fn forget_imports(&self) {
        if let Err(e) = ImportJobStore::next_to(&self.catalog).clear() {
            warn!(error = %e, "Failed to forget the imports of the previous catalog");
        }
    }
}
