//! Runs the import that a client started, next to the requests.

use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;

use lumenark_catalog::{AuditOutcome, Catalog};
use lumenark_core::ImportJobId;
use lumenark_services::{
    ImportJobRun, ImportJobState, ImportProgress, ServiceError, StoredImportJob,
};
use rmcp::ErrorData;

use crate::server::{begin_audit, catalog_error, finish_audit, internal, invalid};

/// Name of the audit record with the result.
const FINISHED: &str = "import_finished";

/// At most one import at a time. It is interrupted when this is dropped, and the app can continue it.
#[derive(Default)]
pub(crate) struct Imports {
    running: Mutex<Option<Running>>,
}

struct Running {
    id: ImportJobId,
    progress: Arc<ImportProgress>,
    thread: JoinHandle<()>,
}

/// The permission to start an import.
pub(crate) struct Idle<'a>(MutexGuard<'a, Option<Running>>);

impl Imports {
    fn running(&self) -> MutexGuard<'_, Option<Running>> {
        self.running.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Fails if an import of this server runs.
    pub fn wait_for_none(&self) -> Result<Idle<'_>, ErrorData> {
        let running = self.running();
        match &*running {
            Some(import) if !import.thread.is_finished() => Err(invalid(format!(
                "import {} is still running; wait until import_status shows its end, or stop it",
                import.id
            ))),
            _ => Ok(Idle(running)),
        }
    }

    /// Stop an import soon. Imported photos stay. Returns whether this server runs it.
    pub fn stop(&self, id: ImportJobId) -> bool {
        let running = self.running();
        let import = running
            .as_ref()
            .filter(|import| import.id == id && !import.thread.is_finished());
        if let Some(import) = import {
            import.progress.cancel();
        }
        import.is_some()
    }

    /// Interrupt the import, and wait until its state is stored.
    pub fn end(&self) {
        let running = self.running().take();
        if let Some(import) = running {
            import.progress.interrupt();
            let _ = import.thread.join();
        }
    }
}

impl Drop for Imports {
    fn drop(&mut self) {
        self.end();
    }
}

impl Idle<'_> {
    pub fn start(
        mut self,
        id: ImportJobId,
        run: ImportJobRun,
        catalog: PathBuf,
    ) -> Result<(), ErrorData> {
        let progress = Arc::new(ImportProgress::default());
        let shared = Arc::clone(&progress);
        let work = move || {
            let result = run.run(&shared);
            if let Err(error) = record_end(&catalog, id, &result) {
                tracing::warn!(%error, "the end of an import is missing in the audit log");
            }
        };
        let thread = std::thread::Builder::new()
            .name("import".into())
            .spawn(work)
            .map_err(|error| internal(format!("cannot start the import: {error}")))?;
        *self.0 = Some(Running {
            id,
            progress,
            thread,
        });
        Ok(())
    }
}

/// Add an audit record, which also tells the app to show the new photos.
fn record_end(
    catalog: &std::path::Path,
    id: ImportJobId,
    result: &Result<StoredImportJob, ServiceError>,
) -> Result<(), ErrorData> {
    let (outcome, detail) = match result {
        Ok(job) => {
            let report = job.report();
            let outcome = match job.state {
                ImportJobState::Completed if report.failed.is_empty() => AuditOutcome::Success,
                ImportJobState::Failed => AuditOutcome::Error,
                _ => AuditOutcome::Partial,
            };
            let mut detail = format!(
                "id={id}; state={}; added={}; combined={}; duplicates={}; failed={}",
                state_name(job.state),
                report.added,
                report.combined,
                report.duplicates,
                report.failed.len(),
            );
            if let Some(problem) = &job.problem {
                detail = format!("{detail}; problem={problem}");
            }
            (outcome, detail)
        }
        Err(error) => (
            AuditOutcome::Error,
            format!("id={id}; state=interrupted; problem={error}"),
        ),
    };
    let catalog = Catalog::open(catalog).map_err(catalog_error)?;
    catalog.set_patient().map_err(catalog_error)?;
    let audit = begin_audit(&catalog, FINISHED, &[], Some(&detail))?;
    finish_audit(&catalog, audit, outcome, Some(&detail))
}

pub(crate) fn state_name(state: ImportJobState) -> &'static str {
    match state {
        ImportJobState::Pending => "pending",
        ImportJobState::Running => "running",
        ImportJobState::Interrupted => "interrupted",
        ImportJobState::Completed => "completed",
        ImportJobState::Failed => "failed",
        ImportJobState::Cancelled => "cancelled",
    }
}
