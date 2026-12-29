//! Shared state, safety, resources, and prompts for the MCP server.

use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};

use lumenark_catalog::{
    AuditEntry, AuditOutcome, AuditRecord, Catalog, CatalogError, bounded_audit_detail,
    bounded_audit_text,
};
use lumenark_core::{Flag, Folder, ImageId, Keyword, LayerId, Place};
use lumenark_image::Renderer;
use lumenark_services::{
    AssistantSettings, Library, ServiceError, back_up_before_update, builtin_presets,
};
use rmcp::{
    ErrorData, RoleServer, ServerHandler,
    model::{
        ErrorCode, GetPromptRequestParams, GetPromptResponse, GetPromptResult, Implementation,
        ListPromptsResult, ListResourceTemplatesResult, ListResourcesResult,
        PaginatedRequestParams, Prompt, PromptArgument, PromptMessage, ReadResourceRequestParams,
        ReadResourceResponse, ReadResourceResult, Resource, ResourceContents, ResourceTemplate,
        Role, ServerCapabilities, ServerConfig,
    },
    service::RequestContext,
    tool_handler,
};
use serde_json::{Value, json};
use tokio::sync::Semaphore;

use crate::dto::{AuditEntryInfo, FolderInfo, KeywordInfo, SettingInfo};
use crate::error::McpError;
use crate::file_lock::{FileLock, acquire_locks, normalize_options, normalize_path};
use crate::imports::Imports;
use crate::refresh::Presets;
use crate::render::{MAX_URI_CHARS, invalid_resource_uri};
use crate::settings::{FieldOrigin, HeadlessSettings, McpOptions, SettingsOrigins};

pub const MAX_BATCH_IDS: usize = 200;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CommitStatus {
    Clean,
    Committed,
    Unknown,
}

impl CommitStatus {
    fn as_str(self) -> &'static str {
        match self {
            Self::Clean => "clean",
            Self::Committed => "committed",
            Self::Unknown => "unknown",
        }
    }
}

#[cfg(test)]
#[derive(Debug, Clone, Copy)]
pub(crate) enum PostCommitFailure {
    Committed,
    Unknown,
}

/// The single owner of all mutable catalog-facing state.
pub(crate) struct McpState {
    pub catalog: Catalog,
    pub library: Library,
    /// The state of the catalog that `library` contains, see [`Catalog::version_of_others`].
    pub catalog_version: i64,
    pub presets: Presets,
    /// Finished operations whose audit outcome still needs to be persisted.
    pub pending_audits: Vec<PendingAudit>,
    pub commit_status: CommitStatus,
    pub reconcile_library: bool,
    pub needs_restart: bool,
    pub deferred_error: Option<String>,
    #[cfg(test)]
    pub service_calls: usize,
    #[cfg(test)]
    pub post_commit_failure_on_call: Option<(usize, PostCommitFailure)>,
    #[cfg(test)]
    pub fail_audit_finishes: bool,
    #[cfg(test)]
    pub fail_audit_after_finish: bool,
    #[cfg(test)]
    pub post_commit_failure: Option<PostCommitFailure>,
    #[cfg(test)]
    pub fail_library_reload: bool,
}

/// Audit finalization that can be retried before the next write or audit-list request.
#[derive(Debug, Clone)]
pub(crate) struct PendingAudit {
    pub id: i64,
    pub outcome: AuditOutcome,
    pub detail: Option<String>,
}

/// A successful write and the audit outcome to record for it.
pub(crate) struct WriteSuccess<T> {
    pub value: T,
    pub outcome: AuditOutcome,
    pub detail: Option<String>,
}

impl<T> WriteSuccess<T> {
    pub fn with_outcome(value: T, outcome: AuditOutcome, detail: Option<String>) -> Self {
        Self {
            value,
            outcome,
            detail,
        }
    }

    pub fn with_detail(value: T, detail: impl Into<String>) -> Self {
        Self::with_outcome(value, AuditOutcome::Success, Some(detail.into()))
    }
}

pub(crate) fn track_service<T>(
    state: &mut McpState,
    result: Result<T, ServiceError>,
    catalog_changed: impl FnOnce(&T) -> bool,
) -> Result<T, ErrorData> {
    match result {
        Ok(value) => {
            let catalog_changed = catalog_changed(&value);
            if catalog_changed && state.commit_status == CommitStatus::Clean {
                state.commit_status = CommitStatus::Committed;
            }
            state.reconcile_library |= catalog_changed;
            #[cfg(test)]
            {
                state.service_calls += 1;
                if state
                    .post_commit_failure_on_call
                    .is_some_and(|(call, _)| call == state.service_calls)
                {
                    state.post_commit_failure = state
                        .post_commit_failure_on_call
                        .take()
                        .map(|(_, failure)| failure);
                }
            }
            #[cfg(test)]
            if let Some(failure) = state.post_commit_failure.take() {
                let message = match failure {
                    PostCommitFailure::Committed => {
                        state.commit_status = CommitStatus::Committed;
                        "injected definite post-commit failure"
                    }
                    PostCommitFailure::Unknown => {
                        state.commit_status = CommitStatus::Unknown;
                        "injected uncertain post-commit failure"
                    }
                };
                state.deferred_error = Some(message.to_string());
                return Err(internal(message));
            }
            Ok(value)
        }
        Err(error) if service_client_error(&error) => Err(service_error(error)),
        Err(error) => {
            state.commit_status = CommitStatus::Unknown;
            state.reconcile_library = true;
            let error = service_error(error);
            state.deferred_error = Some(error.message.to_string());
            Err(error)
        }
    }
}

pub(crate) fn record_session_success(state: &mut McpState) {
    if state.commit_status == CommitStatus::Clean {
        state.commit_status = CommitStatus::Committed;
    }
}

fn reconcile_uncertain(state: &mut McpState) -> Result<(), ErrorData> {
    if state.commit_status != CommitStatus::Unknown || !state.reconcile_library {
        return Ok(());
    }
    #[cfg(test)]
    if state.fail_library_reload {
        state.needs_restart = true;
        return Err(internal("injected library reconciliation failure"));
    }
    match Library::load(&state.catalog) {
        Ok(library) => {
            state.library = library;
            state.reconcile_library = false;
            Ok(())
        }
        Err(error) => {
            state.needs_restart = true;
            Err(internal(format!(
                "operation outcome is unknown and library reconciliation failed; restart the server before any further work: {error}"
            )))
        }
    }
}

fn reset_commit_tracking(state: &mut McpState) {
    state.commit_status = CommitStatus::Clean;
    state.reconcile_library = false;
    state.deferred_error = None;
    #[cfg(test)]
    {
        state.service_calls = 0;
    }
}

fn result_error<T: serde::Serialize>(
    message: String,
    status: CommitStatus,
    value: &T,
) -> ErrorData {
    let result = serde_json::to_value(value).unwrap_or(Value::Null);
    ErrorData::internal_error(
        message,
        Some(json!({"commit_status": status.as_str(), "result": result})),
    )
}

fn cause_error(message: String, status: CommitStatus, cause: &ErrorData) -> ErrorData {
    ErrorData::internal_error(
        message,
        Some(json!({
            "commit_status": status.as_str(),
            "original_error": cause.message.to_string(),
        })),
    )
}

fn finalize_or_queue(state: &mut McpState, pending: PendingAudit) -> Result<(), ErrorData> {
    if let Err(error) = finish_tracked(state, &pending) {
        state.pending_audits.push(pending);
        return Err(error);
    }
    Ok(())
}

fn complete_operation<T: serde::Serialize>(
    state: &mut McpState,
    audit_id: i64,
    target_note: Option<String>,
    outcome: Result<WriteSuccess<T>, ErrorData>,
) -> Result<T, ErrorData> {
    match outcome {
        Ok(success) => complete_success(state, audit_id, target_note, success),
        Err(error) => complete_failure(state, audit_id, target_note, error),
    }
}

fn complete_success<T: serde::Serialize>(
    state: &mut McpState,
    audit_id: i64,
    target_note: Option<String>,
    success: WriteSuccess<T>,
) -> Result<T, ErrorData> {
    let status = state.commit_status;
    if let Err(reconciliation) = reconcile_uncertain(state) {
        let detail = complete_audit_detail(
            status,
            state.deferred_error.clone(),
            Some(format!("reconciliation failed: {}", reconciliation.message)),
            target_note,
            success.detail.clone(),
        );
        let audit = finalize_or_queue(
            state,
            PendingAudit {
                id: audit_id,
                outcome: AuditOutcome::Error,
                detail,
            },
        );
        let mut client = result_error(
            format!(
                "{}; the operation result is included as error data",
                reconciliation.message
            ),
            status,
            &success.value,
        );
        if let Err(audit_error) = audit {
            client = result_error(
                format!(
                    "{}; audit finalization also failed: {audit_error}",
                    client.message
                ),
                status,
                &success.value,
            );
        }
        return Err(client);
    }

    if let Some(deferred) = state.deferred_error.clone() {
        let detail = complete_audit_detail(
            status,
            Some(deferred.clone()),
            None,
            target_note.clone(),
            success.detail.clone(),
        );
        let audit = finalize_or_queue(
            state,
            PendingAudit {
                id: audit_id,
                outcome: success.outcome,
                detail,
            },
        );
        let mut client = result_error(
            format!(
                "operation completed with a deferred {} item error; verify the catalog before retrying. Item results are included. Deferred error: {deferred}",
                status.as_str()
            ),
            status,
            &success.value,
        );
        if let Err(audit_error) = audit {
            client = result_error(
                format!(
                    "{}; audit finalization also failed: {audit_error}",
                    client.message
                ),
                status,
                &success.value,
            );
        }
        return Err(client);
    }

    let pending = PendingAudit {
        id: audit_id,
        outcome: success.outcome,
        detail: merge_details(target_note, success.detail),
    };
    match finalize_or_queue(state, pending) {
        Ok(()) => Ok(success.value),
        Err(audit_error) => {
            let reason = match status {
                CommitStatus::Clean => {
                    "operation completed without a catalog mutation, but audit finalization failed"
                }
                CommitStatus::Committed => {
                    "operation committed, but audit finalization failed; do not retry the operation"
                }
                CommitStatus::Unknown => {
                    "operation outcome is unknown and audit finalization failed; do not retry until the catalog is verified"
                }
            };
            Err(result_error(
                format!("{reason}. Audit record {audit_id}: {audit_error}"),
                status,
                &success.value,
            ))
        }
    }
}

fn complete_failure<T>(
    state: &mut McpState,
    audit_id: i64,
    target_note: Option<String>,
    error: ErrorData,
) -> Result<T, ErrorData> {
    let status = state.commit_status;
    let reconciliation = reconcile_uncertain(state).err();
    let operation_detail = error.message.to_string();
    let detail = complete_audit_detail(
        status,
        state.deferred_error.clone(),
        reconciliation
            .as_ref()
            .map(|reconciliation| format!("reconciliation failed: {}", reconciliation.message)),
        target_note,
        Some(operation_detail.clone()),
    );
    let outcome = if status == CommitStatus::Clean && error.code == ErrorCode::INVALID_PARAMS {
        AuditOutcome::Rejected
    } else {
        AuditOutcome::Error
    };
    let audit = finalize_or_queue(
        state,
        PendingAudit {
            id: audit_id,
            outcome,
            detail,
        },
    );
    let mut client = match (status, reconciliation) {
        (_, Some(reconciliation)) => cause_error(
            format!(
                "operation outcome is unknown and reconciliation failed; restart before further work. Original error: {operation_detail}; reconciliation: {}",
                reconciliation.message
            ),
            status,
            &error,
        ),
        (CommitStatus::Clean, None) => error,
        (CommitStatus::Committed, None) => cause_error(
            format!(
                "operation committed before a later step failed; do not retry the operation. Original error: {operation_detail}"
            ),
            status,
            &error,
        ),
        (CommitStatus::Unknown, None) => cause_error(
            format!(
                "operation outcome is unknown; the library was reloaded, but do not retry until the catalog is verified. Original error: {operation_detail}"
            ),
            status,
            &error,
        ),
    };
    if let Err(audit_error) = audit {
        let reason = match status {
            CommitStatus::Clean => "operation failed",
            CommitStatus::Committed => "operation committed before audit finalization failed",
            CommitStatus::Unknown => "operation outcome is unknown",
        };
        client = cause_error(
            format!(
                "{reason}; audit finalization also failed for record {audit_id}: {audit_error}. Previous error: {}",
                client.message
            ),
            status,
            &client,
        );
    }
    Err(client)
}

/// The MCP server over one catalog.
pub struct LumenarkMcp {
    pub(crate) state: Mutex<McpState>,
    pub(crate) settings: Mutex<HeadlessSettings>,
    pub(crate) options: McpOptions,
    pub(crate) settings_origins: SettingsOrigins,
    /// MCP tightening is session-local; the file-backed value is operator-only.
    pub(crate) session_read_only: AtomicBool,
    /// Initialized on the first render so non-rendering use needs no GPU.
    pub(crate) renderer: Arc<OnceLock<Arc<Renderer>>>,
    /// Bounds full-source memory and keeps renderer notices request-local.
    pub(crate) render_permit: Arc<Semaphore>,
    /// Providers get one photo after the other.
    pub(crate) ai_permit: Semaphore,
    /// The import that a client started.
    pub(crate) imports: Arc<Imports>,
    #[cfg(test)]
    pub(crate) render_waiting: Option<Arc<tokio::sync::mpsc::UnboundedSender<()>>>,
    #[cfg(test)]
    pub(crate) write_started: Option<std::sync::Arc<std::sync::Barrier>>,
    #[cfg(test)]
    pub(crate) write_release: Option<std::sync::Arc<std::sync::Barrier>>,
    // Declared last so all catalog users are dropped before ownership is released.
    _locks: Vec<FileLock>,
}

impl LumenarkMcp {
    /// Open an in-memory server with memory-only settings and no preset files.
    /// File-backed catalogs must use [`Self::open`] so locking precedes migration.
    pub fn new(catalog: Catalog) -> Result<Self, McpError> {
        Self::with_options(catalog, McpOptions::default())
    }

    /// Normalize, lock, and open a file-backed catalog before any migration.
    pub fn open(path: &std::path::Path, mut options: McpOptions) -> Result<Self, McpError> {
        let path = normalize_path(path, false)?;
        normalize_options(&mut options)?;
        let locks = acquire_locks(&path, &options)?;
        // The user can only go back to an older version of the app with a backup.
        let backup = back_up_before_update(&path).map_err(McpError::Backup)?;
        if let Some(backup) = backup {
            tracing::info!(path = %backup.path.display(), "backed up the catalog before its update");
        }
        let catalog = Catalog::open(&path)?;
        Self::build(catalog, options, locks)
    }

    /// Open an in-memory catalog with explicit configuration. This is
    /// crate-private so file-backed embedders cannot migrate before locking.
    pub(crate) fn with_options(
        catalog: Catalog,
        mut options: McpOptions,
    ) -> Result<Self, McpError> {
        if catalog.path() != std::path::Path::new(":memory:") {
            return Err(McpError::Lock(
                "an existing file-backed catalog must be opened with LumenarkMcp::open".to_string(),
            ));
        }
        normalize_options(&mut options)?;
        let locks = acquire_locks(catalog.path(), &options)?;
        Self::build(catalog, options, locks)
    }

    fn build(
        catalog: Catalog,
        options: McpOptions,
        locks: Vec<FileLock>,
    ) -> Result<Self, McpError> {
        let recovered = catalog.recover_interrupted_audits()?;
        if recovered > 0 {
            tracing::warn!(
                recovered,
                "marked interrupted MCP audit outcomes as unknown after restart"
            );
        }
        let (settings, settings_origins) = options.load_settings_detailed()?;
        // Changes by the app are short, but there can be many while it imports photos.
        catalog.set_patient()?;
        let catalog_version = catalog.version_of_others()?;
        let library = Library::load(&catalog)?;
        let presets = Presets::load(&options)?;
        Ok(Self {
            state: Mutex::new(McpState {
                catalog,
                library,
                catalog_version,
                presets,
                pending_audits: Vec::new(),
                commit_status: CommitStatus::Clean,
                reconcile_library: false,
                needs_restart: false,
                deferred_error: None,
                #[cfg(test)]
                service_calls: 0,
                #[cfg(test)]
                post_commit_failure_on_call: None,
                #[cfg(test)]
                fail_audit_finishes: false,
                #[cfg(test)]
                fail_audit_after_finish: false,
                #[cfg(test)]
                post_commit_failure: None,
                #[cfg(test)]
                fail_library_reload: false,
            }),
            settings: Mutex::new(settings),
            options,
            settings_origins,
            session_read_only: AtomicBool::new(false),
            renderer: Arc::new(OnceLock::new()),
            render_permit: Arc::new(Semaphore::new(1)),
            ai_permit: Semaphore::new(1),
            imports: Arc::default(),
            #[cfg(test)]
            render_waiting: None,
            #[cfg(test)]
            write_started: None,
            #[cfg(test)]
            write_release: None,
            _locks: locks,
        })
    }

    pub(crate) fn lock_state(&self) -> Result<MutexGuard<'_, McpState>, ErrorData> {
        let mut state = self
            .state
            .lock()
            .map_err(|_| internal("catalog state lock poisoned"))?;
        if state.needs_restart {
            return Err(internal(
                "catalog state is unsafe after an uncertain write and failed reconciliation; restart the server",
            ));
        }
        state.refresh().map_err(|error| {
            internal(format!("cannot read changes by the application: {error}"))
        })?;
        Ok(state)
    }

    /// Audit records remain readable for diagnosis even when other state is poisoned.
    pub(crate) fn lock_state_for_audit(&self) -> Result<MutexGuard<'_, McpState>, ErrorData> {
        self.state
            .lock()
            .map_err(|_| internal("catalog state lock poisoned"))
    }

    pub(crate) fn lock_settings(&self) -> Result<MutexGuard<'_, HeadlessSettings>, ErrorData> {
        self.settings
            .lock()
            .map_err(|_| internal("settings lock poisoned"))
    }

    pub(crate) fn parse_id(id: &str) -> Result<ImageId, ErrorData> {
        let uuid = uuid::Uuid::parse_str(id)
            .map_err(|error| invalid(format!("invalid image id '{id}': {error}")))?;
        Ok(ImageId(uuid))
    }

    pub(crate) fn parse_layer_id(id: &str) -> Result<LayerId, ErrorData> {
        let uuid = uuid::Uuid::parse_str(id)
            .map_err(|error| invalid(format!("invalid layer id '{id}': {error}")))?;
        Ok(LayerId(uuid))
    }

    pub(crate) fn parse_ids(ids: &[String]) -> Result<Vec<ImageId>, ErrorData> {
        if ids.is_empty() {
            return Err(invalid("at least one image id is required"));
        }
        if ids.len() > MAX_BATCH_IDS {
            return Err(invalid(format!(
                "at most {MAX_BATCH_IDS} image ids may be changed in one call"
            )));
        }
        let mut seen = HashSet::with_capacity(ids.len());
        ids.iter()
            .map(|id| {
                let parsed = Self::parse_id(id)?;
                if !seen.insert(parsed) {
                    return Err(invalid(format!("duplicate image id: {parsed}")));
                }
                Ok(parsed)
            })
            .collect()
    }

    pub(crate) fn ensure_images(state: &McpState, ids: &[ImageId]) -> Result<(), ErrorData> {
        if let Some(missing) = ids.iter().find(|id| state.library.image(**id).is_none()) {
            return Err(invalid(format!("image not found: {missing}")));
        }
        Ok(())
    }

    /// Run a write with the normal read-only safety check and audit trail.
    pub(crate) fn write<T: serde::Serialize>(
        &self,
        tool: &str,
        targets: &[String],
        operation: impl FnOnce(&mut McpState) -> Result<WriteSuccess<T>, ErrorData>,
    ) -> Result<T, ErrorData> {
        self.write_inner(tool, targets, true, operation)
    }

    /// Variant for the settings operation, which performs its own more precise
    /// read-only policy before calling this method.
    pub(crate) fn write_inner<T: serde::Serialize>(
        &self,
        tool: &str,
        targets: &[String],
        enforce_read_only: bool,
        operation: impl FnOnce(&mut McpState) -> Result<WriteSuccess<T>, ErrorData>,
    ) -> Result<T, ErrorData> {
        // Every nested acquisition follows state -> settings. In particular, a
        // settings write cannot change policy between this check and mutation.
        let mut state = self.lock_state()?;
        retry_pending_audits(&mut state)?;
        reset_commit_tracking(&mut state);
        let read_only = {
            let settings = self.lock_settings()?;
            self.is_read_only(&settings)
        };
        let (audit_targets, target_note) = bounded_audit_targets(targets);

        if enforce_read_only && read_only {
            let message = merge_details(
                target_note,
                Some("write rejected because headless read-only mode is enabled".to_string()),
            );
            let audit_id = begin_audit(&state.catalog, tool, &audit_targets, message.as_deref())?;
            let pending = PendingAudit {
                id: audit_id,
                outcome: AuditOutcome::Rejected,
                detail: message.clone(),
            };
            if let Err(audit_error) = finish_tracked(&state, &pending) {
                state.pending_audits.push(pending);
                let rejection =
                    invalid("write rejected because headless read-only mode is enabled");
                return Err(cause_error(
                    format!(
                        "write was rejected, but audit finalization failed for record {audit_id}; no mutation occurred: {audit_error}"
                    ),
                    CommitStatus::Clean,
                    &rejection,
                ));
            }
            return Err(invalid(
                "write rejected because headless read-only mode is enabled",
            ));
        }

        #[cfg(test)]
        if tool == "library_set_rating" {
            if let Some(barrier) = &self.write_started {
                barrier.wait();
            }
            if let Some(barrier) = &self.write_release {
                barrier.wait();
            }
        }

        // Starting the record is deliberately before the mutation. If it fails,
        // the operation is not allowed to proceed without an audit trail.
        let audit_id = begin_audit(&state.catalog, tool, &audit_targets, target_note.as_deref())?;
        let outcome = operation(&mut state);
        let result = complete_operation(&mut state, audit_id, target_note, outcome);
        reset_commit_tracking(&mut state);
        result
    }

    pub(crate) fn is_read_only(&self, settings: &HeadlessSettings) -> bool {
        settings.read_only
            || self.options.read_only
            || self.session_read_only.load(Ordering::Acquire)
    }

    /// Record and refuse a call that changes something later, so that no slow work is done for nothing.
    pub(crate) fn refuse_if_read_only(
        &self,
        tool: &str,
        targets: &[String],
    ) -> Result<(), ErrorData> {
        let is_read_only = {
            let settings = self.lock_settings()?;
            self.is_read_only(&settings)
        };
        if is_read_only {
            self.write(tool, targets, |_| {
                Err::<WriteSuccess<()>, _>(invalid("read-only mode changed during the call"))
            })?;
        }
        Ok(())
    }

    /// What the user chose in the app, as it is now.
    pub(crate) fn app_settings(&self) -> Result<AssistantSettings, ErrorData> {
        let Some(path) = &self.options.app_settings_path else {
            return Ok(AssistantSettings::default());
        };
        AssistantSettings::load(path)
            .map_err(|error| internal(format!("cannot read the settings of the app: {error}")))
    }

    pub(crate) fn setting_info(&self, key: &str) -> Result<SettingInfo, ErrorData> {
        let settings = self.lock_settings()?;
        let session_read_only = self.session_read_only.load(Ordering::Acquire);
        let (read_only_source, read_only_persisted) = if session_read_only {
            ("session", false)
        } else if self.options.read_only {
            ("startup-override", false)
        } else {
            let origin = self.settings_origins.read_only;
            (origin.as_str(), origin == FieldOrigin::File)
        };
        let audit_origin = self.settings_origins.audit_limit;
        let path_value = |path: &Option<std::path::PathBuf>| {
            path.as_ref()
                .map(|path| Value::String(path.display().to_string()))
                .unwrap_or(Value::Null)
        };
        let info = match key {
            "read_only" => SettingInfo {
                key: key.to_string(),
                value: Value::Bool(self.is_read_only(&settings)),
                mutable: true,
                persisted: read_only_persisted,
                source: read_only_source.to_string(),
                description:
                    "Reject writes. Clients may enable this for the current session but never disable it; the JSON file is operator-controlled."
                        .to_string(),
            },
            "audit_limit" => SettingInfo {
                key: key.to_string(),
                value: json!(settings.audit_limit),
                mutable: false,
                persisted: audit_origin == FieldOrigin::File,
                source: audit_origin.as_str().to_string(),
                description: "Operator-configured default page size for mcp_audit_list. Each request may independently choose 1–10000 records."
                    .to_string(),
            },
            "transport" => SettingInfo {
                key: key.to_string(),
                value: Value::String("stdio".to_string()),
                mutable: false,
                persisted: false,
                source: "fixed".to_string(),
                description: "Fixed transport for this headless phase.".to_string(),
            },
            "develop_presets_path" => SettingInfo {
                key: key.to_string(),
                value: path_value(&self.options.develop_presets_path),
                mutable: false,
                persisted: false,
                source: "startup".to_string(),
                description: "Startup-only develop preset JSON path.".to_string(),
            },
            "export_presets_path" => SettingInfo {
                key: key.to_string(),
                value: path_value(&self.options.export_presets_path),
                mutable: false,
                persisted: false,
                source: "startup".to_string(),
                description: "Startup-only export preset JSON path.".to_string(),
            },
            "settings_path" => SettingInfo {
                key: key.to_string(),
                value: path_value(&self.options.settings_path),
                mutable: false,
                persisted: false,
                source: "startup".to_string(),
                description: "Startup-only headless settings JSON path.".to_string(),
            },
            _ => return Err(invalid(format!("unknown setting '{key}'"))),
        };
        Ok(info)
    }
}

const MAX_AUDIT_TARGET_CHARS: usize = 128;
pub(crate) const AUDIT_RAW_FIELD_CHARS: usize = 512;
pub(crate) const AUDIT_COLLECTION_FIELD_CHARS: usize = 1_024;
const AUDIT_STATUS_FIELD_CHARS: usize = 128;
const AUDIT_ERROR_FIELD_CHARS: usize = 768;
const AUDIT_NOTE_FIELD_CHARS: usize = 256;
const AUDIT_OPERATION_FIELD_CHARS: usize = 2_048;

/// Bound raw metadata before it reaches SQLite. Valid batches of 200 UUIDs fit
/// without truncation; malformed oversized input cannot create huge audit rows.
fn bounded_audit_targets(targets: &[String]) -> (Vec<String>, Option<String>) {
    let mut bounded = false;
    let result = targets
        .iter()
        .take(MAX_BATCH_IDS)
        .map(|target| {
            if target.chars().count() > MAX_AUDIT_TARGET_CHARS {
                bounded = true;
            }
            target.chars().take(MAX_AUDIT_TARGET_CHARS).collect()
        })
        .collect::<Vec<String>>();
    if targets.len() > MAX_BATCH_IDS {
        bounded = true;
    }
    let note = bounded.then(|| {
        format!(
            "audit targets bounded to {MAX_BATCH_IDS} IDs and {MAX_AUDIT_TARGET_CHARS} characters per ID"
        )
    });
    (result, note)
}

fn audit_segment(detail: Option<String>, max_chars: usize) -> Option<String> {
    detail
        .filter(|detail| !detail.is_empty())
        .map(|detail| bounded_audit_text(&detail, max_chars))
}

fn join_audit_segments(segments: &[Option<String>]) -> Option<String> {
    let mut detail = String::new();
    for segment in segments.iter().flatten() {
        if !detail.is_empty() {
            detail.push_str("; ");
        }
        detail.push_str(segment);
    }
    (!detail.is_empty()).then(|| bounded_audit_detail(&detail))
}

fn merge_details(first: Option<String>, second: Option<String>) -> Option<String> {
    join_audit_segments(&[
        audit_segment(first, AUDIT_NOTE_FIELD_CHARS),
        audit_segment(second, AUDIT_OPERATION_FIELD_CHARS),
    ])
}

/// Each safety field has an independent budget. Even with every segment present,
/// their 3,968 characters plus four separators fit within the 4,096 total.
fn complete_audit_detail(
    status: CommitStatus,
    deferred: Option<String>,
    reconciliation: Option<String>,
    target_note: Option<String>,
    operation: Option<String>,
) -> Option<String> {
    join_audit_segments(&[
        audit_segment(
            Some(format!("commit_status={}", status.as_str())),
            AUDIT_STATUS_FIELD_CHARS,
        ),
        audit_segment(
            deferred.map(|deferred| format!("deferred_error={deferred}")),
            AUDIT_ERROR_FIELD_CHARS,
        ),
        audit_segment(reconciliation, AUDIT_ERROR_FIELD_CHARS),
        audit_segment(target_note, AUDIT_NOTE_FIELD_CHARS),
        audit_segment(operation, AUDIT_OPERATION_FIELD_CHARS),
    ])
}

fn finish_tracked(state: &McpState, pending: &PendingAudit) -> Result<(), ErrorData> {
    #[cfg(test)]
    if state.fail_audit_finishes {
        return Err(internal("injected audit finalization failure"));
    }
    finish_audit(
        &state.catalog,
        pending.id,
        pending.outcome,
        pending.detail.as_deref(),
    )?;
    #[cfg(test)]
    if state.fail_audit_after_finish {
        return Err(internal(
            "injected audit failure after the outcome was persisted",
        ));
    }
    Ok(())
}

/// Finish outcomes left by a prior committed/failed operation before any new
/// write or audit listing. A still-failing finalization blocks new writes, not retries of
/// the already-completed mutation.
pub(crate) fn retry_pending_audits(state: &mut McpState) -> Result<(), ErrorData> {
    while !state.pending_audits.is_empty() {
        let pending = state.pending_audits[0].clone();
        if pending_audit_is_persisted(state, &pending)? {
            state.pending_audits.remove(0);
            continue;
        }
        match finish_tracked(state, &pending) {
            Ok(()) => {
                state.pending_audits.remove(0);
            }
            Err(error) => {
                // SQLite can report an I/O error after committing the UPDATE.
                // Accept only the exact outcome and bounded detail we intended;
                // a different finished record remains blocked for diagnosis.
                if pending_audit_is_persisted(state, &pending)? {
                    state.pending_audits.remove(0);
                    continue;
                }
                return Err(internal(format!(
                    "audit finalization for record {} is still failing; no new catalog operation was started: {error}",
                    pending.id
                )));
            }
        }
    }
    Ok(())
}

fn pending_audit_is_persisted(state: &McpState, pending: &PendingAudit) -> Result<bool, ErrorData> {
    let expected_detail = pending.detail.as_deref().map(bounded_audit_detail);
    let entry = state.catalog.get_audit(pending.id).map_err(catalog_error)?;
    Ok(entry.is_some_and(|entry| {
        entry.finished_at.is_some()
            && entry.outcome == pending.outcome
            && entry.detail == expected_detail
    }))
}

pub(crate) fn begin_audit(
    catalog: &Catalog,
    tool: &str,
    targets: &[String],
    detail: Option<&str>,
) -> Result<i64, ErrorData> {
    let detail = detail.map(bounded_audit_detail);
    catalog
        .begin_audit(AuditRecord {
            transport: "stdio",
            actor: "local",
            tool,
            target_ids: targets,
            detail: detail.as_deref(),
        })
        .map_err(catalog_error)
}

pub(crate) fn finish_audit(
    catalog: &Catalog,
    id: i64,
    outcome: AuditOutcome,
    detail: Option<&str>,
) -> Result<(), ErrorData> {
    let detail = detail.map(bounded_audit_detail);
    catalog
        .finish_audit(id, outcome, detail.as_deref())
        .map_err(catalog_error)
}

pub(crate) fn invalid(message: impl Into<String>) -> ErrorData {
    ErrorData::invalid_params(message.into(), None)
}

pub(crate) fn internal(message: impl Into<String>) -> ErrorData {
    ErrorData::internal_error(message.into(), None)
}

fn catalog_client_error(error: &CatalogError) -> bool {
    matches!(
        error,
        CatalogError::ImageNotFound(_)
            | CatalogError::EntryNotFound
            | CatalogError::NameExists(_)
            | CatalogError::InvalidKeyword
            | CatalogError::InsideItself
            | CatalogError::SmartFolder
            | CatalogError::NoOriginal
            | CatalogError::NotAllowed
            | CatalogError::ProjectNesting
    )
}

pub(crate) fn catalog_error(error: CatalogError) -> ErrorData {
    if catalog_client_error(&error) {
        invalid(error.to_string())
    } else {
        internal(error.to_string())
    }
}

fn service_client_error(error: &ServiceError) -> bool {
    match error {
        ServiceError::Catalog(catalog) => catalog_client_error(catalog),
        ServiceError::LayerNotFound(_)
        | ServiceError::NotAGroup(_)
        | ServiceError::PresetMissing(_)
        | ServiceError::NestedRule
        | ServiceError::NothingToGroup
        | ServiceError::NotABrush(_)
        | ServiceError::MaskIndexOutOfBounds(_)
        | ServiceError::InvalidParameter(_) => true,
        _ => false,
    }
}

pub(crate) fn service_error(error: ServiceError) -> ErrorData {
    if service_client_error(&error) {
        invalid(error.to_string())
    } else {
        internal(error.to_string())
    }
}

pub(crate) fn flag_name(flag: Flag) -> &'static str {
    match flag {
        Flag::Pick => "pick",
        Flag::Reject => "reject",
        Flag::None => "none",
    }
}

pub(crate) fn folder_info(state: &McpState, folder: &Folder) -> FolderInfo {
    let has_disk_folder = folder.is_project && {
        let place = state.library.project_place(&state.catalog, Some(folder.id));
        place.is_ok_and(|place| place.is_some())
    };
    FolderInfo {
        id: folder.id.0,
        name: folder.name.clone(),
        parent_id: folder.parent.map(|parent| parent.0),
        is_smart: folder.rule.is_some(),
        is_project: folder.is_project,
        has_disk_folder,
        rule: folder
            .rule
            .as_ref()
            .and_then(|rule| serde_json::to_value(rule).ok()),
        photo_count: state.library.count(Place::Folder(folder.id)),
    }
}

pub(crate) fn keyword_info(state: &McpState, keyword: &Keyword) -> KeywordInfo {
    KeywordInfo {
        id: keyword.id.0,
        name: keyword.name.clone(),
        parent_id: keyword.parent.map(|parent| parent.0),
        photo_count: state.library.count(Place::Keyword(keyword.id)),
    }
}

pub(crate) fn audit_info(entry: AuditEntry) -> AuditEntryInfo {
    AuditEntryInfo {
        id: entry.id,
        created_at: entry.created_at.to_rfc3339(),
        finished_at: entry.finished_at.map(|time| time.to_rfc3339()),
        transport: entry.transport,
        actor: entry.actor,
        tool: entry.tool,
        target_ids: entry.target_ids,
        outcome: entry.outcome.as_str().to_string(),
        detail: entry.detail,
    }
}

fn schema_resource(state: &McpState) -> Result<Value, ErrorData> {
    let schema = state.catalog.schema_snapshot().map_err(catalog_error)?;
    Ok(json!({
        "version": schema.version,
        "objects": schema.objects.into_iter().map(|object| json!({
            "kind": object.kind,
            "name": object.name,
            "sql": object.sql,
        })).collect::<Vec<_>>(),
    }))
}

fn presets_resource(state: &McpState) -> Result<Value, ErrorData> {
    let develop = state
        .presets
        .develop
        .presets()
        .iter()
        .map(|preset| {
            json!({"kind": "develop", "name": preset.name, "builtin": false, "preset": preset})
        })
        .collect::<Vec<_>>();
    let export = builtin_presets()
        .iter()
        .map(|preset| {
            json!({"kind": "export", "name": preset.name, "builtin": true, "preset": preset})
        })
        .chain(state.presets.export.presets().iter().map(|preset| {
            json!({"kind": "export", "name": preset.name, "builtin": false, "preset": preset})
        }))
        .collect::<Vec<_>>();
    Ok(json!({"develop": develop, "export": export}))
}

fn json_resource(uri: String, value: Value) -> ReadResourceResponse {
    ReadResourceResult::new(vec![
        ResourceContents::text(value.to_string(), uri).with_mime_type("application/json"),
    ])
    .into()
}

fn prompt_definition(name: &str) -> Option<Prompt> {
    let (description, arguments) = match name {
        "cull-shoot" => (
            "Guide an agent through selecting and reviewing a photo shoot.",
            vec![
                PromptArgument::new("image_ids")
                    .with_description("Optional image IDs to review")
                    .with_required(false),
            ],
        ),
        "export-web-gallery" => (
            "Guide an agent through preparing a web gallery; export tools are a follow-up phase.",
            vec![
                PromptArgument::new("preset")
                    .with_description("Optional export preset name")
                    .with_required(false),
            ],
        ),
        "batch-retouch" => (
            "Guide an agent through applying a develop preset to a batch of photos.",
            vec![
                PromptArgument::new("image_ids")
                    .with_description("Image IDs to retouch")
                    .with_required(true),
                PromptArgument::new("preset")
                    .with_description("Develop preset name")
                    .with_required(true),
            ],
        ),
        _ => return None,
    };
    Some(Prompt::new(name, Some(description), Some(arguments)))
}

fn prompt_text(name: &str, request: &GetPromptRequestParams) -> Result<String, ErrorData> {
    let argument = |key: &str, required: bool| -> Result<String, ErrorData> {
        match request
            .arguments
            .as_ref()
            .and_then(|arguments| arguments.get(key))
        {
            Some(Value::String(text)) if required && text.trim().is_empty() => Err(invalid(
                format!("prompt argument '{key}' must be a non-empty string"),
            )),
            Some(Value::String(text)) => Ok(text.clone()),
            Some(_) => Err(invalid(format!("prompt argument '{key}' must be a string"))),
            None if required => Err(invalid(format!(
                "prompt argument '{key}' must be a non-empty string"
            ))),
            None => Ok(String::new()),
        }
    };
    let required = name == "batch-retouch";
    let ids = argument("image_ids", required)?;
    let preset = argument("preset", required)?;
    let text = match name {
        "cull-shoot" => format!(
            "Review the shoot with library_search and library_get_image. Image IDs: {ids}. \n\
             Use ratings, labels, flags, and keywords to record culling decisions. \n\
             There is no tool that finds blurred photos or closed eyes. Look at the photos with \
             develop_export_render, and do not claim that an analysis was run."
        ),
        "export-web-gallery" => format!(
            "Select the gallery photos with library_search. Requested preset: {preset}. \n\
             export_images and export_status are not registered in this headless server. \n\
             Do not claim an export was queued; a later phase will add safe background export jobs."
        ),
        "batch-retouch" => format!(
            "Apply the develop preset '{preset}' to these image IDs: {ids}. \n\
             First inspect the preset resource and current graphs, then call develop_apply_preset. \n\
             Review each per-image result and do not assume the batch is atomic."
        ),
        _ => return Err(invalid(format!("prompt not found: {name}"))),
    };
    Ok(text)
}

#[tool_handler]
impl ServerHandler for LumenarkMcp {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(
            ServerCapabilities::builder()
                .enable_tools()
                .enable_resources()
                .enable_prompts()
                .build(),
        )
        .with_server_info(Implementation::new(
            "lumenark-mcp",
            env!("CARGO_PKG_VERSION"),
        ))
        .with_instructions(
            "Lumenark catalog access over stdio. The user can have the catalog open in the application at the same time; if an edit fails because the photo was edited somewhere else, read its edit graph again before trying again. It includes library reads/writes with persisted camera/lens filters and bounded inline search thumbnails, develop edits, strict rendered previews, thumbnail resources, prompts, audit, and allowlisted headless settings. Legacy camera metadata stays unread until a photo is opened with a matching hash or explicitly replaced; search does not backfill it. import_folder imports in the background: ask import_status for its progress and for the IDs of the new photos. The ai_ tools use networks that are part of the application, except for ai_auto_tag, which asks the provider that the user chose. If a tool says that the user has to change a setting, tell them, because no tool can do it. No destructive file tools, exports, or HTTP are available.",
        )
    }

    async fn list_resources(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListResourcesResult, ErrorData> {
        Ok(ListResourcesResult::with_all_items(vec![
            Resource::new("lumenark://catalog/schema", "catalog-schema")
                .with_description("Actual migrated SQLite catalog schema")
                .with_mime_type("application/json"),
            Resource::new("lumenark://presets", "presets")
                .with_description("Develop and export presets")
                .with_mime_type("application/json"),
        ]))
    }

    async fn list_resource_templates(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListResourceTemplatesResult, ErrorData> {
        Ok(ListResourceTemplatesResult::with_all_items(vec![
            ResourceTemplate::new("lumenark://image/{id}/edit-graph", "image-edit-graph")
                .with_description("Current non-destructive edit graph for an image")
                .with_mime_type("application/json"),
            ResourceTemplate::new("lumenark://image/{id}/thumbnail", "image-thumbnail")
                .with_description(
                    "Strictly rendered JPEG thumbnail; no cache or export file is written",
                )
                .with_mime_type("image/jpeg"),
        ]))
    }

    async fn read_resource(
        &self,
        request: ReadResourceRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<ReadResourceResponse, ErrorData> {
        let uri = request.uri;
        if uri.is_empty() || uri.chars().count() > MAX_URI_CHARS {
            return Err(invalid_resource_uri());
        }
        match uri.as_str() {
            "lumenark://catalog/schema" => {
                let state = self.lock_state()?;
                Ok(json_resource(uri, schema_resource(&state)?))
            }
            "lumenark://presets" => {
                let state = self.lock_state()?;
                Ok(json_resource(uri, presets_resource(&state)?))
            }
            _ => {
                if let Some(id) = uri
                    .strip_prefix("lumenark://image/")
                    .and_then(|rest| rest.strip_suffix("/edit-graph"))
                {
                    let id = Self::parse_id(id)?;
                    let state = self.lock_state()?;
                    let (_, graph) = match state.catalog.get_image(id) {
                        Ok(image) => image,
                        Err(CatalogError::ImageNotFound(_)) => {
                            return Err(ErrorData::resource_not_found(
                                format!("image resource not found: {id}"),
                                None,
                            ));
                        }
                        Err(error) => return Err(catalog_error(error)),
                    };
                    let value = serde_json::to_value(&graph).map_err(|error| {
                        internal(format!("cannot serialize edit graph: {error}"))
                    })?;
                    return Ok(json_resource(uri, value));
                }
                if let Some(id) = uri
                    .strip_prefix("lumenark://image/")
                    .and_then(|rest| rest.strip_suffix("/thumbnail"))
                {
                    let id = id.to_string();
                    return self.thumbnail_resource(uri, &id).await;
                }
                Err(ErrorData::resource_not_found(
                    format!("resource not found: {uri}"),
                    None,
                ))
            }
        }
    }

    async fn list_prompts(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListPromptsResult, ErrorData> {
        Ok(ListPromptsResult::with_all_items(
            ["cull-shoot", "export-web-gallery", "batch-retouch"]
                .into_iter()
                .filter_map(prompt_definition)
                .collect(),
        ))
    }

    async fn get_prompt(
        &self,
        request: GetPromptRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<GetPromptResponse, ErrorData> {
        let name = request.name.as_str();
        let Some(description) = prompt_definition(name).and_then(|prompt| prompt.description)
        else {
            return Err(ErrorData::invalid_params(
                format!("prompt not found: {name}"),
                None,
            ));
        };
        let text = prompt_text(name, &request)?;
        Ok(
            GetPromptResult::new(vec![PromptMessage::new_text(Role::User, text)])
                .with_description(description)
                .into(),
        )
    }
}
