//! Tools that start and stop imports, and show their state.

use std::collections::HashMap;
use std::path::PathBuf;

use lumenark_core::{FolderId, ImportJobId};
use lumenark_services::{
    AssistantSettings, ImportJobStore, ImportOptions, ImportSource, ImportedPhoto, ProjectPlace,
    ServiceError, StoredImportJob, export_folders_inside, parse_keywords, prepare_new_files,
};
use rmcp::handler::server::wrapper::{Json, Parameters};
use rmcp::{ErrorData, tool, tool_router};

use super::raw_audit_field;
use crate::dto::{
    ImportFileProblem, ImportFolderRequest, ImportStartedResponse, ImportStatus,
    ImportStatusRequest, ImportStatusResponse, ImportStopRequest, ImportStoppedResponse,
};
use crate::imports::state_name;
use crate::server::{
    LumenarkMcp, MAX_BATCH_IDS, WriteSuccess, catalog_error, internal, invalid, service_error,
};

const DEFAULT_IMPORTS: u32 = 10;
const MAX_IMPORTS: u32 = 50;
/// How many failed files of an import are listed.
const MAX_FAILED_FILES: usize = 100;
/// How many keywords the photos of an import can get.
const MAX_KEYWORDS: usize = 50;

#[tool_router(router = imports_tools, vis = "pub(super)")]
impl LumenarkMcp {
    /// Show what the imports of the desktop application and of this server do.
    #[tool(
        name = "import_status",
        description = "Show the state, progress, and result of recorded imports, newest first, or of one import with its failed files. With an id, the result has the first 200 photos of the import as photo_ids. Changes nothing."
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
        let mut imports: Vec<_> = match id {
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
        if let (Some(id), Some(import)) = (id, imports.first_mut()) {
            let job = loaded.jobs.iter().find(|job| job.id == id);
            let photos = job.map(|job| job.report().photos).unwrap_or_default();
            import.photo_ids = Some(self.photo_ids(&photos)?);
        }
        Ok(Json(ImportStatusResponse {
            imports,
            unreadable,
        }))
    }

    /// Import the photos of a folder in the background.
    #[tool(
        name = "import_folder",
        description = "Start importing the photos of a folder on this computer into the library, and return the ID of the import at once. It runs in the background; ask import_status for its progress and result. Files stay where they are unless copy is true, which copies them to the folder that the user chose for imports in the application. If the library folder is in a project with has_disk_folder, they are copied to the folder of that project instead, unless copy is false. Source files are never deleted. Files whose content is in the library already are skipped. One import at a time."
    )]
    pub(super) fn import_folder(
        &self,
        Parameters(request): Parameters<ImportFolderRequest>,
    ) -> Result<Json<ImportStartedResponse>, ErrorData> {
        let response = self.write("import_folder", &[], move |state| {
            let folder = request.library_folder_id.map(FolderId);
            if let Some(folder) = folder {
                let folder = state.library.folders().iter().find(|f| f.id == folder);
                match folder {
                    None => return Err(invalid("library folder not found")),
                    Some(folder) if folder.rule.is_some() => {
                        return Err(invalid("a smart folder finds its photos itself"));
                    }
                    Some(_) => {}
                }
            }
            let project = state.library.project_place(&state.catalog, folder);
            let project = project.map_err(service_error)?;
            let options = import_options(&request, &self.app_settings()?, project.as_ref())?;
            let source = PathBuf::from(&request.folder);
            let left_out = if options.include_subfolders {
                export_folders_inside(&state.catalog, &source).map_err(service_error)?
            } else {
                Vec::new()
            };
            let path = state.catalog.path().to_path_buf();
            let idle = self.imports.wait_for_none()?;
            if let Some(destination) = &options.destination {
                prepare_new_files(&state.catalog, &destination.path).map_err(refused)?;
            }
            let copies = options.destination.is_some();
            let store = ImportJobStore::next_to(&path);
            let id = store.create(&options).map_err(refused)?.id;
            let started = store
                .start(&state.catalog, id)
                .map_err(refused)
                .and_then(|run| idle.start(id, run, path));
            if let Err(error) = started {
                // Nobody could continue it.
                if let Err(error) = store.remove(id) {
                    tracing::warn!(%error, "failed to forget an import that did not start");
                }
                return Err(error);
            }
            Ok(WriteSuccess::with_detail(
                ImportStartedResponse {
                    id: id.to_string(),
                    left_out_folders: left_out
                        .iter()
                        .map(|folder| folder.display().to_string())
                        .collect(),
                },
                format!(
                    "id={id}; copies={copies}; {}",
                    raw_audit_field(format!("folder={:?}", request.folder)),
                ),
            ))
        })?;
        Ok(Json(response))
    }

    /// Stop an import that this server runs.
    #[tool(
        name = "import_stop",
        description = "Stop an import that import_folder started. Photos that were imported already stay in the library. Also works in read-only mode."
    )]
    pub(super) fn import_stop(
        &self,
        Parameters(request): Parameters<ImportStopRequest>,
    ) -> Result<Json<ImportStoppedResponse>, ErrorData> {
        let response = self.write_inner("import_stop", &[], false, |_| {
            let id = parse_import_id(&request.id)?;
            if !self.imports.stop(id) {
                return Err(invalid(
                    "this server does not run that import; the user can stop imports of the application there",
                ));
            }
            let response = ImportStoppedResponse { id: id.to_string() };
            Ok(WriteSuccess::with_detail(response, format!("id={id}")))
        })?;
        Ok(Json(response))
    }

    /// The first photos that an import added or found in the library.
    fn photo_ids(&self, photos: &[ImportedPhoto]) -> Result<Vec<String>, ErrorData> {
        let state = self.lock_state()?;
        let mut ids = Vec::new();
        for photo in photos {
            if ids.len() == MAX_BATCH_IDS {
                break;
            }
            // Photos can be removed since.
            let found = state.catalog.find_by_path(&photo.path);
            if let Some(image) = found.map_err(catalog_error)? {
                let id = image.id.to_string();
                if !ids.contains(&id) {
                    ids.push(id);
                }
            }
        }
        Ok(ids)
    }
}

/// The import that a client asks for, with the choices of the user for everything else. Photos of a
/// `project` with a folder on disk are copied there, as the app suggests it.
fn import_options(
    request: &ImportFolderRequest,
    settings: &AssistantSettings,
    project: Option<&ProjectPlace>,
) -> Result<ImportOptions, ErrorData> {
    let folder = PathBuf::from(&request.folder);
    if !folder.is_absolute() {
        return Err(invalid("folder must be an absolute path"));
    }
    if !folder.is_dir() {
        return Err(invalid(format!("folder not found: {}", folder.display())));
    }
    let destination = if !request.copy.unwrap_or(project.is_some()) {
        None
    } else if let Some(project) = project {
        Some(settings.import.project_destination(project))
    } else {
        let destination = settings.import.destination();
        Some(destination.ok_or_else(|| {
            invalid(
                "the user has not chosen a folder to copy photos to; they can do it in the import window of the application",
            )
        })?)
    };
    let keywords = request.keywords.clone().unwrap_or_default();
    if keywords.len() > MAX_KEYWORDS {
        return Err(invalid(format!("at most {MAX_KEYWORDS} keywords")));
    }
    Ok(ImportOptions {
        source: ImportSource::Folder(folder),
        include_subfolders: request.include_subfolders.unwrap_or(true),
        selection: None,
        destination,
        folder: request.library_folder_id.map(FolderId),
        new_folder: None,
        recreate_folders: false,
        template: settings.description_template.clone(),
        custom_template: None,
        combines_pairs: settings.import.combines_pairs,
        adjustments: None,
        keywords: parse_keywords(&keywords.join("\n")),
        duplicates: HashMap::new(),
        comparison: Default::default(),
    })
}

/// Why an import cannot start. Nothing changed then.
fn refused(error: ServiceError) -> ErrorData {
    match error {
        ServiceError::JobStore(_) => internal(error.to_string()),
        _ => invalid(error.to_string()),
    }
}

fn parse_import_id(id: &str) -> Result<ImportJobId, ErrorData> {
    let id = uuid::Uuid::parse_str(id).map_err(|_| invalid("invalid import UUID"))?;
    Ok(ImportJobId(id))
}

fn import_status(job: &StoredImportJob, with_files: bool) -> ImportStatus {
    let report = job.report();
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
        state: state_name(job.state).into(),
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
        photo_ids: None,
        failed_files,
    }
}
