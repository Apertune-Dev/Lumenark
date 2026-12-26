//! The tool that shows the state of imports.

use lumenark_core::ImportJobId;
use lumenark_services::{ImportJobState, ImportJobStore, StoredImportJob};
use rmcp::handler::server::wrapper::{Json, Parameters};
use rmcp::{ErrorData, tool, tool_router};

use crate::dto::{ImportFileProblem, ImportStatus, ImportStatusRequest, ImportStatusResponse};
use crate::server::{LumenarkMcp, invalid, service_error};

const DEFAULT_IMPORTS: u32 = 10;
const MAX_IMPORTS: u32 = 50;
/// How many failed files of an import are listed.
const MAX_FAILED_FILES: usize = 100;

#[tool_router(router = imports_tools, vis = "pub(super)")]
impl LumenarkMcp {
    /// Show what the imports of the desktop application do.
    #[tool(
        name = "import_status",
        description = "Show the state, progress, and result of recorded imports, newest first, or of one import with its failed files. Read-only: it cannot start, continue, or stop an import."
    )]
    pub(super) fn import_status(
        &self,
        Parameters(request): Parameters<ImportStatusRequest>,
    ) -> Result<Json<ImportStatusResponse>, ErrorData> {
        let limit = request.limit.unwrap_or(DEFAULT_IMPORTS);
        if !(1..=MAX_IMPORTS).contains(&limit) {
            return Err(invalid(format!(
                "limit must be between 1 and {MAX_IMPORTS}"
            )));
        }
        let id = request.id.as_deref().map(parse_import_id).transpose()?;
        // Reading many jobs can take a moment, and does not need the catalog.
        let store = ImportJobStore::next_to(self.lock_state()?.catalog.path());
        let loaded = store.read().map_err(service_error)?;
        let unreadable = loaded.unreadable.len();
        let jobs = loaded.jobs.iter();
        let imports: Vec<_> = match id {
            Some(id) => jobs
                .filter(|job| job.id == id)
                .map(|job| import_status(job, true))
                .collect(),
            None => jobs
                .take(limit as usize)
                .map(|job| import_status(job, false))
                .collect(),
        };
        if id.is_some() && imports.is_empty() {
            return Err(invalid("import not found"));
        }
        Ok(Json(ImportStatusResponse {
            imports,
            unreadable,
        }))
    }
}

fn parse_import_id(id: &str) -> Result<ImportJobId, ErrorData> {
    let id = uuid::Uuid::parse_str(id).map_err(|_| invalid("invalid import UUID"))?;
    Ok(ImportJobId(id))
}

fn import_status(job: &StoredImportJob, with_files: bool) -> ImportStatus {
    let report = job.report();
    let state = match job.state {
        ImportJobState::Pending => "pending",
        ImportJobState::Running => "running",
        ImportJobState::Interrupted => "interrupted",
        ImportJobState::Completed => "completed",
        ImportJobState::Failed => "failed",
        ImportJobState::Cancelled => "cancelled",
    };
    let destination = job.options.destination.as_ref();
    let failed_files = with_files.then(|| {
        let files = report.failed.iter().take(MAX_FAILED_FILES);
        files
            .map(|file| ImportFileProblem {
                path: file.path.display().to_string(),
                reason: file.reason.chars().take(1024).collect(),
            })
            .collect()
    });
    let (done_files, total) = job.progress();
    ImportStatus {
        id: job.id.to_string(),
        state: state.into(),
        source: job.options.source.to_string(),
        destination: destination.map(|to| to.path.0.display().to_string()),
        created_at: job.created_at.to_rfc3339(),
        started_at: job.started_at.map(|time| time.to_rfc3339()),
        ended_at: job.ended_at.map(|time| time.to_rfc3339()),
        attempts: job.attempts,
        total_files: job.files.is_some().then_some(total),
        done_files,
        added: report.added,
        combined: report.combined,
        duplicates: report.duplicates,
        found_again: report.found_again,
        replaced: report.replaced,
        failed: report.failed.len(),
        not_removed: report.not_removed.len(),
        problem: job.problem.clone(),
        failed_files,
    }
}
