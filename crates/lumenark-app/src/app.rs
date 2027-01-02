//! Main application state and UI layout.
//!
//! This module only handles widgets, dialogs, and status messages. Workflows
//! live in `lumenark-services` so other frontends can share them.
//!
//! [`LumenarkApp`] and what the window shows around the modules is here. [`opening`] opens and closes
//! photos, [`keyboard`] handles shortcuts, and [`paths`] says where files are. The modules are in
//! [`crate::library::view`], [`crate::develop::editor`], and [`crate::export`].

use std::sync::Arc;

use eframe::{egui, egui_wgpu};
use lumenark_ai::{
    AiConfigError, AiError, AiKeychainError, AiOperationError, ProviderHealthDisplay,
};
use lumenark_catalog::{Catalog, CatalogError};
use lumenark_core::{ImageId, ImageRef};
use lumenark_services::{
    ImageSession, ProblemLog, Renderer, ServiceError, TemplateFileKind, Thumbnails, TrashProblem,
    read_edits, use_starting_detail, use_starting_lens,
};
use serde::{Deserialize, Serialize};
use tracing::{error, info, warn};

use crate::app::paths::{
    export_presets_path, import_presets_path, languages_path, lens_profiles_path, looks_path,
    plugins_path, presets_path, print_presets_path, settings_path, settings_profiles_path,
    themes_path, thumbnail_path,
};
use crate::assistants::{Assistants, is_edited_elsewhere};
use crate::backup_window::BackupWindow;
use crate::controls::{Segment, segments};
use crate::develop::adjustments_panel::AdjustmentTools;
use crate::develop::area_tools::SubjectTarget;
use crate::develop::camera_jpeg::CameraJpeg;
use crate::develop::canvas::ImageCanvas;
use crate::develop::color_chart::ChartTool;
use crate::develop::crop_tool::CropTool;
use crate::develop::denoise_tool::DenoiseTool;
use crate::develop::focus_mode::{FocusMode, show_panel};
use crate::develop::focus_points::FocusPoints;
use crate::develop::histogram::HistogramView;
use crate::develop::layer_templates::LayerTemplates;
use crate::develop::layers_panel::LayerSelection;
use crate::develop::lens_panel::LensPanel;
use crate::develop::look_panel::LookPanel;
use crate::develop::loupe::Loupe;
use crate::develop::mask_tools::{CanvasTool, MaskTools};
use crate::develop::people_tool::PeopleTool;
use crate::develop::preview::PreviewTexture;
use crate::develop::repair_search::RepairSharing;
use crate::develop::repair_tool::RepairTool;
use crate::export::publishing::Galleries;
use crate::import::Import;
use crate::import::file_drop::FileDrop;
use crate::import::watch::Watch;
use crate::library::description_editor::DescriptionReader;
use crate::library::face_views::FaceViews;
use crate::library::merge_window::PhotoMerge;
use crate::library::missing_files::MissingFiles;
use crate::library::sidecar_writer::SidecarWriter;
use crate::library::similar_photos::SimilarPhotos;
use crate::library::view::LibraryView;
use crate::localization::{
    Localizer, MessageArgs, MessageId, OwnedMessageArgs, StatusMessage, TECHNICAL_DETAILS,
    preferred_languages, shipped_folders, use_fonts,
};
use crate::pen::tablet_keys::TabletInput;
use crate::plugin_window::PluginWindow;
use crate::problem_reports::ProblemReports;
use crate::screens::colors::WindowScreen;
use crate::screens::hdr::WindowHdr;
use crate::screens::second_screen::SecondScreens;
use crate::screens::second_window::SecondWindow;
use crate::screens::start_size::StartSize;
use crate::settings::ai_settings::{AiCheck, KeyEntry};
use crate::settings::hub_settings::HubPage;
use crate::settings::profiles::SettingsProfiles;
use crate::settings::theme_settings::ThemeSettings;
use crate::settings::window::{SettingsPage, centered};
use crate::settings::{LanguagePreference, Settings, SettingsFile};
use crate::shortcuts::ShortcutAction;
use crate::tasks::{TaskError, TaskResult, Tasks};
use crate::tether::Tether;
use crate::theme;
use crate::thumbnail_textures::ThumbnailTextures;

mod keyboard;
mod opening;
pub(crate) mod paths;

pub(crate) use opening::OpenRequest;
pub(crate) use paths::{
    backup_files, default_catalog, export_queue_path, layer_templates_path, previous_catalog,
    shared_files_path,
};

/// Seconds until edits that could not be saved are saved again.
const SAVE_RETRY_SECONDS: f64 = 5.0;

/// A main view, chosen with the module switcher.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Module {
    Library,
    Develop,
    Export,
    Print,
}

impl Module {
    /// The registered label of this module. Widget identity and serialized
    /// values remain the stable enum, not this text.
    pub(crate) fn label(self, localization: &Localizer) -> String {
        let id = match self {
            Self::Library => MessageId::ModuleLibrary,
            Self::Develop => MessageId::ModuleDevelop,
            Self::Export => MessageId::ModuleExport,
            Self::Print => MessageId::ModulePrint,
        };
        localization.text(id)
    }
}

/// Local state loaded once before native window creation, shared with the app.
pub(crate) struct Startup {
    settings_file: SettingsFile,
    settings: Settings,
    settings_profiles: SettingsProfiles,
    pub(crate) localization: Arc<Localizer>,
    problem_reports: ProblemReports,
}

impl Startup {
    /// Load settings and apply a default profile once, then resolve the UI
    /// language from the preserved local preference.
    pub fn load(log: Option<Arc<ProblemLog>>) -> Self {
        let (settings_file, settings) = SettingsFile::load(settings_path());
        let settings_profiles = SettingsProfiles::load(settings_profiles_path());
        let settings = settings_profiles.at_start(settings);
        let localization = Arc::new(localizer_for(&settings.language));
        Self {
            settings_file,
            settings,
            settings_profiles,
            localization,
            problem_reports: ProblemReports::new(log),
        }
    }
}

/// Resolve a local preference. Only `System` reads the operating system.
fn localizer_for(language: &LanguagePreference) -> Localizer {
    let preferences = match language {
        LanguagePreference::System => preferred_languages(),
        LanguagePreference::Explicit(tag) => vec![tag.clone()],
    };
    // Files of the user have precedence over those that are shipped with the app.
    let mut folders = vec![languages_path()];
    folders.extend(shipped_folders());
    Localizer::with_preferences(&preferences, &folders)
}

/// What the user should know about how the photo is rendered.
fn render_notice_text(localization: &Localizer, notice: &lumenark_image::RenderNotice) -> String {
    use lumenark_image::RenderNotice;
    match notice {
        RenderNotice::UsesCpu(reason) => {
            let args = MessageArgs::new().with(TECHNICAL_DETAILS, reason.as_str());
            localization.format(MessageId::StatusUsesCpu, &args)
        }
        RenderNotice::WithoutEffect { name, message } => {
            let args = MessageArgs::new()
                .with("name", name.as_str())
                .with(TECHNICAL_DETAILS, message.as_str());
            localization.format(MessageId::StatusWithoutEffect, &args)
        }
    }
}

pub(crate) fn owned_text_argument(name: &str, value: &str) -> OwnedMessageArgs {
    MessageArgs::new().with(name, value).to_owned()
}

/// A presentation-neutral AI problem retained by settings and task caches.
/// The origin is recorded when the error crosses into the app; raw payloads
/// are never parsed as English to infer a failure kind.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum AiProblem {
    /// A structured error from the AI capability boundary.
    Ai(AiError),
    /// A sanitized keychain problem returned while saving a key.
    Keychain(AiKeychainError),
    /// A keychain diagnostic from removing a key, with the app-owned wrapper.
    KeychainRemoval(AiKeychainError),
    /// An unstructured task, provider, or operating-system diagnostic.
    Task(String),
    /// A task diagnostic from the key-removal operation.
    TaskKeychainRemoval(String),
}

impl AiProblem {
    pub(crate) fn from_task(error: &TaskError) -> Self {
        error.downcast_ref::<AiError>().map_or_else(
            || Self::Task(error.to_string()),
            |error| Self::Ai(error.clone()),
        )
    }
}

fn ai_config_error_message(error: &AiConfigError) -> (MessageId, OwnedMessageArgs) {
    match error {
        AiConfigError::EnterAddress => {
            (MessageId::AiConfigEnterAddress, OwnedMessageArgs::default())
        }
        AiConfigError::InvalidAddress => (
            MessageId::AiConfigInvalidAddress,
            OwnedMessageArgs::default(),
        ),
        AiConfigError::InvalidEndpoint(endpoint) => (
            MessageId::AiConfigInvalidEndpoint,
            owned_text_argument("endpoint", endpoint),
        ),
        AiConfigError::EnterModel => (MessageId::AiConfigEnterModel, OwnedMessageArgs::default()),
        AiConfigError::InvalidModel => {
            (MessageId::AiConfigInvalidModel, OwnedMessageArgs::default())
        }
        AiConfigError::EnterApiKey => (MessageId::AiConfigEnterApiKey, OwnedMessageArgs::default()),
        AiConfigError::InsecureApiKeyAddress => (
            MessageId::AiConfigInsecureApiKeyAddress,
            OwnedMessageArgs::default(),
        ),
        AiConfigError::InvalidApiKeyCharacters => (
            MessageId::AiConfigInvalidApiKeyCharacters,
            OwnedMessageArgs::default(),
        ),
        AiConfigError::ProviderNotSetUp(provider) => (
            MessageId::AiConfigProviderNotSetUp,
            owned_text_argument("provider", provider),
        ),
    }
}

fn ai_keychain_error_message(error: &AiKeychainError) -> (MessageId, OwnedMessageArgs) {
    match error {
        AiKeychainError::Missing => (MessageId::AiKeychainMissing, OwnedMessageArgs::default()),
        AiKeychainError::LockedOrUnavailable => {
            (MessageId::AiKeychainLocked, OwnedMessageArgs::default())
        }
        AiKeychainError::NotWorking => {
            (MessageId::AiKeychainNotWorking, OwnedMessageArgs::default())
        }
        AiKeychainError::Other(details) => (
            MessageId::AiKeychainRaw,
            owned_text_argument(TECHNICAL_DETAILS, details),
        ),
    }
}

fn ai_keychain_key(error: &AiKeychainError) -> &'static str {
    match error {
        AiKeychainError::Missing => "missing",
        AiKeychainError::LockedOrUnavailable => "locked",
        AiKeychainError::NotWorking => "not-working",
        AiKeychainError::Other(_) => "raw",
    }
}

fn ai_keychain_removal_message(kind: &str, details: &str) -> (MessageId, OwnedMessageArgs) {
    (
        MessageId::AiKeyRemoveFailed,
        MessageArgs::new()
            .with("kind", kind)
            .with(TECHNICAL_DETAILS, details)
            .to_owned(),
    )
}

fn ai_health_message(
    works: bool,
    display: &ProviderHealthDisplay,
) -> (MessageId, OwnedMessageArgs) {
    let (kind, provider, model, installed_kind, installed, status, details) = match display {
        ProviderHealthDisplay::Ready { model } => ("ready", "", model.as_str(), "none", "", "", ""),
        ProviderHealthDisplay::ReachableButModelUnknown { provider, model } => (
            "reachable-unknown",
            provider.as_str(),
            model.as_str(),
            "none",
            "",
            "",
            "",
        ),
        ProviderHealthDisplay::ModelMissing { provider, model } => (
            "model-missing",
            provider.as_str(),
            model.as_str(),
            "none",
            "",
            "",
            "",
        ),
        ProviderHealthDisplay::ModelCannotSeePhotos { model } => {
            ("model-cannot-see", "", model.as_str(), "none", "", "", "")
        }
        ProviderHealthDisplay::OllamaStatus { status } => {
            ("ollama-status", "", "", "none", "", status.as_str(), "")
        }
        ProviderHealthDisplay::OllamaModelMissing { model, installed } => {
            let installed_kind = if installed.is_some() {
                "present"
            } else {
                "none"
            };
            (
                "ollama-missing",
                "",
                model.as_str(),
                installed_kind,
                installed.as_deref().unwrap_or(""),
                "",
                "",
            )
        }
        ProviderHealthDisplay::Raw(details) => ("raw", "", "", "none", "", "", details.as_str()),
    };
    let args = MessageArgs::new()
        .with("works-kind", if works { "healthy" } else { "unavailable" })
        .with("health-kind", kind)
        .with("provider", provider)
        .with("model", model)
        .with("installed-kind", installed_kind)
        .with("installed", installed)
        .with("status", status)
        .with(TECHNICAL_DETAILS, details);
    (MessageId::AiCheckHealth, args.to_owned())
}

pub(crate) fn ai_health_text(
    localization: &Localizer,
    works: bool,
    display: &ProviderHealthDisplay,
) -> String {
    let (id, args) = ai_health_message(works, display);
    localization.format(id, &args.as_args())
}

fn ai_operation_detail(detail: &Option<String>) -> (&'static str, &str) {
    if let Some(details) = detail.as_deref().filter(|details| !details.is_empty()) {
        ("present", details)
    } else {
        ("none", "")
    }
}

#[derive(Default)]
struct AiOperationArgs<'a> {
    kind: &'static str,
    provider: &'a str,
    server: &'a str,
    endpoint: &'a str,
    model: &'a str,
    status: &'a str,
    detail_kind: &'static str,
    details: &'a str,
}

impl AiOperationArgs<'_> {
    fn into_owned(self) -> OwnedMessageArgs {
        MessageArgs::new()
            .with("kind", self.kind)
            .with("provider", self.provider)
            .with("server", self.server)
            .with("endpoint", self.endpoint)
            .with("model", self.model)
            .with("status", self.status)
            .with("detail-kind", self.detail_kind)
            .with(TECHNICAL_DETAILS, self.details)
            .to_owned()
    }
}

fn ai_operation_error_message(error: &AiOperationError) -> (MessageId, OwnedMessageArgs) {
    let base = |kind| AiOperationArgs {
        kind,
        detail_kind: "none",
        ..AiOperationArgs::default()
    };
    let args = match error {
        AiOperationError::Timeout { server } => AiOperationArgs {
            server: server.as_str(),
            ..base("timeout")
        },
        AiOperationError::Unreachable { server } => AiOperationArgs {
            server: server.as_str(),
            ..base("unreachable")
        },
        AiOperationError::TooMuchData { server } => AiOperationArgs {
            server: server.as_str(),
            ..base("too-much-data")
        },
        AiOperationError::NoUsableAnswer { provider } => AiOperationArgs {
            provider: provider.as_str(),
            ..base("no-usable-answer")
        },
        AiOperationError::Declined { provider } => AiOperationArgs {
            provider: provider.as_str(),
            ..base("declined")
        },
        AiOperationError::KeyRequired { provider } => AiOperationArgs {
            provider: provider.as_str(),
            ..base("key-required")
        },
        AiOperationError::KeyRejected { provider } => AiOperationArgs {
            provider: provider.as_str(),
            ..base("key-rejected")
        },
        AiOperationError::NoCredit { provider, detail } => {
            let (detail_kind, details) = ai_operation_detail(detail);
            AiOperationArgs {
                provider: provider.as_str(),
                detail_kind,
                details,
                ..base("no-credit")
            }
        }
        AiOperationError::NotAllowed { provider, detail } => {
            let (detail_kind, details) = ai_operation_detail(detail);
            AiOperationArgs {
                provider: provider.as_str(),
                detail_kind,
                details,
                ..base("not-allowed")
            }
        }
        AiOperationError::ModelOrAddressWrong {
            provider,
            model,
            detail,
        } => {
            let (detail_kind, details) = ai_operation_detail(detail);
            AiOperationArgs {
                provider: provider.as_str(),
                model: model.as_str(),
                detail_kind,
                details,
                ..base("model-or-address-wrong")
            }
        }
        AiOperationError::TooManyRequests { provider, detail } => {
            let (detail_kind, details) = ai_operation_detail(detail);
            AiOperationArgs {
                provider: provider.as_str(),
                detail_kind,
                details,
                ..base("too-many-requests")
            }
        }
        AiOperationError::Moved { provider } => AiOperationArgs {
            provider: provider.as_str(),
            ..base("moved")
        },
        AiOperationError::ServerProblem {
            provider,
            status,
            detail,
        } => {
            let (detail_kind, details) = ai_operation_detail(detail);
            AiOperationArgs {
                provider: provider.as_str(),
                status: status.as_str(),
                detail_kind,
                details,
                ..base("server-problem")
            }
        }
        AiOperationError::RejectedPhoto {
            provider,
            status,
            detail,
        } => {
            let (detail_kind, details) = ai_operation_detail(detail);
            AiOperationArgs {
                provider: provider.as_str(),
                status: status.as_str(),
                detail_kind,
                details,
                ..base("rejected-photo")
            }
        }
        AiOperationError::OllamaHealthUnreachable { endpoint } => AiOperationArgs {
            endpoint: endpoint.as_str(),
            ..base("ollama-health-unreachable")
        },
        AiOperationError::OllamaHealthInvalidResponse { details } => AiOperationArgs {
            detail_kind: "present",
            details: details.as_str(),
            ..base("ollama-health-invalid-response")
        },
        AiOperationError::OllamaGenerateUnreachable { endpoint, details } => AiOperationArgs {
            endpoint: endpoint.as_str(),
            detail_kind: "present",
            details: details.as_str(),
            ..base("ollama-generate-unreachable")
        },
        AiOperationError::OllamaModelMissing { status, details } => AiOperationArgs {
            status: status.as_str(),
            detail_kind: "present",
            details: details.as_str(),
            ..base("ollama-model-missing")
        },
        AiOperationError::OllamaProviderStatus { status, details } => AiOperationArgs {
            status: status.as_str(),
            detail_kind: "present",
            details: details.as_str(),
            ..base("ollama-provider-status")
        },
        AiOperationError::OllamaInvalidJson { details } => AiOperationArgs {
            detail_kind: "present",
            details: details.as_str(),
            ..base("ollama-invalid-json")
        },
    };
    (MessageId::AiOperationError, args.into_owned())
}

/// Map an AI domain error without matching its display text. String payloads
/// remain raw technical details; structured variants and capability keys are
/// mapped to complete app messages.
pub(crate) fn ai_error_message(error: &AiError) -> (MessageId, OwnedMessageArgs) {
    match error {
        AiError::NotConfigured(details) => (
            MessageId::AiErrorNotConfigured,
            owned_text_argument(TECHNICAL_DETAILS, details),
        ),
        AiError::Configuration(error) => ai_config_error_message(error),
        AiError::Keychain(error) => ai_keychain_error_message(error),
        AiError::Operation(error) => ai_operation_error_message(error),
        AiError::UnsupportedCapability(provider, capability) => (
            MessageId::AiErrorUnsupportedCapability,
            MessageArgs::new()
                .with("provider", provider.as_str())
                .with("capability", (*capability).display_key())
                .to_owned(),
        ),
        AiError::Provider(details) => (
            MessageId::AiErrorProvider,
            owned_text_argument(TECHNICAL_DETAILS, details),
        ),
        AiError::NoKeywords => (MessageId::AiErrorNoKeywords, OwnedMessageArgs::default()),
        AiError::NoPhoto => (MessageId::AiErrorNoPhoto, OwnedMessageArgs::default()),
        AiError::Unusable(details) => (
            MessageId::AiErrorUnusable,
            owned_text_argument(TECHNICAL_DETAILS, details),
        ),
        AiError::Cancelled => (MessageId::AiErrorCancelled, OwnedMessageArgs::default()),
        AiError::HealthCheck(details) => (
            MessageId::AiErrorHealthCheck,
            owned_text_argument(TECHNICAL_DETAILS, details),
        ),
        AiError::NoProvider(capability) => (
            MessageId::AiErrorNoProvider,
            MessageArgs::new()
                .with("capability", (*capability).display_key())
                .to_owned(),
        ),
    }
}

/// Map a retained AI problem, preserving the origin of raw diagnostics.
pub(crate) fn ai_problem_message(problem: &AiProblem) -> (MessageId, OwnedMessageArgs) {
    match problem {
        AiProblem::Ai(error) => ai_error_message(error),
        AiProblem::Keychain(error) => ai_keychain_error_message(error),
        AiProblem::KeychainRemoval(error) => {
            let details = error.to_string();
            ai_keychain_removal_message(ai_keychain_key(error), &details)
        }
        AiProblem::TaskKeychainRemoval(details) => ai_keychain_removal_message("raw", details),
        AiProblem::Task(details) => (
            MessageId::AiProblemRaw,
            owned_text_argument(TECHNICAL_DETAILS, details),
        ),
    }
}

pub(crate) fn ai_error_text(localization: &Localizer, error: &AiError) -> String {
    let (id, args) = ai_error_message(error);
    localization.format(id, &args.as_args())
}

pub(crate) fn ai_problem_text(localization: &Localizer, problem: &AiProblem) -> String {
    let (id, args) = ai_problem_message(problem);
    localization.format(id, &args.as_args())
}

pub(crate) fn ai_problem_status(localization: &Localizer, problem: &AiProblem) -> StatusMessage {
    let (id, args) = ai_problem_message(problem);
    StatusMessage::localized(localization, id, &args.as_args(), true)
}

/// The registered message and owned arguments for a service error. Structured
/// variants are mapped here; other errors retain raw technical details.
pub(crate) fn service_error_message(
    fallback: MessageId,
    error: &ServiceError,
) -> (MessageId, OwnedMessageArgs) {
    match error {
        ServiceError::Catalog(CatalogError::EditedElsewhere) => {
            (MessageId::ErrorEditedElsewhere, OwnedMessageArgs::default())
        }
        ServiceError::Catalog(CatalogError::NoOriginal) => {
            (MessageId::StatusNeedsOriginal, OwnedMessageArgs::default())
        }
        ServiceError::Catalog(CatalogError::NotAllowed) => (
            MessageId::StatusSharedPhotoReadOnly,
            OwnedMessageArgs::default(),
        ),
        ServiceError::Catalog(CatalogError::ImageNotFound(image)) => (
            MessageId::ErrorImageNotInCatalog,
            owned_text_argument("image", image),
        ),
        ServiceError::FileMissing(path) => {
            let path = path.display().to_string();
            (
                MessageId::ErrorFileMissing,
                owned_text_argument("path", &path),
            )
        }
        ServiceError::ProjectFolderNotFound { project, path } => {
            let path = path.display().to_string();
            let args = MessageArgs::new()
                .with("project", project.as_str())
                .with("path", path.as_str());
            (MessageId::ErrorProjectFolderNotFound, args.to_owned())
        }
        ServiceError::PhotoMissing => (MessageId::ErrorPhotoMissing, OwnedMessageArgs::default()),
        ServiceError::FileChanged(path) => {
            let path = path.display().to_string();
            (
                MessageId::ErrorFileChanged,
                owned_text_argument("path", &path),
            )
        }
        // File operations, backup, and destination variants.
        ServiceError::BackupMissing(path) => {
            let path = path.display().to_string();
            (
                MessageId::ErrorBackupMissing,
                owned_text_argument("path", &path),
            )
        }
        ServiceError::RestoreFromItself => (
            MessageId::ErrorRestoreFromItself,
            OwnedMessageArgs::default(),
        ),
        ServiceError::DamagedCopy => (MessageId::ErrorDamagedCopy, OwnedMessageArgs::default()),
        ServiceError::WouldOverwriteOriginal(path) => {
            let path = path.display().to_string();
            (
                MessageId::ErrorWouldOverwriteOriginal,
                owned_text_argument("path", &path),
            )
        }
        ServiceError::DestinationExists(path) => {
            let path = path.display().to_string();
            (
                MessageId::ErrorDestinationExists,
                owned_text_argument("path", &path),
            )
        }
        ServiceError::DestinationRequired => (
            MessageId::ErrorDestinationRequired,
            OwnedMessageArgs::default(),
        ),
        ServiceError::FolderMissing(path) => {
            let path = path.display().to_string();
            (
                MessageId::ErrorFolderMissing,
                owned_text_argument("path", &path),
            )
        }
        ServiceError::SourceMissing(path) => {
            let path = path.display().to_string();
            (
                MessageId::ErrorSourceMissing,
                owned_text_argument("path", &path),
            )
        }
        ServiceError::DestinationMissing(path) => {
            let path = path.display().to_string();
            (
                MessageId::ErrorDestinationMissing,
                owned_text_argument("path", &path),
            )
        }
        ServiceError::CopyChanged(path) => {
            let path = path.display().to_string();
            (
                MessageId::ErrorCopyChanged,
                owned_text_argument("path", &path),
            )
        }
        // Camera connection and usage variants.
        ServiceError::CameraLocked => (MessageId::ErrorCameraLocked, OwnedMessageArgs::default()),
        ServiceError::CameraInUse => (MessageId::ErrorCameraInUse, OwnedMessageArgs::default()),
        ServiceError::CameraNotAllowed => (
            MessageId::ErrorCameraNotAllowed,
            OwnedMessageArgs::default(),
        ),
        ServiceError::CameraDisconnected => (
            MessageId::ErrorCameraDisconnected,
            OwnedMessageArgs::default(),
        ),
        ServiceError::CameraMissing(camera) => (
            MessageId::ErrorCameraMissing,
            owned_text_argument("camera", camera),
        ),
        ServiceError::PhotoNotOnCamera => (
            MessageId::ErrorPhotoNotOnCamera,
            OwnedMessageArgs::default(),
        ),
        // Import job state and version variants.
        ServiceError::JobMissing => (MessageId::ErrorJobMissing, OwnedMessageArgs::default()),
        ServiceError::JobRunning => (MessageId::ErrorJobRunning, OwnedMessageArgs::default()),
        ServiceError::JobNotStartable => {
            (MessageId::ErrorJobNotStartable, OwnedMessageArgs::default())
        }
        ServiceError::JobVersion(version) => {
            let version = version.to_string();
            (
                MessageId::ErrorJobVersion,
                owned_text_argument("version", &version),
            )
        }
        _ => remaining_service_error_message(fallback, error),
    }
}

/// The remaining structured unit, path, and named-value service error
/// variants. The dispatch contract is the same as
/// [`service_error_message`]: a mapped variant returns its stable message ID
/// and owned arguments, and the message ID is the stable log identity. Split
/// from the main mapper only to stay within the workspace function-line lint;
/// unmatched errors delegate onward and finally keep the operation wrapper
/// with raw technical details.
fn remaining_service_error_message(
    fallback: MessageId,
    error: &ServiceError,
) -> (MessageId, OwnedMessageArgs) {
    match error {
        // Sharing, camera rules, and remaining destination variants.
        ServiceError::StillShared => (MessageId::ErrorStillShared, OwnedMessageArgs::default()),
        ServiceError::NoCameraJpeg => (MessageId::ErrorNoCameraJpeg, OwnedMessageArgs::default()),
        ServiceError::DestinationOnCamera => (
            MessageId::ErrorDestinationOnCamera,
            OwnedMessageArgs::default(),
        ),
        ServiceError::CameraNotWatchable => (
            MessageId::ErrorCameraNotWatchable,
            OwnedMessageArgs::default(),
        ),
        ServiceError::RelativeDestination => (
            MessageId::ErrorRelativeDestination,
            OwnedMessageArgs::default(),
        ),
        ServiceError::NestedRule => (MessageId::ErrorNestedRule, OwnedMessageArgs::default()),
        // Remaining typed path variants.
        ServiceError::ReimportChanged(path) => {
            let path = path.display().to_string();
            (
                MessageId::ErrorReimportChanged,
                owned_text_argument("path", &path),
            )
        }
        ServiceError::FileOfOtherPhoto(path) => {
            let path = path.display().to_string();
            (
                MessageId::ErrorFileOfOtherPhoto,
                owned_text_argument("path", &path),
            )
        }
        ServiceError::DifferentFile(path) => {
            let path = path.display().to_string();
            (
                MessageId::ErrorDifferentFile,
                owned_text_argument("path", &path),
            )
        }
        ServiceError::DifferentKind(path) => {
            let path = path.display().to_string();
            (
                MessageId::ErrorDifferentKind,
                owned_text_argument("path", &path),
            )
        }
        // Named value payloads: preset and camera names.
        ServiceError::PresetMissing(preset) => (
            MessageId::ErrorPresetMissing,
            owned_text_argument("preset", preset),
        ),
        ServiceError::CameraAmbiguous(camera) => (
            MessageId::ErrorCameraAmbiguous,
            owned_text_argument("camera", camera),
        ),
        // Repair, detection, layer/mask, and denoise variants.
        ServiceError::NoRepairSource => {
            (MessageId::ErrorNoRepairSource, OwnedMessageArgs::default())
        }
        ServiceError::RepairNotFound => {
            (MessageId::ErrorRepairNotFound, OwnedMessageArgs::default())
        }
        ServiceError::NoSubject => (MessageId::ErrorNoSubject, OwnedMessageArgs::default()),
        ServiceError::NoPeople => (MessageId::ErrorNoPeople, OwnedMessageArgs::default()),
        ServiceError::NoFaces => (MessageId::ErrorNoFaces, OwnedMessageArgs::default()),
        ServiceError::NoSky => (MessageId::ErrorNoSky, OwnedMessageArgs::default()),
        ServiceError::NoLines => (MessageId::ErrorNoLines, OwnedMessageArgs::default()),
        ServiceError::NothingToGroup => {
            (MessageId::ErrorNothingToGroup, OwnedMessageArgs::default())
        }
        ServiceError::LensProfileLibraryFull => (
            MessageId::ErrorLensProfileLibraryFull,
            OwnedMessageArgs::default(),
        ),
        ServiceError::UnknownDenoiseNetwork => (
            MessageId::ErrorUnknownDenoiseNetwork,
            OwnedMessageArgs::default(),
        ),
        ServiceError::Cancelled => (MessageId::ErrorCancelled, OwnedMessageArgs::default()),
        _ => mixed_service_error_message(fallback, error),
    }
}

/// The remaining typed numeric, layer-ID, and mixed raw-payload service error
/// variants. Raw diagnostic payloads stay identified technical details,
/// byte-identical to the previous Display output. Unmatched errors keep the
/// operation wrapper with the raw Display as technical details; the deferred
/// transparent wrappers, Template(CoreError), and the variants excluded by the
/// UI-only filter (no mapper-routed UI display path) land here.
fn mixed_service_error_message(
    fallback: MessageId,
    error: &ServiceError,
) -> (MessageId, OwnedMessageArgs) {
    match error {
        // Typed numeric and layer-ID payloads, pre-formatted in Rust so the
        // English output keeps its exact previous form without locale grouping.
        ServiceError::NotABrush(index) => {
            let index = index.to_string();
            (
                MessageId::ErrorNotABrush,
                owned_text_argument("index", &index),
            )
        }
        ServiceError::MaskIndexOutOfBounds(index) => {
            let index = index.to_string();
            (
                MessageId::ErrorMaskIndexOutOfBounds,
                owned_text_argument("index", &index),
            )
        }
        ServiceError::LayerNotFound(layer) => {
            let layer = format!("{layer:?}");
            (
                MessageId::ErrorLayerNotFound,
                owned_text_argument("layer", &layer),
            )
        }
        ServiceError::NotAGroup(layer) => {
            let layer = format!("{layer:?}");
            (
                MessageId::ErrorNotAGroup,
                owned_text_argument("layer", &layer),
            )
        }
        // Mixed variants: the app-owned outer structure maps here; raw
        // diagnostic payloads stay identified technical details, byte-identical
        // to the previous Display output.
        ServiceError::MergedNotAdded { path, reason } => {
            let path = path.display().to_string();
            (
                MessageId::ErrorMergedNotAdded,
                MessageArgs::new()
                    .with(TECHNICAL_DETAILS, reason.as_str())
                    .with("path", path.as_str())
                    .to_owned(),
            )
        }
        ServiceError::Camera(error) => (
            MessageId::ErrorCameraReported,
            owned_text_argument(TECHNICAL_DETAILS, &error.to_string()),
        ),
        ServiceError::JobStore(error) => (
            MessageId::ErrorJobStore,
            owned_text_argument(TECHNICAL_DETAILS, &error.to_string()),
        ),
        ServiceError::JobDamaged(problem) => (
            MessageId::ErrorJobDamaged,
            owned_text_argument(TECHNICAL_DETAILS, problem),
        ),
        ServiceError::Network(problem) => (
            MessageId::ErrorNetwork,
            owned_text_argument(TECHNICAL_DETAILS, problem),
        ),
        ServiceError::TemplateFile(problem) => {
            let kind_args = template_file_kind_args(problem);
            let args = MessageArgs::new()
                .with("problem-kind", kind_args.key)
                .with("problem-index", kind_args.index.as_str())
                .with("problem-name-debug", kind_args.name_debug.as_str())
                .with("problem-version", kind_args.version.as_str())
                .with("problem-expected", kind_args.expected.as_str())
                .with("mask-kind", kind_args.mask_key)
                .with("mask-width", kind_args.mask_width.as_str())
                .with("mask-height", kind_args.mask_height.as_str())
                .with(TECHNICAL_DETAILS, kind_args.details.as_str());
            (MessageId::ErrorTemplateFile, args.to_owned())
        }
        ServiceError::LookFile { name, problem } => (
            MessageId::ErrorLookFile,
            MessageArgs::new()
                .with("name", name.as_str())
                .with(TECHNICAL_DETAILS, problem.as_str())
                .to_owned(),
        ),
        ServiceError::LensProfileFile { name, problem } => (
            MessageId::ErrorLensProfileFile,
            MessageArgs::new()
                .with("name", name.as_str())
                .with(TECHNICAL_DETAILS, problem.as_str())
                .to_owned(),
        ),
        ServiceError::InvalidParameter(problem) => (
            MessageId::ErrorInvalidParameter,
            owned_text_argument(TECHNICAL_DETAILS, problem),
        ),
        // UI-displayed ImageError variants delegate to the focused image mapper.
        // Raw is only displayed through MergeError::Image (merge_window.rs:213),
        // not through ServiceError::Image directly today, so ServiceError::Image
        // keeps the raw fallback for Raw; the ServiceError::Merge delegation
        // below renders it localized through the verified Merge first-phase
        // path. Excluded variants (MissingCodec, Encode, EncodeMemory, Video,
        // CmykFormat, HdrFormat, UnsupportedEdit, Profile, LensDatabase,
        // Watermark, Effect, LookFile, UnrenderableRepair, Gpu) have no
        // mapper-routed UI display path and keep the raw fallback.
        ServiceError::Image(image_error) => {
            if matches!(image_error, lumenark_image::ImageError::Raw { .. }) {
                let details = error.to_string();
                (fallback, owned_text_argument(TECHNICAL_DETAILS, &details))
            } else if let Some(mapped) = image_error_message(image_error) {
                mapped
            } else {
                let details = error.to_string();
                (fallback, owned_text_argument(TECHNICAL_DETAILS, &details))
            }
        }
        // UI-displayed MergeError variants delegate to the focused merge mapper
        // (all MergeError variants are mapper-routed at merge_window.rs:213
        // through show_task_error, except Cancelled). Cancelled keeps the raw
        // fallback: the app guard at merge_window.rs:210-212 discards the error
        // when the same progress object is cancelled and shows
        // StatusMergingStopped instead. MergeError::Image delegates to
        // image_error_message, so Raw and Io render localized through the
        // verified Merge first-phase path with byte-identical Display.
        ServiceError::Merge(merge_error) => {
            if let Some(mapped) = merge_error_message(merge_error) {
                mapped
            } else {
                let details = error.to_string();
                (fallback, owned_text_argument(TECHNICAL_DETAILS, &details))
            }
        }
        // UI-displayed CatalogError variants delegate to the focused catalog
        // mapper. The four existing arms (EditedElsewhere, NoOriginal,
        // NotAllowed, ImageNotFound) stay untouched before this delegation arm
        // in service_error_message. Excluded variants (AlreadyExists, InUse,
        // Io, Audit) have no mapper-routed UI display path and keep the raw
        // fallback. The five custom-metadata variants stay owned by
        // custom_metadata_error_message and are not rewired here.
        ServiceError::Catalog(catalog_error) => {
            if let Some(mapped) = catalog_error_message(catalog_error) {
                mapped
            } else {
                let details = error.to_string();
                (fallback, owned_text_argument(TECHNICAL_DETAILS, &details))
            }
        }
        // UI-displayed Template(CoreError) variants delegate to the focused
        // template mapper. Only Serialization and UnsupportedEditVersion
        // arrive through the verified UI paths at layer_templates.rs:339,
        // :429, :492. Other inner variants (InvalidCustomMetadata,
        // InvalidComment, UnsupportedCaptureTimeVersion,
        // InvalidCaptureTimeDetails) are flattened into other error strings
        // before display or have no mapper-routed UI path through Template,
        // so they keep the raw fallback.
        ServiceError::Template(core_error) => {
            if let Some(mapped) = core_error_template_message(core_error) {
                mapped
            } else {
                let details = error.to_string();
                (fallback, owned_text_argument(TECHNICAL_DETAILS, &details))
            }
        }
        // UI-displayed PeopleError variants delegate to the focused people
        // mapper. PeopleError has a single variant, Model(String), which is
        // mapper-routed at develop/people_tool.rs:261,
        // develop/repair_search.rs:332, develop/area_tools.rs:428, and
        // develop/layer_templates.rs:460 via show_task_error. The
        // services-side batch template path (develop/layer_template.rs:832-834)
        // catches the error into a warn! log and a failed count, so it never
        // reaches display and stays raw.
        ServiceError::People(people_error) => {
            if let Some(mapped) = people_error_message(people_error) {
                mapped
            } else {
                let details = error.to_string();
                (fallback, owned_text_argument(TECHNICAL_DETAILS, &details))
            }
        }
        _ => {
            let details = error.to_string();
            (fallback, owned_text_argument(TECHNICAL_DETAILS, &details))
        }
    }
}

/// Map the UI-displayed ImageError variants at the app boundary. Only variants
/// with a verified mapper-routed UI display path are mapped (recorded with
/// exact app file:line evidence in error-inventory.md); internal, log-only,
/// and MCP-only diagnostics return `None` and keep the raw fallback with
/// byte-identical Display/log behavior. Mixed variants keep raw payloads as
/// identified technical details. Stable Rust variant identity is used; English
/// strings are never matched.
///
/// The `Raw` arm is displayed through the ServiceError::Merge delegation
/// (MergeError::Image first-phase at merge_window.rs:213); ServiceError::Image
/// does not display Raw directly today, so the ServiceError::Image delegation
/// guards it to the raw fallback.
fn image_error_message(
    error: &lumenark_image::ImageError,
) -> Option<(MessageId, OwnedMessageArgs)> {
    use lumenark_image::ImageError;
    match error {
        // Mixed: structured path + raw wrapped source. Verified UI path:
        // develop/camera_jpeg.rs:142-147 via task_error_message.
        ImageError::Decode { path, source } => {
            let path = path.display().to_string();
            let source = source.to_string();
            Some((
                MessageId::ErrorImageDecode,
                MessageArgs::new()
                    .with("path", path.as_str())
                    .with(TECHNICAL_DETAILS, source.as_str())
                    .to_owned(),
            ))
        }
        // Mixed: structured path + raw wrapped source. Verified UI path:
        // develop/camera_jpeg.rs:142-147 via task_error_message.
        ImageError::Heif { path, source } => {
            let path = path.display().to_string();
            let source = source.to_string();
            Some((
                MessageId::ErrorImageHeif,
                MessageArgs::new()
                    .with("path", path.as_str())
                    .with(TECHNICAL_DETAILS, source.as_str())
                    .to_owned(),
            ))
        }
        // Mixed: structured path/format/operation + raw message. Verified UI
        // path: develop/camera_jpeg.rs:142-147 via task_error_message.
        ImageError::Codec {
            path,
            format,
            operation,
            message,
        } => {
            let path = path.display().to_string();
            let format = format.to_string();
            let operation = operation.to_string();
            Some((
                MessageId::ErrorImageCodec,
                MessageArgs::new()
                    .with("operation", operation.as_str())
                    .with("format", format.as_str())
                    .with("path", path.as_str())
                    .with(TECHNICAL_DETAILS, message.as_str())
                    .to_owned(),
            ))
        }
        // Mixed: raw extension value. Verified UI paths: develop/camera_jpeg.rs:142-147
        // via task_error_message and library/pairs.rs:154 via show_service_error.
        ImageError::UnsupportedFormat(format) => Some((
            MessageId::ErrorImageUnsupportedFormat,
            owned_text_argument("format", format),
        )),
        // Structured unit variant. Verified UI paths: app/opening.rs:239,297
        // and multiple Develop mapper-routed sites. The special fixed-ID
        // thumbnail_textures.rs path is untouched.
        ImageError::LensCorrection => Some((
            MessageId::ErrorImageLensCorrection,
            OwnedMessageArgs::default(),
        )),
        // Mixed: raw OS diagnostic. Verified UI paths: develop/camera_jpeg.rs:142-147
        // via task_error_message and the verified Merge first-phase path.
        ImageError::Io(source) => {
            let source = source.to_string();
            Some((
                MessageId::ErrorImageIo,
                owned_text_argument(TECHNICAL_DETAILS, &source),
            ))
        }
        // Structured numeric fields. Verified UI paths: develop/editor.rs:195,365,368,
        // develop/loupe.rs:113, develop/camera_jpeg.rs:174.
        ImageError::InvalidDimensions { width, height } => {
            let width = width.to_string();
            let height = height.to_string();
            Some((
                MessageId::ErrorImageInvalidDimensions,
                MessageArgs::new()
                    .with("width", width.as_str())
                    .with("height", height.as_str())
                    .to_owned(),
            ))
        }
        // Mixed: structured path + raw message. Verified only through
        // MergeError::Image first-phase at library/merge_window.rs:213
        // (services/develop/photo_merge.rs first phase; image/raw.rs:412-416),
        // rendered localized through the ServiceError::Merge delegation.
        // ServiceError::Image does not display Raw directly today.
        ImageError::Raw { path, message } => {
            let path = path.display().to_string();
            Some((
                MessageId::ErrorImageRaw,
                MessageArgs::new()
                    .with("path", path.as_str())
                    .with(TECHNICAL_DETAILS, message.as_str())
                    .to_owned(),
            ))
        }
        // Excluded variants keep the raw fallback (return None):
        // MissingCodec (dedicated codec guidance already exists in
        // localization/codec.rs; do not duplicate), Encode, EncodeMemory,
        // Video, CmykFormat, HdrFormat, UnsupportedEdit, Profile, LensDatabase,
        // Watermark, Effect, LookFile (ImageError version), UnrenderableRepair,
        // Gpu. These are fixed-ID/legacy/raw, flattened, log-only, MCP-only,
        // unreachable, or have no producer; see error-inventory.md.
        _ => None,
    }
}

/// The file name of a merge error path, with the same fallback as the previous
/// Display output (lumenark-image merge.rs `name`, lines 101-103): the file
/// name, or the whole path when it has none. Passing this instead of the full
/// path keeps the mapped English byte-identical to the previous Display.
fn merge_file_name(path: &std::path::Path) -> String {
    let name = path.file_name().unwrap_or(path.as_os_str());
    name.to_string_lossy().into_owned()
}

/// Map the UI-displayed MergeError variants at the app boundary. All MergeError
/// variants are mapper-routed at library/merge_window.rs:213 through
/// show_task_error except Cancelled, which the app guard at
/// merge_window.rs:210-212 discards when the same progress object is cancelled
/// (StatusMergingStopped is shown instead); Cancelled returns `None` and keeps
/// the raw fallback with byte-identical Display/log behavior. File-name
/// payloads use [`merge_file_name`] so the output stays byte-identical to the
/// previous Display. Mixed variants keep raw payloads as identified technical
/// details. `Image` delegates to [`image_error_message`], so Raw and Io render
/// localized through the verified Merge first-phase path. Stable Rust variant
/// identity is used; English strings are never matched.
fn merge_error_message(
    error: &lumenark_image::MergeError,
) -> Option<(MessageId, OwnedMessageArgs)> {
    use lumenark_image::MergeError;
    match error {
        // Structured numeric payload, pre-formatted in Rust so the English
        // output keeps its exact previous form without locale grouping.
        // Verified UI path: library/merge_window.rs:213 via show_task_error.
        MergeError::Count(max) => {
            let max = max.to_string();
            Some((
                MessageId::ErrorMergeCount,
                owned_text_argument("count", &max),
            ))
        }
        // File-name payloads (file name only, merge.rs:101-103). Verified UI
        // path: library/merge_window.rs:213 via show_task_error.
        MergeError::NotRaw(path) => Some((
            MessageId::ErrorMergeNotRaw,
            owned_text_argument("name", &merge_file_name(path)),
        )),
        MergeError::OtherCamera(path) => Some((
            MessageId::ErrorMergeOtherCamera,
            owned_text_argument("name", &merge_file_name(path)),
        )),
        MergeError::OtherSize(path) => Some((
            MessageId::ErrorMergeOtherSize,
            owned_text_argument("name", &merge_file_name(path)),
        )),
        MergeError::UnknownExposure(path) => Some((
            MessageId::ErrorMergeUnknownExposure,
            owned_text_argument("name", &merge_file_name(path)),
        )),
        MergeError::OtherScene(path) => Some((
            MessageId::ErrorMergeOtherScene,
            owned_text_argument("name", &merge_file_name(path)),
        )),
        MergeError::OtherFocalLength(path) => Some((
            MessageId::ErrorMergeOtherFocalLength,
            owned_text_argument("name", &merge_file_name(path)),
        )),
        MergeError::NoOverlap(path) => Some((
            MessageId::ErrorMergeNoOverlap,
            owned_text_argument("name", &merge_file_name(path)),
        )),
        // Structured unit variants. Verified UI path:
        // library/merge_window.rs:213 via show_task_error.
        MergeError::SameExposure => Some((
            MessageId::ErrorMergeSameExposure,
            OwnedMessageArgs::default(),
        )),
        MergeError::Moved => Some((MessageId::ErrorMergeMoved, OwnedMessageArgs::default())),
        // Mixed: raw wrapped TiffError diagnostic. Verified UI path:
        // library/merge_window.rs:213 via show_task_error.
        MergeError::Write(source) => {
            let source = source.to_string();
            Some((
                MessageId::ErrorMergeWrite,
                owned_text_argument(TECHNICAL_DETAILS, &source),
            ))
        }
        // Transparent wrapper: delegate to the image mapper. Raw and Io arrive
        // unflattened in the first merge phase (services/develop/photo_merge.rs;
        // image/raw.rs:412-416) and render localized through this verified UI
        // path with byte-identical Display.
        MergeError::Image(image_error) => image_error_message(image_error),
        // Excluded: Cancelled keeps the raw fallback (return None). The app
        // guard at library/merge_window.rs:210-212 discards the error when the
        // same progress object is cancelled and shows StatusMergingStopped
        // instead, so the mapper-routed display at :213 never receives it.
        MergeError::Cancelled => None,
    }
}

/// Map the UI-displayed CatalogError variants at the app boundary. Only
/// variants with a verified mapper-routed UI display path are mapped (recorded
/// with exact app file:line evidence in error-inventory.md); internal,
/// log-only, and MCP-only diagnostics return `None` and keep the raw fallback
/// with byte-identical Display/log behavior. Mixed variants keep raw payloads
/// as identified technical details. Stable Rust variant identity is used;
/// English strings are never matched.
///
/// The four already-mapped arms (EditedElsewhere, NoOriginal, NotAllowed,
/// ImageNotFound) are handled before the ServiceError::Catalog delegation arm
/// in service_error_message and are not repeated here. The five
/// custom-metadata variants stay owned by custom_metadata_error_message.
/// CatalogError::Edits(CoreError) delegates to core_error_edits_message, whose
/// per-variant messages bake in the "Cannot read or write edits: " wrapper
/// prefix (mirroring the PR #305 plugin pattern), so the output stays
/// byte-identical to the previous Display.
fn catalog_error_message(error: &CatalogError) -> Option<(MessageId, OwnedMessageArgs)> {
    match error {
        // Mixed: raw wrapped rusqlite diagnostic. Verified UI paths: M1-M16
        // (library/view.rs:446,547; app/opening.rs:239,297; and others — see
        // error-inventory.md section 1.6.1).
        CatalogError::Database(source) => {
            let source = source.to_string();
            Some((
                MessageId::ErrorCatalogDatabase,
                owned_text_argument(TECHNICAL_DETAILS, &source),
            ))
        }
        // Mixed wrapper: delegates to the CoreError mapper with the
        // "Cannot read or write edits: " prefix baked into each message.
        CatalogError::Edits(core_error) => core_error_edits_message(core_error),
        // Mixed: raw path value. Verified UI paths: import.rs:225-227,
        // import/history.rs:317-323, and others (error-inventory.md 1.6.1).
        CatalogError::NotFound(path) => Some((
            MessageId::ErrorCatalogNotFound,
            owned_text_argument("path", path),
        )),
        // Structured numeric fields. Verified UI paths: same open routes as
        // NotFound (error-inventory.md 1.6.1).
        CatalogError::UnsupportedVersion { found, supported } => {
            let found = found.to_string();
            let supported = supported.to_string();
            Some((
                MessageId::ErrorCatalogUnsupportedVersion,
                MessageArgs::new()
                    .with("found", found.as_str())
                    .with("supported", supported.as_str())
                    .to_owned(),
            ))
        }
        // Mixed: raw name value. Verified UI path: library/view.rs:547.
        CatalogError::NameExists(name) => Some((
            MessageId::ErrorCatalogNameExists,
            owned_text_argument("name", name),
        )),
        // Structured unit variants. Verified UI paths: library/view.rs:446,547
        // and library/merge_window.rs:213 (error-inventory.md 1.6.1).
        CatalogError::EntryNotFound => Some((
            MessageId::ErrorCatalogEntryNotFound,
            OwnedMessageArgs::default(),
        )),
        CatalogError::InsideItself => Some((
            MessageId::ErrorCatalogInsideItself,
            OwnedMessageArgs::default(),
        )),
        CatalogError::SmartFolder => Some((
            MessageId::ErrorCatalogSmartFolder,
            OwnedMessageArgs::default(),
        )),
        CatalogError::ProjectNesting => Some((
            MessageId::ErrorCatalogProjectNesting,
            OwnedMessageArgs::default(),
        )),
        // Mixed: raw wrapped serde_json diagnostic. Verified UI paths:
        // library/view.rs:446,547; app/opening.rs:239,297;
        // library/shared_projects/window.rs:403; export/publishing.rs:260.
        CatalogError::Rule(source) => {
            let source = source.to_string();
            Some((
                MessageId::ErrorCatalogRule,
                owned_text_argument(TECHNICAL_DETAILS, &source),
            ))
        }
        // Structured unit variant. Verified UI path: library/view.rs:446,547.
        CatalogError::InvalidKeyword => Some((
            MessageId::ErrorCatalogInvalidKeyword,
            OwnedMessageArgs::default(),
        )),
        // Mixed: raw string payload. Verified UI paths:
        // library/shared_projects/window.rs:403; export/publishing.rs:260.
        CatalogError::Damaged(details) => Some((
            MessageId::ErrorCatalogDamaged,
            owned_text_argument(TECHNICAL_DETAILS, details),
        )),
        // Mixed: raw string payload. Verified UI paths: app/opening.rs:239,297;
        // library/pairs.rs:104,154; library/sidecar_writer.rs:450.
        CatalogError::InvalidComment(details) => Some((
            MessageId::ErrorCatalogInvalidComment,
            owned_text_argument(TECHNICAL_DETAILS, details),
        )),
        // Excluded variants keep the raw fallback (return None):
        // AlreadyExists (fixed-ID backup_window bare open path only), InUse
        // (fixed-ID backup restore path only), Io (fixed-ID/log-only paths),
        // Audit (MCP-only producers, no desktop UI display path). The five
        // custom-metadata variants (CustomFieldNotFound, CustomFieldInUse,
        // CustomTemplateNotFound, CustomMetadataNameExists,
        // InvalidCustomMetadata) stay owned by custom_metadata_error_message.
        // The four already-mapped arms (EditedElsewhere, NoOriginal,
        // NotAllowed, ImageNotFound) are handled before the delegation arm.
        _ => None,
    }
}

/// Map the UI-displayed CoreError variants that arrive through
/// CatalogError::Edits(CoreError). Per-variant messages bake in the
/// "Cannot read or write edits: " wrapper prefix (mirroring the PR #305
/// plugin pattern), so the output stays byte-identical to the previous
/// Display. Only variants with a verified mapper-routed UI display path are
/// mapped; InvalidCustomMetadata and InvalidComment are excluded as CoreError
/// values (flattened into CatalogError/ServiceError/XMP strings before
/// display) and return `None` to keep the raw fallback.
fn core_error_edits_message(
    error: &lumenark_core::CoreError,
) -> Option<(MessageId, OwnedMessageArgs)> {
    use lumenark_core::CoreError;
    match error {
        // Mixed: raw wrapped serde_json diagnostic. Verified UI paths: catalog
        // read/write paths (app/opening.rs:239,297; develop/editor.rs:153-156,
        // 185; and others — error-inventory.md 1.6.1).
        CoreError::Serialization(source) => {
            let source = source.to_string();
            Some((
                MessageId::ErrorCatalogEditsSerialization,
                owned_text_argument(TECHNICAL_DETAILS, &source),
            ))
        }
        // Structured numeric fields. Verified UI paths: catalog read sites
        // (store.rs:246, history.rs:243, hub_values.rs:53).
        CoreError::UnsupportedEditVersion { found, supported } => {
            let found = found.to_string();
            let supported = supported.to_string();
            Some((
                MessageId::ErrorCatalogEditsUnsupportedEditVersion,
                MessageArgs::new()
                    .with("found", found.as_str())
                    .with("supported", supported.as_str())
                    .to_owned(),
            ))
        }
        // Structured numeric fields. Verified UI paths: capture-time write
        // sites (store.rs:214-215,351-352; descriptions.rs:78-80,200-202;
        // sidecars.rs:199-201; undo.rs:349-355).
        CoreError::UnsupportedCaptureTimeVersion { found, supported } => {
            let found = found.to_string();
            let supported = supported.to_string();
            Some((
                MessageId::ErrorCatalogEditsUnsupportedCaptureTimeVersion,
                MessageArgs::new()
                    .with("found", found.as_str())
                    .with("supported", supported.as_str())
                    .to_owned(),
            ))
        }
        // Mixed: raw string payload. Verified UI paths: same capture-time
        // write sites as UnsupportedCaptureTimeVersion.
        CoreError::InvalidCaptureTimeDetails(details) => Some((
            MessageId::ErrorCatalogEditsInvalidCaptureTimeDetails,
            owned_text_argument(TECHNICAL_DETAILS, details),
        )),
        // Excluded as CoreError values: InvalidCustomMetadata and
        // InvalidComment are flattened into CatalogError/ServiceError/XMP
        // strings before display, so they never arrive as CoreError values
        // through a mapper-routed UI path. They keep the raw fallback.
        _ => None,
    }
}

/// Map the UI-displayed CoreError variants that arrive through
/// ServiceError::Template(CoreError). Per-variant messages bake in the
/// "The template cannot be used: " wrapper prefix (mirroring the PR #305
/// plugin pattern), so the output stays byte-identical to the previous
/// Display. Only Serialization and UnsupportedEditVersion arrive through the
/// verified UI paths at layer_templates.rs:339, :429, :492; all other inner
/// variants return `None` and keep the raw fallback.
fn core_error_template_message(
    error: &lumenark_core::CoreError,
) -> Option<(MessageId, OwnedMessageArgs)> {
    use lumenark_core::CoreError;
    match error {
        // Mixed: raw wrapped serde_json diagnostic. Verified UI paths:
        // develop/layer_templates.rs:339 (DevelopErrorTemplateSave), :429 and
        // :492 (DevelopErrorAddLayers).
        CoreError::Serialization(source) => {
            let source = source.to_string();
            Some((
                MessageId::ErrorTemplateSerialization,
                owned_text_argument(TECHNICAL_DETAILS, &source),
            ))
        }
        // Structured numeric fields. Verified UI paths: same layer_templates
        // sites (:429, :492).
        CoreError::UnsupportedEditVersion { found, supported } => {
            let found = found.to_string();
            let supported = supported.to_string();
            Some((
                MessageId::ErrorTemplateUnsupportedEditVersion,
                MessageArgs::new()
                    .with("found", found.as_str())
                    .with("supported", supported.as_str())
                    .to_owned(),
            ))
        }
        // All other CoreError variants (UnsupportedCaptureTimeVersion,
        // InvalidCaptureTimeDetails, InvalidCustomMetadata, InvalidComment)
        // have no mapper-routed UI display path through ServiceError::Template
        // and keep the raw fallback.
        _ => None,
    }
}

/// Map the UI-displayed PeopleError variants at the app boundary. PeopleError
/// has a single variant, Model(String): the outer structure maps here while
/// the raw payload string stays an identified technical detail, so the output
/// stays byte-identical to the previous Display ("Searching the photo failed:
/// {0}", lumenark-people lib.rs). Only variants with a verified mapper-routed
/// UI display path are mapped (recorded with exact app file:line evidence in
/// error-inventory.md); the services-side batch template path
/// (develop/layer_template.rs:832-834) is log-only (warn!) and stays raw.
/// Stable Rust variant identity is used; English strings are never matched.
fn people_error_message(
    error: &lumenark_services::PeopleError,
) -> Option<(MessageId, OwnedMessageArgs)> {
    use lumenark_services::PeopleError;
    match error {
        // Mixed: raw payload string. Verified UI paths:
        // develop/people_tool.rs:261 (DevelopErrorNothingSelected),
        // develop/repair_search.rs:332 (DevelopErrorRepairsFind),
        // develop/area_tools.rs:428 (DevelopErrorNothingSelected), and
        // develop/layer_templates.rs:460 (DevelopErrorAddLayers), all via
        // show_task_error -> task_error_message -> service_error_message.
        PeopleError::Model(details) => Some((
            MessageId::ErrorPeopleModel,
            owned_text_argument(TECHNICAL_DETAILS, details),
        )),
    }
}

/// Map the structured custom-metadata errors at the app boundary. Reason
/// payloads that are only strings remain raw technical details; no English
/// error text is matched to infer a problem kind.
pub(crate) fn custom_metadata_error_message(error: &ServiceError) -> (MessageId, OwnedMessageArgs) {
    match error {
        ServiceError::Catalog(CatalogError::CustomFieldNotFound(id)) => (
            MessageId::ErrorCustomFieldNotFound,
            owned_text_argument("id", id),
        ),
        ServiceError::Catalog(CatalogError::CustomFieldInUse(id)) => (
            MessageId::ErrorCustomFieldInUse,
            owned_text_argument("id", id),
        ),
        ServiceError::Catalog(CatalogError::CustomTemplateNotFound(id)) => (
            MessageId::ErrorCustomTemplateNotFound,
            owned_text_argument("id", id),
        ),
        ServiceError::Catalog(CatalogError::CustomMetadataNameExists(name)) => (
            MessageId::ErrorCustomMetadataNameExists,
            owned_text_argument("name", name),
        ),
        ServiceError::Catalog(CatalogError::InvalidCustomMetadata(details)) => (
            MessageId::ErrorCustomMetadataInvalid,
            owned_text_argument(TECHNICAL_DETAILS, details),
        ),
        _ => {
            // Compatibility for an unstructured diagnostic. The raw-only
            // English message preserves the previous inline output exactly.
            let details = error.to_string();
            (
                MessageId::ErrorCustomMetadataRaw,
                owned_text_argument(TECHNICAL_DETAILS, &details),
            )
        }
    }
}

/// Build an inline editor problem without flattening its stable source.
pub(crate) fn custom_metadata_error_status(
    localization: &Localizer,
    error: &ServiceError,
) -> StatusMessage {
    let (id, args) = custom_metadata_error_message(error);
    StatusMessage::localized(localization, id, &args.as_args(), true)
}

/// Map a background task error without flattening a structured service error.
/// Unknown error types retain their raw text as technical details.
pub(crate) fn task_error_message(
    fallback: MessageId,
    error: &(dyn std::error::Error + Send + Sync + 'static),
) -> (MessageId, OwnedMessageArgs) {
    if let Some(service) = error.downcast_ref::<ServiceError>() {
        service_error_message(fallback, service)
    } else {
        let details = error.to_string();
        (fallback, owned_text_argument(TECHNICAL_DETAILS, &details))
    }
}

/// The raw argument values of a [`TrashProblem`] descriptor. The stable
/// `key` selects the Fluent branch; raw payloads (paths, OS diagnostics,
/// catalog IDs) stay raw named arguments and are never matched as English
/// display text.
pub(crate) struct TrashProblemArgs {
    /// The stable language-neutral key.
    pub key: &'static str,
    /// The primary raw path payload, or empty.
    pub path: String,
    /// The secondary raw path payload, or empty.
    pub other: String,
    /// The raw catalog ID payload, or empty.
    pub catalog_id: String,
    /// The raw error or diagnostic text, or empty.
    pub details: String,
}

/// Extract the raw argument values from a [`TrashProblem`] descriptor.
pub(crate) fn trash_problem_args(problem: &TrashProblem) -> TrashProblemArgs {
    TrashProblemArgs {
        key: problem.key(),
        path: problem
            .path()
            .map(|p| p.display().to_string())
            .unwrap_or_default(),
        other: problem
            .other()
            .map(|p| p.display().to_string())
            .unwrap_or_default(),
        catalog_id: problem.catalog_id().unwrap_or("").to_string(),
        details: problem
            .error()
            .or_else(|| problem.raw_text())
            .unwrap_or("")
            .to_string(),
    }
}

/// The raw argument values of a [`TemplateFileKind`] descriptor. The stable
/// `key` selects the Fluent branch; raw payloads (names, indices, numerics,
/// wrapped diagnostics) stay raw named arguments and are never matched as
/// English display text.
pub(crate) struct TemplateFileKindArgs {
    /// The stable language-neutral key.
    pub key: &'static str,
    /// The template index, pre-formatted, or empty.
    pub index: String,
    /// The template name pre-formatted with Rust `{:?}`, or empty.
    pub name_debug: String,
    /// The found file version, pre-formatted, or empty.
    pub version: String,
    /// The expected file version, pre-formatted, or empty.
    pub expected: String,
    /// The mask image problem key, or empty.
    pub mask_key: &'static str,
    /// The mask width, pre-formatted, or empty.
    pub mask_width: String,
    /// The mask height, pre-formatted, or empty.
    pub mask_height: String,
    /// The raw error diagnostic, or empty.
    pub details: String,
}

/// Extract the raw argument values from a [`TemplateFileKind`] descriptor.
pub(crate) fn template_file_kind_args(problem: &TemplateFileKind) -> TemplateFileKindArgs {
    let mask_problem = problem.mask_problem();
    TemplateFileKindArgs {
        key: problem.key(),
        index: problem.index().map(|i| i.to_string()).unwrap_or_default(),
        name_debug: problem.name().map(|n| format!("{n:?}")).unwrap_or_default(),
        version: problem.version().map(|v| v.to_string()).unwrap_or_default(),
        expected: problem
            .expected_version()
            .map(|v| v.to_string())
            .unwrap_or_default(),
        mask_key: mask_problem.map(|p| p.key()).unwrap_or(""),
        mask_width: mask_problem
            .and_then(|p| p.width())
            .map(|w| w.to_string())
            .unwrap_or_default(),
        mask_height: mask_problem
            .and_then(|p| p.height())
            .map(|h| h.to_string())
            .unwrap_or_default(),
        details: problem.error().unwrap_or("").to_string(),
    }
}

/// The main window title in the active catalog.
pub(crate) fn window_title(localization: &Localizer) -> String {
    let id = if lumenark_services::IS_DEVELOPMENT {
        MessageId::MainWindowTitleDevelopment
    } else {
        MessageId::MainWindowTitle
    };
    localization.text(id)
}

/// Main application state.
pub struct LumenarkApp {
    /// The catalog database. `None` if it could not be opened.
    pub(crate) catalog: Option<Catalog>,
    /// The Library module.
    pub(crate) library: LibraryView,
    pub(crate) import: Import,
    pub(crate) file_drop: FileDrop,
    pub(crate) watch: Watch,
    pub(crate) tether: Tether,
    pub(crate) backup_window: BackupWindow,
    pub(crate) sidecars: SidecarWriter,
    pub(crate) assistants: Assistants,
    pub(crate) missing_files: MissingFiles,
    pub(crate) similar: SimilarPhotos,
    pub(crate) merge: PhotoMerge,
    pub(crate) description_reader: DescriptionReader,
    /// The image being edited.
    pub(crate) session: Option<ImageSession>,
    /// Whether the session has edits that are not in the catalog yet.
    unsaved_edits: bool,
    /// When to try again after saving failed, in seconds since the start.
    save_retry_at: Option<f64>,
    /// The open photo and its virtual copies. Empty without a catalog.
    pub(crate) variants: Vec<ImageRef>,
    /// The active module.
    pub(crate) module: Module,
    /// Renders previews and exports.
    pub(crate) renderer: Arc<Renderer>,
    /// The graphics card that computes, and what the startup selection did.
    pub(crate) graphics: crate::graphics::GraphicsState,
    /// Registry of AI providers for routing capabilities.
    pub(crate) api_keys: std::sync::Arc<lumenark_services::ApiKeyStore>,
    pub(crate) keyword_search: Option<crate::ai_tasks::KeywordSearch>,
    /// The rendered preview of the session.
    pub(crate) preview: PreviewTexture,
    /// The unedited preview, for before/after comparison.
    pub(crate) preview_before: PreviewTexture,
    pub(crate) camera_jpeg: CameraJpeg,
    /// A part of the photo at 100%.
    pub(crate) loupe: Loupe,
    /// Histogram of the session.
    pub(crate) histogram: HistogramView,
    /// Zoom and pan of the canvas.
    pub(crate) canvas: ImageCanvas,
    /// Status message and its stable source, shown in the status bar.
    status: StatusMessage,
    pub(crate) settings: Settings,
    settings_file: SettingsFile,
    /// The active UI catalog, shared with native startup title and errors.
    pub(crate) localization: Arc<Localizer>,
    pub(crate) step_names: crate::develop::tabs::StepNames,
    pub(crate) settings_window: crate::settings::window::SettingsWindow,
    pub(crate) ai_check: AiCheck,
    pub(crate) key_entry: KeyEntry,
    pub(crate) model_download_ui: crate::settings::ai_model_downloads::ModelDownloadUi,
    pub(crate) hub: HubPage,
    pub(crate) galleries: Galleries,
    /// AI providers get one photo at a time.
    pub(crate) ai_queue: std::sync::Arc<tokio::sync::Semaphore>,
    /// Whether the About dialog is open.
    about_open: bool,
    pub(crate) problem_reports: ProblemReports,
    /// The hamburger icon of the app menu, loaded on first use.
    menu_icon: Option<egui::TextureHandle>,
    /// Loads and exports photos in the background (ADR-006).
    pub(crate) tasks: Tasks,
    /// Whether a photo is being loaded.
    pub(crate) is_loading: bool,
    /// Photos that are ready before the user opens them.
    pub(crate) next_photos: crate::develop::ready_photos::NextPhotos,
    /// Whether the user went back to the open photo while another one was loading.
    is_outdated_load: bool,
    /// The photo to load after that. Only the latest one counts, so that stepping
    /// through photos quickly does not load all of them.
    pub(crate) waiting: Option<OpenRequest>,
    /// The virtual copy to open when loading has finished.
    requested_variant: Option<ImageId>,
    /// The photo of the library that the user chose, until it is shown.
    pub(crate) opening: Option<ImageId>,
    /// The photo that the filmstrip has scrolled to.
    pub(crate) shown_in_filmstrip: Option<(ImageId, usize)>,
    /// Selected layers in the layer stack.
    pub(crate) selection: LayerSelection,
    /// Cached thumbnails for the layer stack panel.
    pub(crate) layer_thumbnails: crate::develop::layer_thumbnails::LayerThumbnailCache,
    /// Camera profiles and creative looks.
    pub(crate) look_panel: LookPanel,
    /// Controls for adjustments.
    pub(crate) adjustment_tools: AdjustmentTools,
    /// Tools for editing masks on the canvas.
    pub(crate) mask_tools: MaskTools,
    pub(crate) people: PeopleTool,
    /// Where the sky is searched at the moment.
    pub(crate) sky_search: Option<SubjectTarget>,
    /// Where strokes of the edge-aware brush end.
    pub(crate) edge_search: Option<crate::develop::edge_brush_tool::RunningSearch>,
    pub(crate) chart_tool: ChartTool,
    pub(crate) pen_trial: crate::pen::settings::PenTrial,
    /// Crop and rotation of the photo.
    pub(crate) crop_tool: CropTool,
    pub(crate) repair_tool: RepairTool,
    pub(crate) repair_sharing: RepairSharing,
    pub(crate) denoise_tool: DenoiseTool,
    /// Choosing the lens.
    pub(crate) lens_panel: LensPanel,
    /// The map in the photo info.
    pub(crate) map_panel: crate::develop::map_panel::MapPanel,
    /// The Content Credentials shown in the photo info.
    pub(crate) credentials: crate::develop::credentials::CredentialsView,
    /// State of the Export module: the queue and the destination.
    pub(crate) export_state: crate::export::run::ExportState,
    /// State of the Print module.
    pub(crate) print_state: crate::print::PrintState,
    /// Adjustments copied from a photo, ready to paste.
    pub(crate) copied_adjustments: Option<lumenark_services::CopiedEdits>,
    /// Saved develop presets.
    pub(crate) preset_store: lumenark_services::PresetStore<lumenark_services::DevelopPreset>,
    pub(crate) export_presets: lumenark_services::PresetStore<lumenark_services::ExportPreset>,
    pub(crate) print_presets: lumenark_services::PresetStore<lumenark_services::PrintPreset>,
    pub(crate) import_presets: lumenark_services::PresetStore<lumenark_services::ImportPreset>,
    pub(crate) layer_templates: LayerTemplates,
    /// The dialog for develop presets.
    pub(crate) preset_window: Option<crate::develop::edit_presets::PresetWindow>,
    /// Whether to show the photo without edits.
    pub(crate) show_before: bool,
    /// Whether the Library module shows a large loupe view instead of the grid.
    pub(crate) loupe_active: bool,
    /// Whether the Library module shows two photos side by side for comparison.
    pub(crate) compare_active: bool,
    /// The photo shown on the right side of the compare view (the candidate).
    pub(crate) compare_photo_id: Option<ImageId>,
    /// The session for the right side of the compare view.
    pub(crate) compare_session: Option<ImageSession>,
    /// Whether the right-side compare photo is still loading.
    pub(crate) compare_loading: bool,
    /// The canvas for the right side of the compare view.
    pub(crate) compare_canvas: ImageCanvas,
    /// The preview texture for the right side of the compare view.
    pub(crate) compare_preview: PreviewTexture,
    /// The faces of two similar photos.
    pub(crate) face_views: FaceViews,
    /// Last known zoom of the left canvas, for change detection.
    pub(crate) compare_last_left_view: (f32, egui::Vec2),
    /// Last known zoom of the right canvas, for change detection.
    pub(crate) compare_last_right_view: (f32, egui::Vec2),
    /// The name typed for a new snapshot in the history panel.
    pub(crate) snapshot_name: String,
    pub(crate) focus_points: FocusPoints,
    /// Exists while only the photo is shown.
    pub(crate) focus_mode: Option<FocusMode>,
    pub(crate) second_window: SecondWindow,
    start_size: StartSize,
    pub(crate) second_screens: SecondScreens,
    pub(crate) tablet_input: TabletInput,
    pub(crate) main_screen: WindowScreen,
    pub(crate) main_hdr: WindowHdr,
    /// Whether the layers are also shown as nodes.
    pub(crate) node_view_open: bool,
    pub(crate) settings_profiles: SettingsProfiles,
    pub(crate) theme_settings: ThemeSettings,
    pub(crate) plugin_window: PluginWindow,
}

impl LumenarkApp {
    pub fn new(cc: &eframe::CreationContext<'_>, startup: Startup) -> std::io::Result<Self> {
        let Startup {
            settings_file,
            settings,
            settings_profiles,
            localization,
            mut problem_reports,
        } = startup;
        problem_reports.find_graphics_card(cc.wgpu_render_state.as_ref());
        theme::apply(&cc.egui_ctx, &settings.theme);
        use_fonts(&cc.egui_ctx, &settings.language, &localization);

        // The saved graphics card, applied to the device that computes.
        let saved_card = settings.graphics_card.clone();
        let (renderer, graphics) = startup_graphics(
            &cc.egui_ctx,
            cc.wgpu_render_state.as_ref(),
            saved_card.as_ref(),
        );

        crate::pen::install(cc);
        crate::import::file_drop::install(cc);
        let main_screen = WindowScreen::new(cc);
        let main_hdr = WindowHdr::new(cc);
        let status = StatusMessage::localized(
            &localization,
            MessageId::StatusReady,
            &MessageArgs::new(),
            false,
        );
        let mut app = Self {
            catalog: None,
            library: LibraryView::new(ThumbnailTextures::new(Thumbnails::new(thumbnail_path()))),
            import: Import::default(),
            file_drop: FileDrop::default(),
            watch: Watch::default(),
            tether: Tether::default(),
            backup_window: BackupWindow::default(),
            sidecars: SidecarWriter::default(),
            assistants: Assistants::default(),
            missing_files: MissingFiles::default(),
            similar: SimilarPhotos::default(),
            merge: PhotoMerge::default(),
            description_reader: DescriptionReader::default(),
            session: None,
            unsaved_edits: false,
            save_retry_at: None,
            variants: Vec::new(),
            module: match settings.start_module {
                // There is nothing to export yet.
                Module::Export => Module::Library,
                module => module,
            },
            renderer: Arc::new(renderer),
            graphics,
            api_keys: Default::default(),
            keyword_search: None,
            preview: PreviewTexture::new(cc.wgpu_render_state.clone()),
            preview_before: PreviewTexture::new(cc.wgpu_render_state.clone()),
            camera_jpeg: CameraJpeg::new(cc.wgpu_render_state.clone()),
            loupe: Loupe::new(cc.wgpu_render_state.clone()),
            histogram: HistogramView::default(),
            canvas: ImageCanvas::default(),
            status,
            settings,
            settings_file,
            localization,
            step_names: Default::default(),
            settings_window: Default::default(),
            ai_check: AiCheck::default(),
            key_entry: KeyEntry::default(),
            model_download_ui: Default::default(),
            hub: HubPage::default(),
            galleries: Galleries::default(),
            ai_queue: std::sync::Arc::new(tokio::sync::Semaphore::new(1)),
            about_open: false,
            problem_reports,
            menu_icon: None,
            tasks: Tasks::new()?,
            is_loading: false,
            next_photos: Default::default(),
            is_outdated_load: false,
            waiting: None,
            requested_variant: None,
            opening: None,
            shown_in_filmstrip: None,
            selection: LayerSelection::default(),
            layer_thumbnails: crate::develop::layer_thumbnails::LayerThumbnailCache::new(),
            adjustment_tools: AdjustmentTools::default(),
            mask_tools: MaskTools::default(),
            people: PeopleTool::default(),
            sky_search: None,
            edge_search: None,
            chart_tool: ChartTool::default(),
            pen_trial: Default::default(),
            crop_tool: CropTool::default(),
            repair_tool: RepairTool::default(),
            repair_sharing: RepairSharing::default(),
            denoise_tool: DenoiseTool::default(),
            lens_panel: LensPanel::load(lens_profiles_path()),
            map_panel: crate::develop::map_panel::MapPanel::new(),
            credentials: crate::develop::credentials::CredentialsView::default(),
            export_state: crate::export::run::ExportState::default(),
            print_state: crate::print::PrintState::new(),
            copied_adjustments: None,
            preset_store: lumenark_services::PresetStore::load(presets_path()),
            export_presets: lumenark_services::PresetStore::load(export_presets_path()),
            print_presets: lumenark_services::PresetStore::load(print_presets_path()),
            import_presets: lumenark_services::PresetStore::load(import_presets_path()),
            layer_templates: LayerTemplates::load(),
            preset_window: None,
            show_before: false,
            loupe_active: false,
            compare_active: false,
            compare_photo_id: None,
            compare_session: None,
            compare_loading: false,
            compare_canvas: ImageCanvas::default(),
            compare_preview: PreviewTexture::new(cc.wgpu_render_state.clone()),
            face_views: FaceViews::new(cc.wgpu_render_state.clone()),
            compare_last_left_view: ImageCanvas::default().view(),
            compare_last_right_view: ImageCanvas::default().view(),
            snapshot_name: String::new(),
            focus_points: FocusPoints::default(),
            focus_mode: None,
            settings_profiles,
            theme_settings: ThemeSettings::load(themes_path()),
            plugin_window: PluginWindow::load(plugins_path()),
            look_panel: LookPanel::load(looks_path()),
            node_view_open: false,
            second_screens: SecondScreens::default(),
            tablet_input: TabletInput::default(),
            start_size: StartSize::default(),
            second_window: SecondWindow::new(
                cc.wgpu_render_state.clone(),
                main_screen.another(),
                main_hdr.another(),
            ),
            main_screen,
            main_hdr,
        };

        app.library.layer_templates = app.layer_templates.names();
        app.library.show_in_order(app.settings.library_order);
        app.start_catalog(&cc.egui_ctx);
        app.update_trust_lists_at_startup(&cc.egui_ctx);
        app.apply_screen();
        app.apply_soft_proof();
        use_starting_detail(app.settings.sharpens_new_raw);
        use_starting_lens(app.settings.corrects_lens_of_new_raw);
        app.notify_graphics_fallback(saved_card.as_ref());
        Ok(app)
    }

    /// Tell the user once when the saved card could not be selected. The
    /// saved choice is kept, so the next restart tries it again.
    fn notify_graphics_fallback(&mut self, saved: Option<&crate::settings::GraphicsCardSettings>) {
        if self.graphics.selection == lumenark_image::GraphicsSelection::Fallback {
            let name = saved.map(|card| card.name.as_str()).unwrap_or_default();
            let args = MessageArgs::new().with("name", name);
            self.show_message(MessageId::StatusGraphicsCardFallback, &args);
        }
    }

    /// Apply or clear the soft proof transform on the renderer.
    pub(crate) fn apply_soft_proof(&mut self) {
        let settings = &self.settings.soft_proof;
        if !settings.enabled {
            self.renderer.set_proof(None, false);
            self.invalidate_previews();
            return;
        }
        let Some(printer) = settings.printer() else {
            self.renderer.set_proof(None, false);
            return;
        };
        match lumenark_image::ProofTransform::new(&printer) {
            Ok(proof) => {
                self.renderer.set_proof(Some(proof), settings.gamut_warning);
            }
            Err(e) => {
                self.show_message_error(MessageId::ErrorSoftProof, &e);
                self.settings.soft_proof.enabled = false;
                self.renderer.set_proof(None, false);
            }
        }
        self.invalidate_previews();
    }

    /// Show a registered status, retaining its ID and owned arguments so it
    /// renders again if the active catalog changes.
    pub(crate) fn show_message(&mut self, id: MessageId, args: &MessageArgs) {
        self.status = StatusMessage::localized(&self.localization, id, args, false);
    }

    /// Remove a message that is not true any more, if it is still shown.
    pub(crate) fn forget_message(&mut self, id: MessageId) {
        if self.status.shows(id) {
            self.show_message(MessageId::StatusReady, &MessageArgs::new());
        }
    }

    /// Present an existing status without flattening its source or error kind.
    pub(crate) fn show_status_message(&mut self, message: StatusMessage) {
        self.status = message;
    }

    /// Show the shared message for a photo whose original is on another computer.
    pub(crate) fn show_needs_original(&mut self) {
        self.show_message(MessageId::StatusNeedsOriginal, &MessageArgs::new());
    }

    /// Log a stable message ID and show its registered error with raw technical
    /// details as a separate named argument.
    pub(crate) fn show_message_error(&mut self, id: MessageId, e: &dyn std::error::Error) {
        let details = e.to_string();
        let args = MessageArgs::new().with(TECHNICAL_DETAILS, details.as_str());
        self.show_message_error_with_args(id, &args, e);
    }

    /// Map a background task error and show it with owned arguments. Unknown
    /// error types retain their raw text as technical details.
    pub(crate) fn show_task_error(
        &mut self,
        fallback: MessageId,
        e: &(dyn std::error::Error + Send + Sync + 'static),
    ) {
        let (id, args) = task_error_message(fallback, e);
        self.show_message_error_with_args(id, &args.as_args(), e);
    }

    /// Show a registered error with its mapped arguments and log the raw error.
    pub(crate) fn show_message_error_with_args(
        &mut self,
        id: MessageId,
        args: &MessageArgs,
        e: &dyn std::error::Error,
    ) {
        error!(error = %e, message = %id.as_str(), "App operation failed");
        self.status = StatusMessage::localized(&self.localization, id, args, true);
    }

    /// Map structured service errors at the app boundary. Unmapped errors use
    /// the operation's registered wrapper with raw technical details.
    pub(crate) fn show_service_error(&mut self, fallback: MessageId, e: &ServiceError) {
        let (id, args) = service_error_message(fallback, e);
        self.show_message_error_with_args(id, &args.as_args(), e);
    }

    /// The message in the status bar, if it is an error.
    pub(crate) fn shown_error(&self) -> Option<&str> {
        self.status.is_error().then_some(self.status.text())
    }

    /// Show results of background tasks.
    fn handle_finished_tasks(&mut self, ctx: &egui::Context) {
        while let Some(result) = self.tasks.next_result() {
            match result {
                TaskResult::Loaded(result) => self.finish_loading(ctx, result),
                TaskResult::Denoised(result) => self.finish_denoise(result),
                TaskResult::ReadAhead { path, result } => {
                    self.finish_reading_ahead(ctx, path, result);
                }
                TaskResult::FolderOpened(Ok(())) => {}
                TaskResult::FolderOpened(Err(e)) => {
                    self.show_message_error(MessageId::ErrorFolderOpen, e.as_ref());
                }
                TaskResult::VideoOpened(Ok(())) => {
                    self.show_message(MessageId::StatusVideoOpened, &MessageArgs::new());
                }
                TaskResult::VideoOpened(Err(e)) => {
                    self.show_message_error(MessageId::ErrorVideoPlay, e.as_ref());
                }
                TaskResult::CompareLoaded { id, result } => {
                    self.finish_compare_loading(ctx, id, result);
                }
                TaskResult::LatestLoaded { id, result } => self.finish_loading_latest(id, result),
                TaskResult::Exported(result) => self.finish_export(result),
                TaskResult::Printed(result) => self.finish_print(result),
                TaskResult::ImportStopped(result) => self.finish_import_job(ctx, result),
                TaskResult::ImportJobs(result) => self.show_import_jobs(result),
                TaskResult::LibraryRead(result) => self.finish_reading_library(result),
                TaskResult::FilesChecked(result) => self.finish_checking_files(result),
                TaskResult::ProjectFolderChecked { project, check } => {
                    self.library.set_folder_check(project, check);
                }
                TaskResult::SimilarFound(result) => self.finish_finding_similar(result),
                TaskResult::Merged(result) => self.finish_merging(result),
                TaskResult::FilesFound(result) => self.finish_finding_files(ctx, result),
                TaskResult::BackedUp(result) => self.finish_backup(ctx, result),
                TaskResult::BackedUpBeforeUpdate(result) => {
                    self.finish_backup_before_update(ctx, result);
                }
                TaskResult::BackupList(result) => self.show_backup_list(result),
                TaskResult::CatalogChecked { number, result } => {
                    self.finish_catalog_check(number, result);
                }
                TaskResult::CatalogRepaired(result) => self.finish_repair(ctx, result),
                TaskResult::DamagedReplaced(result) => self.finish_replacing(ctx, result),
                TaskResult::Restored(result) => self.finish_restore(ctx, result),
                TaskResult::DescriptionsRead(result) => self.finish_reading_descriptions(result),
                TaskResult::SidecarsWritten(result) => self.finish_sidecars(ctx, result),
                TaskResult::SidecarsSaved(result) => self.finish_saving_sidecars(result),
                TaskResult::TrustListsUpdated(result) => self.finish_trust_list_update(result),
                TaskResult::CredentialsRead { image, result } => {
                    self.finish_credentials_read(image, result);
                }
                TaskResult::ExportCredentialsChecked { ids, format, with } => {
                    self.finish_export_credentials_check(ids, format, with);
                }
                TaskResult::Devices(result) => self.show_devices(result),
                TaskResult::SourceCards(result) => self.show_source_cards(result),
                TaskResult::Subject { target, result } => self.finish_subject(target, result),
                TaskResult::Sky { target, result } => self.finish_sky(target, result),
                TaskResult::Chart { photo, result } => self.finish_chart_search(photo, result),
                TaskResult::People { image, result } => self.finish_people(ctx, image, result),
                TaskResult::Upright { id, result } => self.finish_upright(id, result),
                TaskResult::Repairs { id, result } => self.finish_repair_search(id, result),
                TaskResult::RepairsCopied(result) => self.finish_repair_copies(result),
                TaskResult::TemplatePlaced { id, result } => {
                    self.finish_placing_template(id, result);
                }
                TaskResult::TemplatesPlaced(result) => self.finish_placing_templates(result),
                TaskResult::Thumbnail { id, result } => {
                    if let Ok(loaded) = &result {
                        let is_awaited = self.library.shared.is_awaited(id);
                        self.library
                            .set_missing(id, loaded.is_missing && !is_awaited);
                    }
                    if let Err(e) = self.library.thumbnails.finish(ctx, id, result) {
                        self.show_message_error(MessageId::ErrorThumbnailCreate, &*e);
                    }
                }
                TaskResult::AiTagged { id, result } => {
                    self.finish_auto_tag(id, result);
                }
                TaskResult::PluginChecked(result) => self.finish_plugin_check(result),
                TaskResult::LooksRendered(result) => self.finish_look_previews(ctx, result),
                TaskResult::LookChecked(result) => self.finish_look_check(result),
                TaskResult::LensProfilesChecked(result) => self.finish_lens_profile_check(result),
                TaskResult::ProfileChecked { pending, fitting } => {
                    self.finish_profile_check(&pending, fitting);
                }
                TaskResult::ApiKeySaved { kind, result } => {
                    self.finish_saving_api_key(kind, result)
                }
                TaskResult::Published(result) => self.finish_publishing(result),
                TaskResult::Gallery(result) => self.finish_gallery_request(result),
                TaskResult::SharedProjects(result) => self.finish_shared_request(ctx, result),
                TaskResult::Feedback(result) => self.finish_feedback_request(result),
                TaskResult::Hub(result) => self.finish_hub_request(ctx, result),
                TaskResult::ApiKeyRemoved(result) => self.finish_removing_api_key(result),
                TaskResult::AiChecked { id, config, result } => {
                    self.finish_ai_check(&id, &config, result);
                }
                TaskResult::ModelDownloaded(result) => self.finish_model_download(result),
            }
        }
    }

    /// The settings of the project that contains the currently selected
    /// library place, if any.
    pub(crate) fn current_project_settings(&self) -> Option<lumenark_core::ProjectSettings> {
        let catalog = self.catalog.as_ref()?;
        let place = self.library.place;
        self.library
            .library
            .project_settings_for_place(catalog, &place)
            .ok()
            .flatten()
    }

    /// The watermark of the project whose photos are exported. `None` without a project or a
    /// watermark, when the text is empty, or when it is damaged (a warning is logged).
    pub(crate) fn export_project_watermark(&self) -> Option<lumenark_core::WatermarkConfig> {
        let project = self.export_state.project?;
        let settings = self.catalog.as_ref()?.project_settings(project).ok()??;
        match serde_json::from_str::<lumenark_core::WatermarkConfig>(&settings.watermark?) {
            Ok(config) if !config.is_empty() => Some(config),
            Ok(_) => None,
            Err(e) => {
                tracing::warn!(error = %e, "Damaged project watermark JSON, ignoring");
                None
            }
        }
    }

    /// The watermark to apply on export: that of the project when it has one, otherwise the
    /// global watermark from the settings.
    pub(crate) fn export_watermark(&self) -> Option<lumenark_core::WatermarkConfig> {
        let project = self.export_project_watermark();
        crate::settings::resolve_watermark(project, &self.settings.watermark)
    }

    /// Render everything that shows the photo again.
    pub(crate) fn invalidate_previews(&mut self) {
        self.invalidate_open_photo();
        self.second_window.preview.invalidate();
    }

    /// Render only the open photo again. The second window can show another one, which would get
    /// coarse while the user moves a slider.
    fn invalidate_open_photo(&mut self) {
        self.preview.invalidate();
        self.preview_before.invalidate();
        self.camera_jpeg.preview.invalidate();
        self.loupe.texture.invalidate();
        if self.second_window_shows_main() {
            self.second_window.preview.invalidate();
        }
    }

    /// Render the open photos again, because the available effects changed.
    pub(crate) fn show_other_effects(&mut self) {
        self.invalidate_previews();
        self.compare_preview.invalidate();
        self.face_views.invalidate();
        self.layer_thumbnails.clear();
        self.histogram.invalidate();
    }

    /// Update everything that depends on the edits of the previous image or variant.
    pub(crate) fn show_other_edits(&mut self) {
        self.invalidate_open_photo();
        self.histogram.invalidate();
        self.show_before = false;
        self.lens_panel.reset();
        self.repair_tool.select(None);
        self.crop_tool.guides.clear();
        self.select_layers(Vec::new());
        // Reading the whole library again takes long if it is large.
        let is_known = |id| self.library.library.image(id).is_some();
        let is_new = self
            .session
            .as_ref()
            .is_some_and(|s| !is_known(s.image_ref().id));
        let was_outdated = self.library.is_outdated;
        self.refresh_catalog_info();
        self.library.is_outdated = was_outdated || is_new;
    }

    /// Read what the UI shows about the catalog. Not needed in every frame.
    pub(crate) fn refresh_catalog_info(&mut self) {
        self.library.is_outdated = true;
        let Some(catalog) = &self.catalog else { return };
        let path = self.session.as_ref().map(|s| s.image_ref().path.clone());
        let variants = path.map_or(Ok(Vec::new()), |path| catalog.list_variants(&path));
        match variants {
            Ok(variants) => self.variants = variants,
            Err(e) => self.show_message_error(MessageId::ErrorCatalogRead, &e),
        }
    }

    /// Switch to another module.
    pub(crate) fn set_module(&mut self, module: Module) {
        self.finish_descriptions(&[]);
        self.module = module;
        if module != Module::Develop {
            self.choose_tool(CanvasTool::None);
        }
        self.show_before = false;
        self.camera_jpeg.close();
    }

    /// Write pending edits to the catalog. On failure they stay pending.
    pub(crate) fn save_edits(&mut self) -> Result<(), ServiceError> {
        if self.unsaved_edits
            && let (Some(catalog), Some(session)) = (&self.catalog, &mut self.session)
        {
            let result = session.save(catalog);
            if let Err(ServiceError::Catalog(CatalogError::NotAllowed)) = result {
                // The rights changed since the edit, and nothing can store it any more.
                self.undo_locked_edit();
                return Ok(());
            }
            let has_others = result.as_ref().is_err_and(is_edited_elsewhere);
            if has_others {
                session.save_after_others(catalog)?;
            } else {
                result?;
            }
            self.library.thumbnails.invalidate(session.image_ref().id);
            self.unsaved_edits = false;
            let author = session.last_other_author().map(str::to_string);
            if has_others {
                if let Some(author) = author {
                    let args = MessageArgs::new().with("author", author.as_str());
                    self.show_message(MessageId::StatusOtherEdits, &args);
                } else {
                    self.show_message(MessageId::StatusOtherEditsAssistant, &MessageArgs::new());
                }
            }
        }
        Ok(())
    }

    pub(crate) fn has_unsaved_edits(&self) -> bool {
        self.unsaved_edits
    }

    /// Save after an edit. If that fails, tell the user and try again later.
    fn save_automatically(&mut self, ctx: &egui::Context) {
        let now = ctx.input(|i| i.time);
        if self.save_retry_at.is_some_and(|time| now < time) {
            return;
        }
        let failed_before = self.save_retry_at.take().is_some();
        match self.save_edits() {
            Ok(()) if failed_before => {
                self.show_message(MessageId::StatusEditsSavedAgain, &MessageArgs::new());
            }
            Ok(()) => {}
            Err(e) => {
                self.save_retry_at = Some(now + SAVE_RETRY_SECONDS);
                ctx.request_repaint_after(std::time::Duration::from_secs_f64(SAVE_RETRY_SECONDS));
                if !failed_before {
                    self.show_message_error(MessageId::ErrorEditsSaveRetry, &e);
                }
            }
        }
    }

    /// Save edits, tell the user, and exit, because the window cannot be drawn.
    fn exit_after_device_loss(&mut self) -> ! {
        self.save_last_export_queue();
        let message = match self.save_edits() {
            Ok(()) if !self.unsaved_edits => MessageId::DeviceLostSaved,
            _ => MessageId::DeviceLostUnsaved,
        };
        // Drawn by the system, so it works without the graphics device.
        rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Error)
            .set_title(self.localization.text(MessageId::MainWindowTitle))
            .set_description(self.localization.text(message))
            .show();
        // A normal exit would draw another frame first, which can crash.
        std::process::exit(1)
    }

    /// Render the toolbar with the module switcher on the right.
    fn ui_toolbar(&mut self, ui: &mut egui::Ui) {
        let size = egui::vec2(ui.available_width(), 30.0);
        let layout = egui::Layout::left_to_right(egui::Align::Center);
        ui.allocate_ui_with_layout(size, layout, |ui| {
            ui.set_min_size(size);
            let version = MessageArgs::new().with("version", env!("CARGO_PKG_VERSION"));
            ui.heading(self.localization.text(MessageId::MainWindowTitle))
                .on_hover_text(self.localization.format(MessageId::AppVersion, &version));

            // Right to left, so the last module comes first.
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let icon = self.menu_icon.get_or_insert_with(|| {
                    ui.ctx().load_texture(
                        "menu-icon",
                        crate::develop::tool_bar::menu_icon_image(),
                        egui::TextureOptions::LINEAR,
                    )
                });
                let image = egui::Image::from_texture(egui::load::SizedTexture::new(
                    icon.id(),
                    egui::vec2(18.0, 18.0),
                ))
                .tint(ui.visuals().text_color());
                let shortcuts = &self.settings.shortcuts;
                let settings_hint = shortcuts.localized_hint(
                    &self.localization,
                    MessageId::SettingsLabel,
                    ShortcutAction::Settings,
                );
                ui.menu_image_button(image, |ui| {
                    if ui
                        .button(self.localization.text(MessageId::MenuSettings))
                        .on_hover_text(settings_hint)
                        .clicked()
                    {
                        self.settings_window.open(None);
                    }
                    self.ui_profile_menu(ui);
                    if ui
                        .button(self.localization.text(MessageId::MenuPlugins))
                        .clicked()
                    {
                        self.settings_window.open(Some(SettingsPage::Plugins));
                    }
                    let hub = &self.settings.collaboration.hub;
                    let has_galleries =
                        (hub.is_on && !hub.is_guest) || self.galleries.list().next().is_some();
                    if has_galleries
                        && ui
                            .button(self.localization.text(MessageId::MenuGalleries))
                            .clicked()
                    {
                        self.open_galleries(ui.ctx());
                    }
                    let has_shared = self.settings.collaboration.hub.is_on
                        || !self.library.shared.list.is_empty();
                    if has_shared
                        && ui
                            .button(self.localization.text(MessageId::MenuSharedProjects))
                            .clicked()
                    {
                        self.open_shared_projects(ui.ctx());
                    }
                    if ui
                        .button(self.localization.text(MessageId::MenuImportHistory))
                        .clicked()
                    {
                        self.import.history.open();
                    }
                    if ui
                        .button(self.localization.text(MessageId::MenuAssistantChanges))
                        .clicked()
                    {
                        self.assistants.log.open();
                    }
                    if ui
                        .button(self.localization.text(MessageId::MenuCatalogBackup))
                        .clicked()
                    {
                        self.open_backups();
                    }
                    if ui
                        .button(self.localization.text(MessageId::MenuReportProblem))
                        .clicked()
                    {
                        self.open_problem_report();
                    }
                    if ui
                        .button(self.localization.text(MessageId::MenuAbout))
                        .clicked()
                    {
                        self.about_open = true;
                    }
                    ui.separator();
                    if ui
                        .button(self.localization.text(MessageId::MenuExit))
                        .clicked()
                    {
                        // The normal window close, so on_exit saves settings
                        // and edits like the close button does.
                        ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                })
                .response
                .on_hover_text(self.localization.text(MessageId::MenuTooltip));
                self.ui_modules(ui);
            });
        });
    }

    fn ui_modules(&mut self, ui: &mut egui::Ui) {
        let modules = [
            Module::Library,
            Module::Develop,
            Module::Export,
            Module::Print,
        ];
        let labels = modules.map(|module| module.label(&self.localization));
        let shown: Vec<_> = modules
            .iter()
            .zip(&labels)
            .map(|(module, name)| Segment {
                name: name.as_str(),
                is_active: self.module == *module,
                is_enabled: *module != Module::Export
                    || self.module == *module
                    || self.can_export(),
            })
            .collect();
        let hint = self.localization.text(if self.module == Module::Library {
            MessageId::ModuleExportHintLibrary
        } else {
            MessageId::ModuleExportHintPhoto
        });
        for (button, module) in segments(ui, &shown).into_iter().zip(modules) {
            if button.on_disabled_hover_text(hint.as_str()).clicked() {
                match module {
                    Module::Export => self.open_export(),
                    Module::Print => self.open_print(),
                    _ => self.set_module(module),
                }
            }
        }
    }

    /// Use the looks, camera and lens profiles, and plugins that were restored from a backup.
    pub(crate) fn reload_add_ons(&mut self) {
        self.look_panel.reload(looks_path());
        self.lens_panel.reload(lens_profiles_path());
        self.plugin_window = PluginWindow::load(plugins_path());
        self.show_other_effects();
    }

    /// Use the settings and presets that were restored from a backup. Returns what does not work
    /// with them, for example if this computer does not have the color profile of the screen.
    pub(crate) fn reload_settings(&mut self, ctx: &egui::Context) -> Option<StatusMessage> {
        let (file, settings) = SettingsFile::load(settings_path());
        let backup = std::mem::take(&mut self.settings.backup);
        self.settings_file = file;
        // The folder can be on another computer, and the user would not find the backups that
        // were created since.
        let mut settings = Settings { backup, ..settings };
        // The key in the keychain is not in the backup, and belongs to the current connection.
        settings.collaboration.hub = self.settings.collaboration.hub.clone();
        self.settings_profiles = SettingsProfiles::load(settings_profiles_path());
        self.theme_settings = ThemeSettings::load(themes_path());
        self.preset_store = lumenark_services::PresetStore::load(presets_path());
        self.export_presets = lumenark_services::PresetStore::load(export_presets_path());
        self.print_presets = lumenark_services::PresetStore::load(print_presets_path());
        self.import_presets = lumenark_services::PresetStore::load(import_presets_path());
        self.layer_templates = LayerTemplates::load();
        self.library.layer_templates = self.layer_templates.names();
        let mut problem = self.use_settings(ctx, settings).1;
        // A backup can replace the local language preference, so resolve it again.
        self.reload_localization(ctx);
        if let Some(problem) = &mut problem {
            problem.reload(&self.localization);
        }
        // Keep the problem's stable source for the restore report. It is
        // reloaded with the new catalog and rendered again by the report,
        // rather than flattened into a cached English string.
        problem
    }

    /// Re-resolve the active catalog after a local preference was replaced.
    /// Profile-only switches and Undo deliberately do not call this method.
    pub(crate) fn reload_localization(&mut self, ctx: &egui::Context) {
        let localization = Arc::new(localizer_for(&self.settings.language));
        self.status.reload(&localization);
        self.settings_profiles.reload_problems(&localization);
        self.import.reload_report(&localization);
        self.print_state.reload_status(&localization);
        self.galleries.reload_localization(&localization);
        self.plugin_window.reload_localization(&localization);
        // Other cached editor problems need explicit reloads. Drafts, rows,
        // shortcut listening/conflict state, and Collaboration's render-time
        // problem descriptor are deliberately left untouched.
        self.library
            .custom_field_editor
            .reload_localization(&localization);
        self.library
            .custom_template_editor
            .reload_localization(&localization);
        use_fonts(ctx, &self.settings.language, &localization);
        self.localization = localization;
        ctx.request_repaint();
    }

    /// Replace all settings. Returns the previous ones, and what does not work.
    /// Localization is unchanged; callers that replace the local language must
    /// call `reload_localization` themselves.
    pub(crate) fn use_settings(
        &mut self,
        ctx: &egui::Context,
        settings: Settings,
    ) -> (Settings, Option<StatusMessage>) {
        let previous = std::mem::replace(&mut self.settings, settings);
        self.settings_window.shortcuts.cancel();
        self.settings_window.collaboration.cancel();
        self.ai_check = AiCheck::default();
        self.key_entry = KeyEntry::default();
        if self.settings.library_order != previous.library_order {
            self.library.show_in_order(self.settings.library_order);
        }
        theme::apply(ctx, &self.settings.theme);
        let placeholder = StatusMessage::legacy(&self.localization, String::new(), false);
        let before = std::mem::replace(&mut self.status, placeholder);
        self.apply_screen();
        self.apply_soft_proof();
        use_starting_detail(self.settings.sharpens_new_raw);
        use_starting_lens(self.settings.corrects_lens_of_new_raw);
        self.save_settings();
        let message = std::mem::replace(&mut self.status, before);
        let problem = if message.is_error() {
            Some(message)
        } else {
            None
        };
        (previous, problem)
    }

    pub(crate) fn save_settings(&mut self) {
        if self.backup_window.is_restoring() {
            // It would replace the restored ones.
            return;
        }
        if let Err(e) = self.settings_file.save(&self.settings) {
            // Not worth a message on every click.
            warn!(error = %e, "Failed to save settings");
        }
    }

    /// Render the About dialog as an overlay window.
    fn ui_about(&mut self, ctx: &egui::Context) {
        if !self.about_open {
            return;
        }

        let mut open = self.about_open;
        let window = egui::Window::new(self.localization.text(MessageId::AboutTitle))
            // Keep the legacy English salt so a translated title does not
            // change the egui window identity or reset its preserved state.
            .id(egui::Id::unique("About Lumenark"))
            .open(&mut open)
            .collapsible(false)
            .resizable(false);
        centered(window, ctx).show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.strong(self.localization.text(MessageId::AboutCredits));
                for credit in crate::credits::credits() {
                    ui.horizontal(|ui| {
                        ui.strong(credit.name);
                        if !credit.version.is_empty() {
                            ui.weak(credit.version.as_str());
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        ui.weak(self.localization.text(MessageId::AboutLicense));
                        ui.hyperlink_to(credit.license, credit.license_url);
                        if let Some(url) = credit.url {
                            ui.hyperlink_to(self.localization.text(MessageId::AboutHomePage), url);
                        }
                    });
                    ui.add_space(6.0);
                }
            });
        });
        self.about_open = open;
    }

    /// Undo or redo. `step` returns whether it changed anything.
    pub(crate) fn travel(&mut self, step: impl FnOnce(&mut ImageSession) -> bool) {
        if let Some(session) = &mut self.session
            && step(session)
        {
            self.selection.retain_existing(session);
            self.repair_tool.select(None);
            if self.mask_tools.tool == CanvasTool::Brush {
                // Painting goes on. Without a mask, the next stroke creates one.
                self.mask_tools.stop_painting();
                self.find_brush();
            } else if !self.mask_tools.tool.is_crop() && self.mask_tools.tool != CanvasTool::Repair
            {
                // The mask it edits may be gone.
                self.mask_tools.select(0);
            }
            self.mark_edits_dirty();
        }
    }

    pub(crate) fn mark_edits_dirty(&mut self) {
        if self.is_open_photo_locked() {
            return self.undo_locked_edit();
        }
        self.unsaved_edits = true;
        self.show_before = false;
        self.camera_jpeg.close();
        self.print_state.reload_photos();
        self.invalidate_open_photo();
        self.histogram.invalidate();
    }

    /// Show a photo of others as it is in the catalog, because the user cannot change it.
    fn undo_locked_edit(&mut self) {
        let (Some(catalog), Some(session)) = (&self.catalog, &mut self.session) else {
            return;
        };
        self.unsaved_edits = false;
        match read_edits(catalog, session.image_ref().id) {
            Ok((image, graph, history)) => session.replace_graph(image, graph, history),
            Err(e) => return self.show_message_error(MessageId::ErrorEditsRead, &e),
        }
        self.show_other_edits();
        self.show_message(MessageId::StatusSharedPhotoReadOnly, &MessageArgs::new());
    }

    /// Render the status bar. It does not show the size of the library, because beside the spinner that
    /// looks like the number of photos that are being changed.
    fn ui_status_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            let color = if self.status.is_error() {
                ui.visuals().error_fg_color
            } else {
                ui.visuals().weak_text_color()
            };
            ui.colored_label(color, self.status.text());

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if self.tasks.is_busy() {
                    ui.spinner();
                }
                self.ui_import_progress(ui);
                self.ui_interrupted_import(ui);
                self.ui_watch_status(ui);
                self.ui_search_progress(ui);
                self.ui_similar_status(ui);
                self.ui_merge_status(ui);
                self.ui_keyword_progress(ui);
                self.ui_export_status(ui);
                self.ui_print_status(ui);
                self.ui_publish_status(ui);
            });
        });
    }
}

/// The renderer and the graphics state at startup: what the selection did
/// with the saved card, and the adapters the Settings page can offer.
fn startup_graphics(
    ctx: &egui::Context,
    state: Option<&egui_wgpu::RenderState>,
    saved: Option<&crate::settings::GraphicsCardSettings>,
) -> (Renderer, crate::graphics::GraphicsState) {
    let choice = saved.and_then(|card| card.identity());
    let (renderer, selection, active) = create_renderer(ctx, state, choice.as_ref());
    let inventory = state
        .map(|state| {
            state
                .available_adapters
                .iter()
                .filter_map(|adapter| {
                    crate::graphics::GraphicsAdapterEntry::from_info(&adapter.get_info())
                })
                .collect()
        })
        .unwrap_or_default();
    // The choice that was tried at startup and fell back, so Settings can
    // explain the fallback only while that choice is still saved.
    let failed = (selection == lumenark_image::GraphicsSelection::Fallback)
        .then(|| choice.clone())
        .flatten();
    (
        renderer,
        crate::graphics::GraphicsState {
            inventory,
            selection,
            active,
            failed,
        },
    )
}

/// Render on the graphics card that computes: the window's own device, or a
/// second device on the saved card. Returns the renderer, what the selection
/// did with the saved choice, and the adapter that computes now.
fn create_renderer(
    ctx: &egui::Context,
    state: Option<&egui_wgpu::RenderState>,
    choice: Option<&lumenark_image::AdapterIdentity>,
) -> (
    Renderer,
    lumenark_image::GraphicsSelection,
    Option<wgpu::AdapterInfo>,
) {
    use lumenark_image::{GraphicsSelection, enumerate_adapters, select_graphics};

    let Some(state) = state else {
        return (Renderer::cpu(), GraphicsSelection::Automatic, None);
    };
    // The default is to panic. After a device loss, that would happen before the
    // app can save edits and inform the user.
    state
        .device
        .on_uncaptured_error(Arc::new(|e| error!(error = %e, "Graphics error")));

    let window = state.adapter.get_info();
    // Render on the window's device, as before.
    let shared = |ctx: &egui::Context| {
        let ctx = ctx.clone();
        Renderer::for_window(
            &window,
            state.device.clone(),
            state.queue.clone(),
            // Run `ui` soon, which handles the loss.
            move || ctx.request_repaint(),
        )
    };
    // The active adapter is named only when a GPU actually computes; the
    // window's adapter can be a software one, and then the CPU renders.
    let shared_result = |renderer: Renderer, selection: GraphicsSelection| {
        let active = renderer.has_gpu().then(|| window.clone());
        (renderer, selection, active)
    };

    let Some(choice) = choice else {
        return shared_result(shared(ctx), GraphicsSelection::Automatic);
    };

    let adapters = enumerate_adapters();
    let infos: Vec<wgpu::AdapterInfo> = adapters.iter().map(|adapter| adapter.get_info()).collect();
    let selection = select_graphics(Some(choice), &window, &infos);
    if let GraphicsSelection::Split(identity) = &selection {
        // The unique hardware match that select_graphics found.
        let matched = adapters.iter().find(|adapter| {
            let info = adapter.get_info();
            info.device_type != wgpu::DeviceType::Cpu && identity.matches(&info)
        });
        if let Some(adapter) = matched {
            let ctx = ctx.clone();
            match lumenark_image::GpuRenderer::on_adapter(adapter, move || ctx.request_repaint()) {
                Ok(gpu) => {
                    info!(
                        adapter = %adapter.get_info().name,
                        "Computing on the chosen graphics card"
                    );
                    return (Renderer::gpu(gpu), selection, Some(adapter.get_info()));
                }
                Err(e) => {
                    warn!(error = %e, "The chosen graphics card did not work");
                }
            }
        }
        // No usable device on the chosen card: compute like Automatic and
        // inform the user. The saved choice is kept for the next restart.
        return shared_result(shared(ctx), GraphicsSelection::Fallback);
    }
    shared_result(shared(ctx), selection)
}

impl eframe::App for LumenarkApp {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = &ui.ctx().clone();

        self.follow_second_screen(ctx, frame);

        self.follow_screen(ctx);
        self.start_size.check(ctx);

        self.follow_keyboard_zoom(ctx);
        self.handle_finished_tasks(ctx);
        self.handle_assistants(ctx);
        self.handle_tethering(ctx);
        self.handle_watched_photos(ctx);
        self.handle_dropped_files(ctx);
        self.update_galleries(ctx);
        self.update_feedback(ctx);
        self.update_shared_projects(ctx);

        // Keyboard shortcuts.
        self.handle_tablet_keys(ctx, false);
        self.handle_keyboard_shortcuts(ctx);

        #[cfg(debug_assertions)]
        {
            if self.renderer.reload_changed_shaders() {
                self.invalidate_previews();
                self.histogram.invalidate();
            }
            // Check again even without user input.
            ctx.request_repaint_after(std::time::Duration::from_secs(1));
        }

        // Toolbar at top
        self.check_focus_mode(ctx);
        let is_shown = !self.is_focused();
        show_panel(ui, egui::Panel::top("toolbar"), is_shown, |ui| {
            ui.add_space(4.0);
            self.ui_toolbar(ui);
            ui.add_space(4.0);
        });

        // Status bar at bottom
        show_panel(ui, egui::Panel::bottom("status"), is_shown, |ui| {
            ui.add_space(2.0);
            self.ui_status_bar(ui);
            ui.add_space(2.0);
        });

        match self.module {
            // The photo is shown there when it is ready.
            Module::Library if self.is_opening_in_develop() => self.ui_editor(ui),
            Module::Library => self.ui_library(ui),
            Module::Develop => self.ui_editor(ui),
            Module::Export => self.ui_export(ui),
            Module::Print => self.ui_print(ui),
        }
        self.update_import_history(ctx);
        self.ui_import_history(ctx);
        self.ui_assistant_log(ctx);
        self.ui_import_report(ctx);
        self.ui_backups(ctx);
        self.ui_sidecar_questions(ctx);
        self.ui_pair_question(ctx);
        self.ui_description_question(ctx);
        self.ui_time_dialog(ctx);
        self.ui_merge_dialog(ctx);
        self.ui_template_dialog(ctx);
        self.ui_preset_window(ctx);
        self.ui_reset_photos(ctx);
        self.update_preset_names();
        self.ui_node_view(ctx);
        self.ui_watch_dialog(ctx);
        self.ui_tether_dialogs(ctx);
        self.ui_project_settings_dialog(ctx);

        // Settings overlay window
        self.ui_settings(ctx);
        self.ui_recovery_code(ctx);
        self.ui_galleries(ctx);
        self.ui_shared_projects(ctx);
        self.ui_publish_dialog(ctx);
        self.ui_about(ctx);
        self.ui_credentials_window(ctx);
        self.ui_problem_reports(ctx);
        self.ui_second_window(ctx);

        if self.renderer.is_device_lost() {
            self.exit_after_device_loss();
        }
        if let Some(notice) = self.renderer.take_notice() {
            let notice = render_notice_text(&self.localization, &notice);
            self.status
                .push_technical_notice(&self.localization, notice);
        }

        // Save when the user lets go, not on every step of a drag. That is also
        // what one undo step contains.
        let has_edges = self.update_edge_brush(ctx);
        if !self.is_any_pointer_down(ctx) {
            if let Some(session) = &mut self.session {
                session.finish_step();
            }
            self.update_denoise(ctx);
            // Saving would search for the edges here, and not in the background.
            if has_edges {
                self.save_automatically(ctx);
            }
            self.write_sidecars_automatically(ctx);
            self.check_files(ctx);
            self.read_descriptions_automatically(ctx);
        }
        self.save_export_queue(ctx);
        self.read_ahead(ctx);
        // Every setting is changed with the mouse.
        if ctx.input(|i| i.pointer.any_released()) || self.second_window.is_released {
            self.save_settings();
        }
    }

    fn on_exit(&mut self) {
        // The app ends once all tasks have.
        self.import.interrupt();
        if !self.tether.is_running() {
            self.watch.stop();
        }
        self.missing_files.cancel();
        self.denoise_tool.cancel();
        self.similar.cancel();
        self.merge.cancel();
        self.model_download_ui.cancel();
        if let Some(progress) = self.print_state.progress() {
            progress.cancel();
        }
        if let Some(search) = &self.keyword_search {
            search.cancel();
        }
        self.description_reader.cancel();
        self.finish_descriptions(&[]);
        self.save_settings();
        if let Err(e) = self.save_edits() {
            error!(error = %e, "Failed to save edits");
            let details = e.to_string();
            let args = MessageArgs::new().with(TECHNICAL_DETAILS, details.as_str());
            rfd::MessageDialog::new()
                .set_level(rfd::MessageLevel::Error)
                .set_title(self.localization.text(MessageId::MainWindowTitle))
                .set_description(self.localization.format(MessageId::ExitSaveError, &args))
                .show();
        }
        self.end_export();
        self.end_publishing();
        self.library.shared.stop();
        self.tether.end();
        self.watch.end();
        self.model_download_ui.end();
        // Not after `run_native`, which does not return on macOS.
        self.problem_reports.end_session();
    }
}

impl Drop for LumenarkApp {
    /// Save edits even if the app ends because of a panic.
    fn drop(&mut self) {
        if let Err(e) = self.save_edits() {
            error!(error = %e, "Failed to save edits");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn service_errors_map_structure_and_keep_raw_fallback_details() {
        let localization = Localizer::bootstrap();
        let edited_elsewhere = ServiceError::Catalog(CatalogError::EditedElsewhere);
        let (id, args) =
            service_error_message(MessageId::ErrorAssistantReadEdits, &edited_elsewhere);
        assert_eq!(id, MessageId::ErrorEditedElsewhere);
        assert_eq!(
            localization.format(id, &args.as_args()),
            "The photo was edited somewhere else at the same time"
        );

        // StillShared is now mapped; a deferred variant keeps the raw fallback.
        let mapped = ServiceError::StillShared;
        let (id, args) = service_error_message(MessageId::ErrorAssistantReadEdits, &mapped);
        assert_eq!(id, MessageId::ErrorStillShared);
        assert_eq!(
            localization.format(id, &args.as_args()),
            "The project is still shared"
        );

        // Template(CoreError) stays deferred until the CoreError domain mapper
        // exists, so it keeps the operation wrapper with raw technical details.
        let unmapped = ServiceError::Template(lumenark_core::CoreError::InvalidComment(
            "bad comment".into(),
        ));
        let (id, args) = service_error_message(MessageId::ErrorAssistantReadEdits, &unmapped);
        assert_eq!(id, MessageId::ErrorAssistantReadEdits);
        assert_eq!(
            localization.format(id, &args.as_args()),
            "Failed to read edits that were made elsewhere: The template cannot be used: Invalid comment: bad comment"
        );

        let structured: crate::tasks::TaskError =
            Box::new(ServiceError::Catalog(CatalogError::EditedElsewhere));
        let (id, args) = task_error_message(MessageId::ErrorImportNotFinished, structured.as_ref());
        assert_eq!(id, MessageId::ErrorEditedElsewhere);
        assert_eq!(
            localization.format(id, &args.as_args()),
            "The photo was edited somewhere else at the same time"
        );

        let unknown: crate::tasks::TaskError = Box::new(std::io::Error::other("disk failed"));
        let (id, args) = task_error_message(MessageId::ErrorImportNotFinished, unknown.as_ref());
        assert_eq!(id, MessageId::ErrorImportNotFinished);
        assert_eq!(
            localization.format(id, &args.as_args()),
            "The import is not finished: disk failed"
        );
    }

    #[test]
    fn opening_service_errors_use_stable_messages_and_raw_values() {
        let localization = Localizer::bootstrap();
        let cases = [
            (
                ServiceError::FileMissing("photo.jpg".into()),
                MessageId::ErrorFileMissing,
                "The file is missing, or its drive is not connected: photo.jpg",
            ),
            (
                ServiceError::PhotoMissing,
                MessageId::ErrorPhotoMissing,
                "The photo is missing, or its drive is not connected",
            ),
            (
                ServiceError::FileChanged("photo.jpg".into()),
                MessageId::ErrorFileChanged,
                "The file was changed by another program after its import: photo.jpg",
            ),
            (
                ServiceError::Catalog(CatalogError::NoOriginal),
                MessageId::StatusNeedsOriginal,
                "This needs the original, which is on another computer and not here yet",
            ),
            (
                ServiceError::Catalog(CatalogError::NotAllowed),
                MessageId::StatusSharedPhotoReadOnly,
                "You may not edit this photo of a shared project. Create a virtual copy to edit it",
            ),
            (
                ServiceError::Catalog(CatalogError::ImageNotFound("42".to_string())),
                MessageId::ErrorImageNotInCatalog,
                "The photo is not in the catalog: 42",
            ),
        ];
        for (error, expected_id, expected) in cases {
            let (id, args) = service_error_message(MessageId::ErrorOpenImage, &error);
            assert_eq!(id, expected_id);
            assert_eq!(localization.format(id, &args.as_args()), expected);
        }
    }

    /// Every newly mapped structured service error produces its registered
    /// message with byte-identical English to the previous `Display` output,
    /// typed/raw arguments, and the stable message ID as the log identity.
    #[test]
    fn file_operation_service_errors_map_to_stable_messages() {
        let localization = Localizer::bootstrap();
        let cases: [(ServiceError, MessageId, &str); 10] = [
            (
                ServiceError::BackupMissing("/tmp/backup.lumcat".into()),
                MessageId::ErrorBackupMissing,
                "The backup disappeared: /tmp/backup.lumcat",
            ),
            (
                ServiceError::RestoreFromItself,
                MessageId::ErrorRestoreFromItself,
                "This file is the catalog itself. Choose a backup",
            ),
            (
                ServiceError::DamagedCopy,
                MessageId::ErrorDamagedCopy,
                "The copy differs from the original file",
            ),
            (
                ServiceError::WouldOverwriteOriginal("original.raw".into()),
                MessageId::ErrorWouldOverwriteOriginal,
                "Refusing to overwrite an original image: original.raw",
            ),
            (
                ServiceError::DestinationExists("export.jpg".into()),
                MessageId::ErrorDestinationExists,
                "Destination file already exists: export.jpg",
            ),
            (
                ServiceError::DestinationRequired,
                MessageId::ErrorDestinationRequired,
                "Photos on a camera or memory card must be copied to a folder",
            ),
            (
                ServiceError::FolderMissing("/tmp/folder".into()),
                MessageId::ErrorFolderMissing,
                "This folder does not exist: /tmp/folder",
            ),
            (
                ServiceError::SourceMissing("/tmp/source".into()),
                MessageId::ErrorSourceMissing,
                "The source folder is missing, or its drive is not connected: /tmp/source",
            ),
            (
                ServiceError::DestinationMissing("/tmp/dest".into()),
                MessageId::ErrorDestinationMissing,
                "The destination folder is missing, or its drive is not connected: /tmp/dest",
            ),
            (
                ServiceError::CopyChanged("photo.jpg".into()),
                MessageId::ErrorCopyChanged,
                "The library has this photo, but its file is missing or was changed: photo.jpg",
            ),
        ];
        for (error, expected_id, expected) in cases {
            // The mapped ID replaces the operation fallback as the log identity,
            // matching the established pattern of the previously mapped variants.
            let (id, args) = service_error_message(MessageId::ErrorOpenImage, &error);
            assert_eq!(id, expected_id, "variant {error:?}");
            assert_eq!(
                localization.format(id, &args.as_args()),
                expected,
                "variant {error:?}"
            );
            // Byte-identical to the previous raw Display output.
            assert_eq!(
                localization.format(id, &args.as_args()),
                error.to_string(),
                "Display mismatch for {error:?}"
            );
        }
    }

    #[test]
    fn camera_service_errors_map_to_stable_messages() {
        let localization = Localizer::bootstrap();
        let cases: [(ServiceError, MessageId, &str); 6] = [
            (
                ServiceError::CameraLocked,
                MessageId::ErrorCameraLocked,
                "The camera shows no photos. Unlock it, and allow access to files if it asks",
            ),
            (
                ServiceError::CameraInUse,
                MessageId::ErrorCameraInUse,
                "Another program uses the camera. Close programs that show its photos, then connect it again",
            ),
            (
                ServiceError::CameraNotAllowed,
                MessageId::ErrorCameraNotAllowed,
                "The system does not allow access to the camera",
            ),
            (
                ServiceError::CameraDisconnected,
                MessageId::ErrorCameraDisconnected,
                "The connection to the camera was lost",
            ),
            (
                ServiceError::CameraMissing("EOS R5".to_string()),
                MessageId::ErrorCameraMissing,
                "This camera is not connected: EOS R5. Connect it and turn it on, then continue",
            ),
            (
                ServiceError::PhotoNotOnCamera,
                MessageId::ErrorPhotoNotOnCamera,
                "The photo is not on the camera any more",
            ),
        ];
        for (error, expected_id, expected) in cases {
            let (id, args) = service_error_message(MessageId::ErrorImportNotFinished, &error);
            assert_eq!(id, expected_id, "variant {error:?}");
            assert_eq!(
                localization.format(id, &args.as_args()),
                expected,
                "variant {error:?}"
            );
            assert_eq!(
                localization.format(id, &args.as_args()),
                error.to_string(),
                "Display mismatch for {error:?}"
            );
        }
    }

    #[test]
    fn import_job_service_errors_map_to_stable_messages() {
        let localization = Localizer::bootstrap();
        let cases: [(ServiceError, MessageId, &str); 4] = [
            (
                ServiceError::JobMissing,
                MessageId::ErrorJobMissing,
                "This import does not exist any more",
            ),
            (
                ServiceError::JobRunning,
                MessageId::ErrorJobRunning,
                "This import is running already",
            ),
            (
                ServiceError::JobNotStartable,
                MessageId::ErrorJobNotStartable,
                "This import is complete",
            ),
            (
                ServiceError::JobVersion(3),
                MessageId::ErrorJobVersion,
                "This import was stored by another version of the app (format 3)",
            ),
        ];
        for (error, expected_id, expected) in cases {
            let (id, args) = service_error_message(MessageId::ErrorImportNotFinished, &error);
            assert_eq!(id, expected_id, "variant {error:?}");
            assert_eq!(
                localization.format(id, &args.as_args()),
                expected,
                "variant {error:?}"
            );
            assert_eq!(
                localization.format(id, &args.as_args()),
                error.to_string(),
                "Display mismatch for {error:?}"
            );
        }
    }

    /// Assert that each mapped service error produces its registered message
    /// with byte-identical English to the previous `Display` output, and that
    /// the mapped ID replaces the operation fallback as the log identity,
    /// matching the established pattern of the previously mapped variants.
    fn assert_service_errors_map_byte_identical(
        localization: &Localizer,
        cases: &[(ServiceError, MessageId, &str)],
    ) {
        for (error, expected_id, expected) in cases {
            let (id, args) = service_error_message(MessageId::ErrorOpenImage, error);
            assert_eq!(id, *expected_id, "variant {error:?}");
            assert_eq!(
                localization.format(id, &args.as_args()),
                *expected,
                "variant {error:?}"
            );
            // Byte-identical to the previous raw Display output.
            assert_eq!(
                localization.format(id, &args.as_args()),
                error.to_string(),
                "Display mismatch for {error:?}"
            );
        }
    }

    /// Every newly mapped unit service error produces its registered message with byte-identical English to the previous `Display` output.
    #[test]
    fn remaining_unit_service_errors_map_byte_identical() {
        let localization = Localizer::bootstrap();
        let cases: [(ServiceError, MessageId, &str); 17] = [
            (
                ServiceError::StillShared,
                MessageId::ErrorStillShared,
                "The project is still shared",
            ),
            (
                ServiceError::NoCameraJpeg,
                MessageId::ErrorNoCameraJpeg,
                "This photo has no JPEG of the camera",
            ),
            (
                ServiceError::DestinationOnCamera,
                MessageId::ErrorDestinationOnCamera,
                "The destination folder is on a camera or memory card",
            ),
            (
                ServiceError::CameraNotWatchable,
                MessageId::ErrorCameraNotWatchable,
                "Only folders can be watched, not cameras",
            ),
            (
                ServiceError::RelativeDestination,
                MessageId::ErrorRelativeDestination,
                "The destination folder needs a complete path",
            ),
            (
                ServiceError::NestedRule,
                MessageId::ErrorNestedRule,
                "A smart folder cannot be based on another smart folder",
            ),
            (
                ServiceError::NoRepairSource,
                MessageId::ErrorNoRepairSource,
                "There is no other part of the photo that is large enough. Use a smaller size",
            ),
            (
                ServiceError::RepairNotFound,
                MessageId::ErrorRepairNotFound,
                "The repair does not exist anymore",
            ),
            (
                ServiceError::UnknownDenoiseNetwork,
                MessageId::ErrorUnknownDenoiseNetwork,
                "The noise of this photo was removed with a newer version of the app",
            ),
            (
                ServiceError::Cancelled,
                MessageId::ErrorCancelled,
                "Cancelled",
            ),
            (
                ServiceError::NoSubject,
                MessageId::ErrorNoSubject,
                "No subject stands out there. Draw the box closer around it, or use the brush",
            ),
            (
                ServiceError::NoPeople,
                MessageId::ErrorNoPeople,
                "This was not found in the photo. People have to be big enough and visible",
            ),
            (
                ServiceError::NoFaces,
                MessageId::ErrorNoFaces,
                "No faces were found in the photo. They have to be big enough and visible",
            ),
            (
                ServiceError::NoSky,
                MessageId::ErrorNoSky,
                "No sky was found in this photo. Use the brush or a gradient instead",
            ),
            (
                ServiceError::LensProfileLibraryFull,
                MessageId::ErrorLensProfileLibraryFull,
                "The lens profile library reached its file or decoded-size limit",
            ),
            (
                ServiceError::NoLines,
                MessageId::ErrorNoLines,
                "There are not enough clear lines. Draw some along walls or edges",
            ),
            (
                ServiceError::NothingToGroup,
                MessageId::ErrorNothingToGroup,
                "No layers to group",
            ),
        ];
        assert_service_errors_map_byte_identical(&localization, &cases);
    }

    /// Every newly mapped path and named-value service error produces its registered message with byte-identical English and owned value arguments.
    #[test]
    fn remaining_path_and_named_service_errors_map_byte_identical() {
        let localization = Localizer::bootstrap();
        let cases: [(ServiceError, MessageId, &str); 6] = [
            (
                ServiceError::ReimportChanged("/tmp/photo.xmp".into()),
                MessageId::ErrorReimportChanged,
                "The sidecar or catalog state changed after the re-import preview: /tmp/photo.xmp. Preview again",
            ),
            (
                ServiceError::FileOfOtherPhoto("/tmp/other.jpg".into()),
                MessageId::ErrorFileOfOtherPhoto,
                "This file belongs to another photo of the library: /tmp/other.jpg",
            ),
            (
                ServiceError::DifferentFile("/tmp/other.jpg".into()),
                MessageId::ErrorDifferentFile,
                "This is not the same photo, because its content is different: /tmp/other.jpg",
            ),
            (
                ServiceError::DifferentKind("/tmp/photo.jpg".into()),
                MessageId::ErrorDifferentKind,
                "A RAW file and another format cannot replace each other: /tmp/photo.jpg",
            ),
            (
                ServiceError::PresetMissing("Portrait".to_string()),
                MessageId::ErrorPresetMissing,
                "The develop preset \"Portrait\" does not exist any more",
            ),
            (
                ServiceError::CameraAmbiguous("EOS R5".to_string()),
                MessageId::ErrorCameraAmbiguous,
                "Several cameras of this model are connected: EOS R5. Connect only the right one",
            ),
        ];
        assert_service_errors_map_byte_identical(&localization, &cases);
    }

    /// Every newly mapped typed numeric and layer-ID service error produces its registered message with byte-identical English and pre-formatted value arguments.
    #[test]
    fn remaining_typed_service_errors_map_byte_identical() {
        let localization = Localizer::bootstrap();
        let layer = lumenark_core::LayerId(uuid::Uuid::nil());
        let cases: [(ServiceError, MessageId, &str); 4] = [
            (
                ServiceError::NotABrush(2),
                MessageId::ErrorNotABrush,
                "Mask component 2 is not a brush",
            ),
            (
                ServiceError::MaskIndexOutOfBounds(7),
                MessageId::ErrorMaskIndexOutOfBounds,
                "Mask component index 7 out of bounds",
            ),
            (
                ServiceError::LayerNotFound(layer),
                MessageId::ErrorLayerNotFound,
                "Layer not found: LayerId(00000000-0000-0000-0000-000000000000)",
            ),
            (
                ServiceError::NotAGroup(layer),
                MessageId::ErrorNotAGroup,
                "Layer LayerId(00000000-0000-0000-0000-000000000000) is not a group",
            ),
        ];
        assert_service_errors_map_byte_identical(&localization, &cases);
    }

    /// Every newly mapped mixed service error maps its app-owned outer structure with byte-identical English while raw diagnostic payloads stay identified technical details.
    #[test]
    fn remaining_mixed_service_errors_map_byte_identical() {
        let localization = Localizer::bootstrap();
        let cases: [(ServiceError, MessageId, &str); 7] = [
            (
                ServiceError::MergedNotAdded {
                    path: "/tmp/merged.dng".into(),
                    reason: "catalog busy".to_string(),
                },
                MessageId::ErrorMergedNotAdded,
                "The merged photo is saved, but could not be added to the library: catalog busy (/tmp/merged.dng)",
            ),
            (
                ServiceError::JobStore(std::io::Error::other("disk full")),
                MessageId::ErrorJobStore,
                "The progress of the import could not be stored: disk full",
            ),
            (
                ServiceError::JobDamaged("bad json".to_string()),
                MessageId::ErrorJobDamaged,
                "The file of this import is damaged: bad json",
            ),
            (
                ServiceError::Network("onnx runtime".to_string()),
                MessageId::ErrorNetwork,
                "The AI network failed: onnx runtime",
            ),
            (
                ServiceError::LookFile {
                    name: "Filmic".to_string(),
                    problem: "bad look".to_string(),
                },
                MessageId::ErrorLookFile,
                "“Filmic” cannot be used: bad look",
            ),
            (
                ServiceError::LensProfileFile {
                    name: "lens.xml".to_string(),
                    problem: "bad profile".to_string(),
                },
                MessageId::ErrorLensProfileFile,
                "“lens.xml” cannot be used as a lens profile: bad profile",
            ),
            (
                ServiceError::InvalidParameter("exposure out of range".to_string()),
                MessageId::ErrorInvalidParameter,
                "Invalid parameter: exposure out of range",
            ),
        ];
        assert_service_errors_map_byte_identical(&localization, &cases);

        // Camera(mtp_rs::Error) cannot be constructed in the app crate because
        // mtp_rs is not an app dependency; its arm maps the app-owned outer
        // wrapper with the inner Display as technical details, the same shape
        // as the tested JobStore arm. Verify the message composition directly.
        let args = owned_text_argument(TECHNICAL_DETAILS, "device timeout");
        assert_eq!(
            localization.format(MessageId::ErrorCameraReported, &args.as_args()),
            "The camera reported an error: device timeout"
        );
    }

    /// Assert that TemplateFileKind cases map through the app boundary with
    /// byte-identical English to the previous Display output.
    fn assert_template_file_kind_cases_byte_identical(
        localization: &Localizer,
        cases: &[(ServiceError, &str)],
    ) {
        for (error, expected) in cases {
            let (id, args) = service_error_message(MessageId::ErrorOpenImage, error);
            assert_eq!(id, MessageId::ErrorTemplateFile, "variant {error:?}");
            let formatted = localization.format(id, &args.as_args());
            assert_eq!(formatted, *expected, "variant {error:?}");
            // Byte-identical to the Display output.
            assert_eq!(
                formatted,
                error.to_string(),
                "Display mismatch for {error:?}"
            );
        }
    }

    /// Build the direct file_error TemplateFileKind test cases (no problem()
    /// prefix).
    fn template_file_kind_direct_cases() -> Vec<(ServiceError, &'static str)> {
        vec![
            (
                ServiceError::TemplateFile(TemplateFileKind::NoTemplatesToExport),
                "The template file cannot be used: there are no templates to export",
            ),
            (
                ServiceError::TemplateFile(TemplateFileKind::ExportSerialization {
                    error: "serde error".to_string(),
                }),
                "The template file cannot be used: serde error",
            ),
            (
                ServiceError::TemplateFile(TemplateFileKind::ImportJsonParse {
                    error: "json parse error".to_string(),
                }),
                "The template file cannot be used: json parse error",
            ),
            (
                ServiceError::TemplateFile(TemplateFileKind::ImportDeserialization {
                    error: "deserialization error".to_string(),
                }),
                "The template file cannot be used: deserialization error",
            ),
            (
                ServiceError::TemplateFile(TemplateFileKind::NotJsonObject),
                "The template file cannot be used: the file is not a JSON object",
            ),
            (
                ServiceError::TemplateFile(TemplateFileKind::NoValidFormat),
                "The template file cannot be used: the file has no valid format",
            ),
            (
                ServiceError::TemplateFile(TemplateFileKind::WrongFileKind),
                "The template file cannot be used: it is another kind of file",
            ),
            (
                ServiceError::TemplateFile(TemplateFileKind::NoValidVersion),
                "The template file cannot be used: the file has no valid version",
            ),
            (
                ServiceError::TemplateFile(TemplateFileKind::UnsupportedVersion {
                    version: 2,
                    expected: 1,
                }),
                "The template file cannot be used: unsupported layer-template file version 2; expected 1",
            ),
            (
                ServiceError::TemplateFile(TemplateFileKind::NoTemplateArray),
                "The template file cannot be used: the file has no template array",
            ),
            (
                ServiceError::TemplateFile(TemplateFileKind::NoTemplates),
                "The template file cannot be used: the file contains no templates",
            ),
            (
                ServiceError::TemplateFile(TemplateFileKind::TemplateNotObject { index: 3 }),
                "The template file cannot be used: template 3 is not a JSON object",
            ),
            (
                ServiceError::TemplateFile(TemplateFileKind::TemplateUnknownFields { index: 5 }),
                "The template file cannot be used: template 5 has unknown or missing fields",
            ),
        ]
    }

    /// Build the problem()-wrapped TemplateFileKind test cases (non-mask).
    fn template_file_kind_problem_cases() -> Vec<(ServiceError, &'static str)> {
        vec![
            (
                ServiceError::TemplateFile(TemplateFileKind::NameEmptyOrWhitespace {
                    index: 0,
                    name: "Test".to_string(),
                }),
                "The template file cannot be used: template 0 \"Test\": the name is empty or has surrounding whitespace",
            ),
            (
                ServiceError::TemplateFile(TemplateFileKind::SourceSizeInvalid {
                    index: 1,
                    name: "My Template".to_string(),
                }),
                "The template file cannot be used: template 1 \"My Template\": the source size must be finite and positive",
            ),
            (
                ServiceError::TemplateFile(TemplateFileKind::EditGraphParse {
                    index: 0,
                    name: "Test".to_string(),
                    error: "core error text".to_string(),
                }),
                "The template file cannot be used: template 0 \"Test\": core error text",
            ),
            (
                ServiceError::TemplateFile(TemplateFileKind::SettingsOutsideLayers {
                    index: 0,
                    name: "Test".to_string(),
                }),
                "The template file cannot be used: template 0 \"Test\": the edit graph contains settings outside the layer stack",
            ),
            (
                ServiceError::TemplateFile(TemplateFileKind::NoLayers {
                    index: 0,
                    name: "Test".to_string(),
                }),
                "The template file cannot be used: template 0 \"Test\": the template contains no layers",
            ),
            (
                ServiceError::TemplateFile(TemplateFileKind::LayerCountMismatch {
                    index: 0,
                    name: "Test".to_string(),
                }),
                "The template file cannot be used: template 0 \"Test\": the layer count does not match its edit graph",
            ),
            (
                ServiceError::TemplateFile(TemplateFileKind::EditGraphValidation {
                    index: 0,
                    name: "Test".to_string(),
                    error: "Invalid parameter: bad value".to_string(),
                }),
                "The template file cannot be used: template 0 \"Test\": Invalid parameter: bad value",
            ),
        ]
    }

    /// Build the mask image TemplateFileKind test cases.
    fn template_file_kind_mask_cases() -> Vec<(ServiceError, &'static str)> {
        use lumenark_services::MaskImageProblem;
        let mask_case = |problem: MaskImageProblem, expected: &'static str| {
            (
                ServiceError::TemplateFile(TemplateFileKind::MaskImage {
                    index: 2,
                    name: "Test".to_string(),
                    problem,
                }),
                expected,
            )
        };
        vec![
            mask_case(
                MaskImageProblem::NoImage,
                "The template file cannot be used: template 2 \"Test\": a subject mask has no image",
            ),
            mask_case(
                MaskImageProblem::NotAnObject,
                "The template file cannot be used: template 2 \"Test\": a subject mask image is not an object",
            ),
            mask_case(
                MaskImageProblem::NoValidWidth,
                "The template file cannot be used: template 2 \"Test\": a subject mask has no valid width",
            ),
            mask_case(
                MaskImageProblem::NoValidHeight,
                "The template file cannot be used: template 2 \"Test\": a subject mask has no valid height",
            ),
            mask_case(
                MaskImageProblem::InvalidDimensions {
                    width: 100,
                    height: 200,
                },
                "The template file cannot be used: template 2 \"Test\": invalid subject mask dimensions 100×200",
            ),
            mask_case(
                MaskImageProblem::NoValidRuns,
                "The template file cannot be used: template 2 \"Test\": a subject mask has no valid runs",
            ),
            mask_case(
                MaskImageProblem::IncompleteRun,
                "The template file cannot be used: template 2 \"Test\": a subject mask has an incomplete run",
            ),
            mask_case(
                MaskImageProblem::InvalidValue,
                "The template file cannot be used: template 2 \"Test\": a subject mask has an invalid value",
            ),
            mask_case(
                MaskImageProblem::InvalidRunLength,
                "The template file cannot be used: template 2 \"Test\": a subject mask has an invalid run length",
            ),
            mask_case(
                MaskImageProblem::TooLarge,
                "The template file cannot be used: template 2 \"Test\": a subject mask is too large",
            ),
            mask_case(
                MaskImageProblem::RunsDontMatchDimensions,
                "The template file cannot be used: template 2 \"Test\": a subject mask's runs do not match its dimensions",
            ),
            mask_case(
                MaskImageProblem::ExpandedMasksTooLarge,
                "The template file cannot be used: template 2 \"Test\": the expanded masks are too large",
            ),
            mask_case(
                MaskImageProblem::ExpandedMasksExceedLimit,
                "The template file cannot be used: template 2 \"Test\": the expanded subject masks exceed 64 MiB",
            ),
        ]
    }

    /// Direct file_error TemplateFileKind variants (no problem() prefix) map
    /// through the app boundary with byte-identical English.
    #[test]
    fn template_file_kind_direct_messages_are_byte_identical() {
        let localization = Localizer::bootstrap();
        assert_template_file_kind_cases_byte_identical(
            &localization,
            &template_file_kind_direct_cases(),
        );
    }

    /// problem()-wrapped TemplateFileKind variants (with the
    /// `template {index} {name:?}: ` prefix) map through the app boundary with
    /// byte-identical English.
    #[test]
    fn template_file_kind_problem_messages_are_byte_identical() {
        let localization = Localizer::bootstrap();
        assert_template_file_kind_cases_byte_identical(
            &localization,
            &template_file_kind_problem_cases(),
        );
    }

    /// Mask image TemplateFileKind sub-problems map through the app boundary
    /// with byte-identical English via a nested `{ $mask-kind -> ... }` Fluent
    /// select inside the `[mask-image]` branch.
    #[test]
    fn template_file_kind_mask_messages_are_byte_identical() {
        let localization = Localizer::bootstrap();
        assert_template_file_kind_cases_byte_identical(
            &localization,
            &template_file_kind_mask_cases(),
        );
    }

    /// Deferred variants keep the operation wrapper with the raw Display as
    /// technical details: the transparent wrappers and variants that still
    /// keep the raw fallback — those whose target domain mappers do not exist
    /// yet, those whose display paths bypass the mapper, and those without a
    /// mapper-routed UI display path (UI-only filter). MergeError,
    /// CatalogError, CoreError through Template, and PeopleError are now
    /// partially or fully mapped through their delegation arms (see the
    /// domain error tests); the cases below are the ones that still keep the
    /// raw fallback. None of them is claimed as mapped; their raw Display and
    /// log output stay byte-identical.
    #[test]
    fn deferred_service_error_wrappers_keep_raw_fallback() {
        let localization = Localizer::bootstrap();
        let cases: [ServiceError; 20] = [
            ServiceError::Image(lumenark_image::ImageError::HdrFormat),
            ServiceError::Catalog(CatalogError::InUse),
            ServiceError::Io(std::io::Error::other("disk failure")),
            ServiceError::Print(lumenark_services::PrintError::NoPrinters),
            ServiceError::Chart(lumenark_image::ChartProblem::NotFound),
            ServiceError::Template(lumenark_core::CoreError::InvalidComment(
                "bad comment".into(),
            )),
            // Variants without a mapper-routed UI display path stay raw and
            // untranslated (UI-only filter, 2026-12-29): their display sites
            // use fixed-ID wrappers, legacy raw statuses, report-string
            // flattening, or log-only paths, so service_error_message must
            // keep the raw fallback for them.
            ServiceError::NoPlayer("/tmp/video.mp4".into()),
            ServiceError::Profile("it is another kind of file".to_string()),
            ServiceError::Theme("bad theme".to_string()),
            ServiceError::PrintPdf("PNG decode: bad".to_string()),
            ServiceError::CommentNotFound("c-1".to_string()),
            ServiceError::CommentConflict("c-1".to_string()),
            ServiceError::Plugin(lumenark_services::PluginError::NotAPlugin),
            // Flattened into import-job problem strings or per-file failure
            // reasons before any mapper-routed display (recorded.rs),
            // caught into sidecar report.unread, or flattened into export
            // report.failed strings (batch.rs).
            ServiceError::CameraNotRecorded,
            ServiceError::CameraPhotosMissing("EOS R5".to_string()),
            ServiceError::NothingToReplace("/tmp/gone.jpg".into()),
            ServiceError::UnreadSidecar("/tmp/photo.xmp".into()),
            ServiceError::TooLargeToEnlarge {
                width: 8000,
                height: 6000,
            },
            ServiceError::CannotExportDngFromNonRaw("/tmp/photo.jpg".into()),
            // Constructed only in the MCP frontend's encoded PreviewJob::run
            // (services preview.rs), which the MCP render mapper handles; the
            // desktop app never runs that job, so no mapper-routed app UI
            // display path exists.
            ServiceError::PreviewTooLarge {
                actual: 5_000_000,
                limit: 4_194_304,
            },
        ];
        for error in cases {
            let (id, args) = service_error_message(MessageId::ErrorOpenImage, &error);
            assert_eq!(id, MessageId::ErrorOpenImage, "variant {error:?}");
            assert_eq!(
                localization.format(id, &args.as_args()),
                format!("Failed to open image: {}", error),
                "variant {error:?}"
            );
        }
        // Xmp(XmpError) shares the same single fallback arm, but its payload
        // type is not re-exported to the app crate, so it cannot be
        // constructed in app tests; error-inventory.md records it as excluded
        // (all variants flattened or log-only before display). PeopleError is
        // now re-exported by lumenark-services and mapped through the
        // ServiceError::People delegation (see the people error tests).
    }

    /// Newly mapped mixed and multi-argument variants keep owned arguments so
    /// a cached status re-renders from its stable source after a language
    /// change, with raw payloads preserved verbatim.
    #[test]
    fn newly_mapped_mixed_variants_keep_owned_args() {
        let localization = Localizer::bootstrap();

        // A multi-argument mixed variant re-renders from owned args.
        let error = ServiceError::MergedNotAdded {
            path: "/tmp/merged.dng".into(),
            reason: "catalog busy".to_string(),
        };
        let (id, args) = service_error_message(MessageId::ErrorOpenImage, &error);
        assert_eq!(id, MessageId::ErrorMergedNotAdded);
        let mut status = StatusMessage::localized(&localization, id, &args.as_args(), true);
        assert_eq!(
            status.text(),
            "The merged photo is saved, but could not be added to the library: catalog busy (/tmp/merged.dng)"
        );
        status.reload(&localization);
        assert_eq!(
            status.text(),
            "The merged photo is saved, but could not be added to the library: catalog busy (/tmp/merged.dng)"
        );

        // A mixed variant keeps its raw payload and named value as owned args.
        let error = ServiceError::LookFile {
            name: "Filmic".to_string(),
            problem: "bad look".to_string(),
        };
        let (id, args) = service_error_message(MessageId::ErrorOpenImage, &error);
        assert_eq!(id, MessageId::ErrorLookFile);
        let mut status = StatusMessage::localized(&localization, id, &args.as_args(), true);
        assert_eq!(status.text(), "“Filmic” cannot be used: bad look");
        status.reload(&localization);
        assert_eq!(status.text(), "“Filmic” cannot be used: bad look");

        // A raw-payload variant keeps the payload verbatim as owned args.
        let error = ServiceError::Network("onnx runtime".to_string());
        let (id, args) = service_error_message(MessageId::ErrorOpenImage, &error);
        assert_eq!(id, MessageId::ErrorNetwork);
        let mut status = StatusMessage::localized(&localization, id, &args.as_args(), true);
        assert_eq!(status.text(), "The AI network failed: onnx runtime");
        status.reload(&localization);
        assert_eq!(status.text(), "The AI network failed: onnx runtime");
    }

    /// Newly mapped variants keep their typed/raw arguments as owned values so
    /// a cached status re-renders after a language change, and unmapped
    /// variants still fall through to the operation wrapper with raw details.
    #[test]
    fn newly_mapped_service_errors_keep_owned_args_and_raw_fallback() {
        let localization = Localizer::bootstrap();

        // A mapped variant with a path argument produces owned, re-renderable args.
        let error = ServiceError::BackupMissing("/tmp/backup.lumcat".into());
        let (id, args) = service_error_message(MessageId::ErrorOpenImage, &error);
        assert_eq!(id, MessageId::ErrorBackupMissing);
        let status = StatusMessage::localized(&localization, id, &args.as_args(), true);
        assert_eq!(status.text(), "The backup disappeared: /tmp/backup.lumcat");
        // Re-rendering from the owned source produces the same text.
        let mut status = status;
        status.reload(&localization);
        assert_eq!(status.text(), "The backup disappeared: /tmp/backup.lumcat");

        // A mapped variant with a raw camera-name argument keeps it as a named value.
        let error = ServiceError::CameraMissing("EOS R5".to_string());
        let (id, args) = service_error_message(MessageId::ErrorImportNotFinished, &error);
        assert_eq!(id, MessageId::ErrorCameraMissing);
        assert_eq!(
            localization.format(id, &args.as_args()),
            "This camera is not connected: EOS R5. Connect it and turn it on, then continue"
        );

        // A mapped variant with a numeric payload renders it as a plain value.
        let error = ServiceError::JobVersion(7);
        let (id, args) = service_error_message(MessageId::ErrorImportNotFinished, &error);
        assert_eq!(id, MessageId::ErrorJobVersion);
        assert_eq!(
            localization.format(id, &args.as_args()),
            "This import was stored by another version of the app (format 7)"
        );

        // A deferred variant still falls through to the operation wrapper.
        // Template(CoreError) remains deferred for the domain-mapper PR.
        let unmapped = ServiceError::Template(lumenark_core::CoreError::InvalidComment(
            "bad comment".into(),
        ));
        let (id, args) = service_error_message(MessageId::ErrorOpenImage, &unmapped);
        assert_eq!(id, MessageId::ErrorOpenImage);
        assert_eq!(
            localization.format(id, &args.as_args()),
            format!("Failed to open image: {}", unmapped)
        );

        // A transparent wrapper (Image) is not pretended to be mapped; it
        // falls through to the operation wrapper with raw technical details.
        let image_error = ServiceError::Image(lumenark_image::ImageError::HdrFormat);
        let (id, args) = service_error_message(MessageId::ErrorOpenImage, &image_error);
        assert_eq!(id, MessageId::ErrorOpenImage);
        assert_eq!(
            localization.format(id, &args.as_args()),
            format!("Failed to open image: {}", image_error)
        );
    }

    #[test]
    fn ai_capability_labels_and_errors_cover_every_variant() {
        let localization = Localizer::bootstrap();
        for capability in lumenark_ai::AiCapability::ALL {
            let args = MessageArgs::new().with("capability", capability.display_key());
            assert_eq!(
                localization.format(MessageId::AiCapabilityName, &args),
                capability.name()
            );
            let no_provider = AiError::NoProvider(capability);
            assert_eq!(
                ai_error_text(&localization, &no_provider),
                no_provider.to_string()
            );
            let unsupported = AiError::UnsupportedCapability("provider-id".into(), capability);
            assert_eq!(
                ai_error_text(&localization, &unsupported),
                unsupported.to_string()
            );
        }
    }

    #[test]
    fn ai_errors_and_problem_origins_keep_exact_english_and_raw_details() {
        let localization = Localizer::bootstrap();
        for (error, expected) in [
            (AiError::NotConfigured("raw config".into()), "raw config"),
            (
                AiError::Configuration(AiConfigError::EnterAddress),
                "Enter the address first",
            ),
            (
                AiError::Configuration(AiConfigError::InvalidAddress),
                "This is not an address",
            ),
            (
                AiError::Configuration(AiConfigError::InvalidEndpoint("bad".into())),
                "bad is not an address",
            ),
            (
                AiError::Configuration(AiConfigError::EnterModel),
                "Enter the name of a model that can see photos",
            ),
            (
                AiError::Configuration(AiConfigError::InvalidModel),
                "This is not the name of a model",
            ),
            (
                AiError::Configuration(AiConfigError::EnterApiKey),
                "Enter your API key first",
            ),
            (
                AiError::Configuration(AiConfigError::InsecureApiKeyAddress),
                "The address must start with https://, because others could read the API key otherwise",
            ),
            (
                AiError::Configuration(AiConfigError::InvalidApiKeyCharacters),
                "The API key contains invalid characters",
            ),
            (
                AiError::Configuration(AiConfigError::ProviderNotSetUp("p".into())),
                "The provider p is not set up",
            ),
            (
                AiError::Keychain(AiKeychainError::Missing),
                "The API key is not on this computer. Enter it again in the settings",
            ),
            (
                AiError::Keychain(AiKeychainError::LockedOrUnavailable),
                "The keychain of this computer is locked or not available",
            ),
            (
                AiError::Keychain(AiKeychainError::NotWorking),
                "The keychain of this computer does not work",
            ),
            (
                AiError::Keychain(AiKeychainError::Other("raw keychain".into())),
                "raw keychain",
            ),
            (AiError::Provider("raw provider".into()), "raw provider"),
            (AiError::NoKeywords, "The answer has no keywords"),
            (AiError::NoPhoto, "There is no photo"),
            (AiError::Unusable("raw unusable".into()), "raw unusable"),
            (AiError::Cancelled, "operation cancelled"),
            (AiError::HealthCheck("raw health".into()), "raw health"),
        ] {
            assert_eq!(ai_error_text(&localization, &error), expected, "{error:?}");
            assert_eq!(ai_error_text(&localization, &error), error.to_string());
        }

        let locked = AiProblem::Keychain(AiKeychainError::LockedOrUnavailable);
        assert_eq!(
            ai_problem_text(&localization, &locked),
            "The keychain of this computer is locked or not available"
        );
        let removal = AiProblem::KeychainRemoval(AiKeychainError::LockedOrUnavailable);
        assert_eq!(
            ai_problem_text(&localization, &removal),
            "The API key could not be deleted from the keychain: The keychain of this computer is locked or not available"
        );
        let task_removal = AiProblem::TaskKeychainRemoval("raw OS".into());
        assert_eq!(
            ai_problem_text(&localization, &task_removal),
            "The API key could not be deleted from the keychain: raw OS"
        );
        let task = AiProblem::Task("raw task".into());
        assert_eq!(ai_problem_text(&localization, &task), "raw task");
    }

    fn assert_unique_complete_args(id: MessageId, args: &OwnedMessageArgs) {
        let args = args.as_args();
        let names: Vec<_> = args.names().collect();
        let unique: std::collections::HashSet<_> = names.iter().copied().collect();
        assert_eq!(
            names.len(),
            unique.len(),
            "duplicate arguments for {id:?}: {names:?}"
        );
        let expected: std::collections::HashSet<_> = id.argument_names().iter().copied().collect();
        assert_eq!(unique, expected, "argument mismatch for {id:?}");
    }

    #[test]
    fn ai_health_descriptors_keep_exact_english_and_raw_fallbacks() {
        let localization = Localizer::bootstrap();
        for (works, display, expected) in [
            (
                true,
                ProviderHealthDisplay::Ready {
                    model: "model".into(),
                },
                "✔ Ready to use the model model",
            ),
            (
                false,
                ProviderHealthDisplay::ReachableButModelUnknown {
                    provider: "provider".into(),
                    model: "model".into(),
                },
                "provider can be reached, but does not say if it has model",
            ),
            (
                false,
                ProviderHealthDisplay::ModelMissing {
                    provider: "provider".into(),
                    model: "model".into(),
                },
                "provider does not have the model model",
            ),
            (
                false,
                ProviderHealthDisplay::ModelCannotSeePhotos {
                    model: "model".into(),
                },
                "The model model cannot see photos",
            ),
            (
                false,
                ProviderHealthDisplay::OllamaStatus {
                    status: "503".into(),
                },
                "Ollama returned status 503",
            ),
            (
                true,
                ProviderHealthDisplay::OllamaModelMissing {
                    model: "model".into(),
                    installed: None,
                },
                "✔ Ollama does not have the model model. Install it with: ollama pull model\nInstalled models: none",
            ),
            (
                false,
                ProviderHealthDisplay::OllamaModelMissing {
                    model: "model".into(),
                    installed: Some("one, two".into()),
                },
                "Ollama does not have the model model. Install it with: ollama pull model\nInstalled models: one, two",
            ),
            (
                true,
                ProviderHealthDisplay::Raw("raw health".into()),
                "✔ raw health",
            ),
            (
                false,
                ProviderHealthDisplay::Raw("raw health".into()),
                "raw health",
            ),
        ] {
            let (id, args) = ai_health_message(works, &display);
            assert_unique_complete_args(id, &args);
            assert_eq!(ai_health_text(&localization, works, &display), expected);
            let legacy = display.to_string();
            let expected_legacy = if works {
                format!("✔ {legacy}")
            } else {
                legacy
            };
            assert_eq!(
                ai_health_text(&localization, works, &display),
                expected_legacy
            );
        }
    }

    fn assert_ai_operation_cases(cases: impl IntoIterator<Item = (AiOperationError, bool)>) {
        let localization = Localizer::bootstrap();
        for (operation, affects_all) in cases {
            let (id, args) = ai_operation_error_message(&operation);
            assert_unique_complete_args(id, &args);
            let error = AiError::Operation(operation);
            assert_eq!(error.affects_all(), affects_all, "{error:?}");
            assert_eq!(
                ai_error_text(&localization, &error),
                error.to_string(),
                "{error:?}"
            );
        }
    }

    #[test]
    fn ai_hosted_operation_descriptors_keep_exact_english_details_and_cancellation() {
        assert_ai_operation_cases([
            (AiOperationError::Timeout { server: "s".into() }, true),
            (AiOperationError::Unreachable { server: "s".into() }, true),
            (AiOperationError::TooMuchData { server: "s".into() }, false),
            (
                AiOperationError::NoUsableAnswer {
                    provider: "p".into(),
                },
                false,
            ),
            (
                AiOperationError::Declined {
                    provider: "p".into(),
                },
                false,
            ),
            (
                AiOperationError::KeyRequired {
                    provider: "p".into(),
                },
                true,
            ),
            (
                AiOperationError::KeyRejected {
                    provider: "p".into(),
                },
                true,
            ),
            (
                AiOperationError::NoCredit {
                    provider: "p".into(),
                    detail: None,
                },
                true,
            ),
            (
                AiOperationError::NoCredit {
                    provider: "p".into(),
                    detail: Some("raw detail".into()),
                },
                true,
            ),
            (
                AiOperationError::NotAllowed {
                    provider: "p".into(),
                    detail: Some("raw detail".into()),
                },
                true,
            ),
            (
                AiOperationError::ModelOrAddressWrong {
                    provider: "p".into(),
                    model: "m".into(),
                    detail: None,
                },
                true,
            ),
            (
                AiOperationError::ModelOrAddressWrong {
                    provider: "p".into(),
                    model: "m".into(),
                    detail: Some("raw detail".into()),
                },
                true,
            ),
            (
                AiOperationError::TooManyRequests {
                    provider: "p".into(),
                    detail: Some("raw detail".into()),
                },
                true,
            ),
            (
                AiOperationError::Moved {
                    provider: "p".into(),
                },
                true,
            ),
            (
                AiOperationError::ServerProblem {
                    provider: "p".into(),
                    status: "500".into(),
                    detail: None,
                },
                true,
            ),
            (
                AiOperationError::ServerProblem {
                    provider: "p".into(),
                    status: "500".into(),
                    detail: Some("raw detail".into()),
                },
                true,
            ),
            (
                AiOperationError::RejectedPhoto {
                    provider: "p".into(),
                    status: "400".into(),
                    detail: Some("raw detail".into()),
                },
                false,
            ),
        ]);
        let localization = Localizer::bootstrap();
        let error = AiError::Operation(AiOperationError::NoCredit {
            provider: "p".into(),
            detail: Some("raw detail".into()),
        });
        assert_eq!(
            ai_error_text(&localization, &error),
            "Your account at p has no credit: raw detail"
        );

        let problem = AiProblem::Ai(error);
        let (id, args) = ai_problem_message(&problem);
        assert_unique_complete_args(id, &args);
        let inner = ai_problem_status(&localization, &problem);
        let mut outer = StatusMessage::localized_with_problem(
            &localization,
            MessageId::AiKeywordsProviderError,
            &MessageArgs::new(),
            Some(inner),
            false,
        );
        let expected = "Keywords cannot be suggested: Your account at p has no credit: raw detail";
        assert_eq!(outer.text(), expected);
        outer.reload(&localization);
        assert_eq!(outer.text(), expected);
    }

    #[test]
    fn ai_ollama_operation_descriptors_keep_exact_english_and_cancellation() {
        assert_ai_operation_cases([
            (
                AiOperationError::OllamaHealthUnreachable {
                    endpoint: "e".into(),
                },
                true,
            ),
            (
                AiOperationError::OllamaHealthInvalidResponse {
                    details: "raw".into(),
                },
                true,
            ),
            (
                AiOperationError::OllamaGenerateUnreachable {
                    endpoint: "e".into(),
                    details: "raw".into(),
                },
                true,
            ),
            (
                AiOperationError::OllamaModelMissing {
                    status: "404".into(),
                    details: "raw".into(),
                },
                true,
            ),
            (
                AiOperationError::OllamaProviderStatus {
                    status: "500".into(),
                    details: "raw".into(),
                },
                false,
            ),
            (
                AiOperationError::OllamaInvalidJson {
                    details: "raw".into(),
                },
                false,
            ),
        ]);
    }

    #[test]
    fn custom_metadata_errors_use_structure_and_keep_raw_fallbacks() {
        let localization = Localizer::bootstrap();
        let cases = [
            (
                ServiceError::Catalog(CatalogError::CustomFieldNotFound("field-id".into())),
                MessageId::ErrorCustomFieldNotFound,
                "Custom field not found in catalog: field-id",
            ),
            (
                ServiceError::Catalog(CatalogError::CustomFieldInUse("field-id".into())),
                MessageId::ErrorCustomFieldInUse,
                "Custom field is still used by values or templates: field-id",
            ),
            (
                ServiceError::Catalog(CatalogError::CustomTemplateNotFound("template-id".into())),
                MessageId::ErrorCustomTemplateNotFound,
                "Custom metadata template not found in catalog: template-id",
            ),
            (
                ServiceError::Catalog(CatalogError::CustomMetadataNameExists("Client".into())),
                MessageId::ErrorCustomMetadataNameExists,
                "The custom metadata name Client is already used here",
            ),
            (
                ServiceError::Catalog(CatalogError::InvalidCustomMetadata(
                    "a custom name cannot exceed 128 characters".into(),
                )),
                MessageId::ErrorCustomMetadataInvalid,
                "Invalid custom metadata: a custom name cannot exceed 128 characters",
            ),
            (
                ServiceError::StillShared,
                MessageId::ErrorCustomMetadataRaw,
                "The project is still shared",
            ),
        ];
        for (error, expected_id, expected) in cases {
            let (id, args) = custom_metadata_error_message(&error);
            assert_eq!(id, expected_id);
            assert_eq!(localization.format(id, &args.as_args()), expected);
        }
    }

    /// Every included ImageError variant maps through the ServiceError::Image
    /// delegation to its registered message with byte-identical English to the
    /// previous Display output, typed/raw arguments, and the stable message ID
    /// as the log identity. Raw is mapped in image_error_message for the
    /// follow-up Merge PR but ServiceError::Image keeps the raw fallback for it.
    #[test]
    fn image_errors_map_to_stable_messages_through_service_image() {
        let localization = Localizer::bootstrap();
        let cases: [(ServiceError, MessageId, &str); 7] = [
            (
                ServiceError::Image(lumenark_image::ImageError::Decode {
                    path: "/tmp/photo.jpg".into(),
                    source: image::ImageError::IoError(std::io::Error::other("disk")),
                }),
                MessageId::ErrorImageDecode,
                "Failed to decode image at /tmp/photo.jpg: disk",
            ),
            (
                ServiceError::Image(lumenark_image::ImageError::Heif {
                    path: "/tmp/photo.heic".into(),
                    source: lumenark_heif::HeifError::Decoder("bad heif".to_string()),
                }),
                MessageId::ErrorImageHeif,
                "Failed to open /tmp/photo.heic: the photo cannot be decoded: bad heif",
            ),
            (
                ServiceError::Image(lumenark_image::ImageError::Codec {
                    path: "/tmp/photo.jxl".into(),
                    format: lumenark_core::ImageFormat::Jxl,
                    operation: lumenark_core::CodecOperation::Open,
                    message: "jxl decode failed".to_string(),
                }),
                MessageId::ErrorImageCodec,
                "Failed to open jxl at /tmp/photo.jxl: jxl decode failed",
            ),
            (
                ServiceError::Image(lumenark_image::ImageError::UnsupportedFormat(
                    "xyz".to_string(),
                )),
                MessageId::ErrorImageUnsupportedFormat,
                "Unsupported image format: xyz",
            ),
            (
                ServiceError::Image(lumenark_image::ImageError::LensCorrection),
                MessageId::ErrorImageLensCorrection,
                "Lens correction is outside the supported numeric range",
            ),
            (
                ServiceError::Image(lumenark_image::ImageError::Io(std::io::Error::other(
                    "disk failure",
                ))),
                MessageId::ErrorImageIo,
                "IO error: disk failure",
            ),
            (
                ServiceError::Image(lumenark_image::ImageError::InvalidDimensions {
                    width: 0,
                    height: 4000,
                }),
                MessageId::ErrorImageInvalidDimensions,
                "Invalid image dimensions: 0x4000",
            ),
        ];
        for (error, expected_id, expected) in cases {
            let (id, args) = service_error_message(MessageId::ErrorOpenImage, &error);
            assert_eq!(id, expected_id, "variant {error:?}");
            assert_eq!(
                localization.format(id, &args.as_args()),
                expected,
                "variant {error:?}"
            );
            // Byte-identical to the previous raw Display output.
            assert_eq!(
                localization.format(id, &args.as_args()),
                error.to_string(),
                "Display mismatch for {error:?}"
            );
        }
    }

    /// The Raw variant is mapped in image_error_message and displayed through
    /// the ServiceError::Merge delegation (MergeError::Image first-phase at
    /// merge_window.rs:213), but ServiceError::Image does not display Raw
    /// directly today: the ServiceError::Image delegation keeps the raw
    /// fallback for Raw with byte-identical Display. This test pins that
    /// limitation explicitly.
    #[test]
    fn image_raw_keeps_raw_fallback_through_service_image() {
        let localization = Localizer::bootstrap();
        let error = ServiceError::Image(lumenark_image::ImageError::Raw {
            path: "/tmp/photo.cr3".into(),
            message: "The decoder failed".to_string(),
        });
        let (id, args) = service_error_message(MessageId::ErrorOpenImage, &error);
        // ServiceError::Image does not map Raw today; it keeps the operation
        // wrapper with raw technical details. Raw renders localized through
        // the ServiceError::Merge delegation (MergeError::Image) instead.
        assert_eq!(id, MessageId::ErrorOpenImage);
        assert_eq!(
            localization.format(id, &args.as_args()),
            format!("Failed to open image: {}", error),
        );
        // The image_error_message mapper itself does produce the mapped message
        // for Raw, which the ServiceError::Merge delegation renders.
        let mapped = image_error_message(&lumenark_image::ImageError::Raw {
            path: "/tmp/photo.cr3".into(),
            message: "The decoder failed".to_string(),
        });
        assert!(mapped.is_some());
        let (map_id, map_args) = mapped.unwrap();
        assert_eq!(map_id, MessageId::ErrorImageRaw);
        assert_eq!(
            localization.format(map_id, &map_args.as_args()),
            "Failed to read RAW file /tmp/photo.cr3: The decoder failed",
        );
    }

    /// Excluded ImageError variants keep the raw fallback with byte-identical
    /// Display through the ServiceError::Image delegation. MissingCodec is
    /// explicitly tested for deduplication: dedicated codec guidance already
    /// exists in localization/codec.rs and must not be duplicated here.
    #[test]
    fn excluded_image_errors_keep_raw_fallback() {
        let localization = Localizer::bootstrap();
        let cases: [ServiceError; 14] = [
            // MissingCodec: dedicated codec guidance exists in
            // localization/codec.rs (missing_codec_hint); do not duplicate.
            ServiceError::Image(lumenark_image::ImageError::MissingCodec {
                path: "/tmp/photo.heic".into(),
                source: lumenark_core::MissingCodec {
                    format: lumenark_core::ImageFormat::Heic,
                    operation: lumenark_core::CodecOperation::Open,
                    provider: "libheif".to_string(),
                    hint: "Install the HEIC codec".to_string(),
                    kind: lumenark_core::MissingCodecKind::HeicDecode,
                },
            }),
            ServiceError::Image(lumenark_image::ImageError::Encode {
                path: "/tmp/out.jpg".into(),
                source: image::ImageError::IoError(std::io::Error::other("encode failed")),
            }),
            ServiceError::Image(lumenark_image::ImageError::EncodeMemory {
                source: image::ImageError::IoError(std::io::Error::other("encode failed")),
            }),
            ServiceError::Image(lumenark_image::ImageError::Video("/tmp/video.mp4".into())),
            ServiceError::Image(lumenark_image::ImageError::CmykFormat(
                lumenark_core::ImageFormat::Jpeg,
            )),
            ServiceError::Image(lumenark_image::ImageError::HdrFormat),
            ServiceError::Image(lumenark_image::ImageError::UnsupportedEdit(
                "unknown edit".to_string(),
            )),
            ServiceError::Image(lumenark_image::ImageError::Profile {
                path: "/tmp/profile.icc".into(),
                message: "bad profile".to_string(),
            }),
            ServiceError::Image(lumenark_image::ImageError::LensDatabase(
                "db error".to_string(),
            )),
            ServiceError::Image(lumenark_image::ImageError::Text("wm error".to_string())),
            ServiceError::Image(lumenark_image::ImageError::Effect {
                name: "blur".to_string(),
                message: "effect error".to_string(),
            }),
            ServiceError::Image(lumenark_image::ImageError::LookFile {
                name: "Filmic".to_string(),
                message: "look error".to_string(),
            }),
            ServiceError::Image(lumenark_image::ImageError::UnrenderableRepair { index: 3 }),
            ServiceError::Image(lumenark_image::ImageError::Gpu("gpu error".to_string())),
        ];
        for error in cases {
            let (id, args) = service_error_message(MessageId::ErrorOpenImage, &error);
            assert_eq!(id, MessageId::ErrorOpenImage, "variant {error:?}");
            assert_eq!(
                localization.format(id, &args.as_args()),
                format!("Failed to open image: {}", error),
                "variant {error:?}"
            );
        }
    }

    /// Included ImageError variants keep owned arguments so a cached status
    /// re-renders from its stable source after a language change, with raw
    /// payloads preserved verbatim.
    #[test]
    fn image_errors_keep_owned_args_for_rerender() {
        let localization = Localizer::bootstrap();

        // A mixed variant with path + raw source keeps both as owned args.
        let error = ServiceError::Image(lumenark_image::ImageError::Decode {
            path: "/tmp/photo.jpg".into(),
            source: image::ImageError::IoError(std::io::Error::other("disk")),
        });
        let (id, args) = service_error_message(MessageId::ErrorOpenImage, &error);
        assert_eq!(id, MessageId::ErrorImageDecode);
        let mut status = StatusMessage::localized(&localization, id, &args.as_args(), true);
        let expected = "Failed to decode image at /tmp/photo.jpg: disk";
        assert_eq!(status.text(), expected);
        status.reload(&localization);
        assert_eq!(status.text(), expected);

        // A structured numeric variant keeps pre-formatted numbers as owned args.
        let error = ServiceError::Image(lumenark_image::ImageError::InvalidDimensions {
            width: 0,
            height: 4000,
        });
        let (id, args) = service_error_message(MessageId::ErrorOpenImage, &error);
        assert_eq!(id, MessageId::ErrorImageInvalidDimensions);
        let mut status = StatusMessage::localized(&localization, id, &args.as_args(), true);
        assert_eq!(status.text(), "Invalid image dimensions: 0x4000");
        status.reload(&localization);
        assert_eq!(status.text(), "Invalid image dimensions: 0x4000");

        // A unit variant re-renders from its stable source.
        let error = ServiceError::Image(lumenark_image::ImageError::LensCorrection);
        let (id, args) = service_error_message(MessageId::ErrorOpenImage, &error);
        assert_eq!(id, MessageId::ErrorImageLensCorrection);
        let mut status = StatusMessage::localized(&localization, id, &args.as_args(), true);
        assert_eq!(
            status.text(),
            "Lens correction is outside the supported numeric range"
        );
        status.reload(&localization);
        assert_eq!(
            status.text(),
            "Lens correction is outside the supported numeric range"
        );
    }

    /// Every included MergeError variant maps through the ServiceError::Merge
    /// delegation to its registered message with byte-identical English to the
    /// previous Display output, file-name/typed/raw arguments, and the stable
    /// message ID as the log identity. MergeError::Image delegates to
    /// image_error_message, so Raw and Io render localized through the verified
    /// Merge first-phase path with byte-identical Display.
    #[test]
    fn merge_errors_map_to_stable_messages_through_service_merge() {
        let localization = Localizer::bootstrap();
        let cases: [(ServiceError, MessageId, &str); 13] = [
            (
                ServiceError::Merge(Box::new(lumenark_image::MergeError::Count(9))),
                MessageId::ErrorMergeCount,
                "Choose from 2 to 9 photos",
            ),
            (
                ServiceError::Merge(Box::new(lumenark_image::MergeError::NotRaw(
                    "/tmp/photo.jpg".into(),
                ))),
                MessageId::ErrorMergeNotRaw,
                "Only RAW photos can be merged. photo.jpg is none",
            ),
            (
                ServiceError::Merge(Box::new(lumenark_image::MergeError::OtherCamera(
                    "/tmp/photo.cr3".into(),
                ))),
                MessageId::ErrorMergeOtherCamera,
                "photo.cr3 is from another camera",
            ),
            (
                ServiceError::Merge(Box::new(lumenark_image::MergeError::OtherSize(
                    "/tmp/photo.cr3".into(),
                ))),
                MessageId::ErrorMergeOtherSize,
                "photo.cr3 has another size",
            ),
            (
                ServiceError::Merge(Box::new(lumenark_image::MergeError::UnknownExposure(
                    "/tmp/photo.cr3".into(),
                ))),
                MessageId::ErrorMergeUnknownExposure,
                "photo.cr3 does not say how it was exposed",
            ),
            (
                ServiceError::Merge(Box::new(lumenark_image::MergeError::OtherScene(
                    "/tmp/photo.cr3".into(),
                ))),
                MessageId::ErrorMergeOtherScene,
                "photo.cr3 shows something else than the other photos",
            ),
            (
                ServiceError::Merge(Box::new(lumenark_image::MergeError::SameExposure)),
                MessageId::ErrorMergeSameExposure,
                "The photos have the same exposure",
            ),
            (
                ServiceError::Merge(Box::new(lumenark_image::MergeError::OtherFocalLength(
                    "/tmp/photo.cr3".into(),
                ))),
                MessageId::ErrorMergeOtherFocalLength,
                "photo.cr3 was taken with another focal length",
            ),
            (
                ServiceError::Merge(Box::new(lumenark_image::MergeError::NoOverlap(
                    "/tmp/photo.cr3".into(),
                ))),
                MessageId::ErrorMergeNoOverlap,
                "photo.cr3 does not overlap enough with the other photos",
            ),
            (
                ServiceError::Merge(Box::new(lumenark_image::MergeError::Moved)),
                MessageId::ErrorMergeMoved,
                "The photos do not fit together. The camera may have moved to another place between them",
            ),
            (
                // From<std::io::Error> builds Write(TiffError::IoError), whose
                // Display is the raw OS diagnostic.
                ServiceError::Merge(Box::new(lumenark_image::MergeError::from(
                    std::io::Error::other("disk full"),
                ))),
                MessageId::ErrorMergeWrite,
                "The merged photo could not be saved: disk full",
            ),
            (
                // Raw arrives unflattened in the first merge phase and renders
                // localized through the Merge delegation.
                ServiceError::Merge(Box::new(lumenark_image::MergeError::Image(
                    lumenark_image::ImageError::Raw {
                        path: "/tmp/photo.cr3".into(),
                        message: "The decoder failed".to_string(),
                    },
                ))),
                MessageId::ErrorImageRaw,
                "Failed to read RAW file /tmp/photo.cr3: The decoder failed",
            ),
            (
                ServiceError::Merge(Box::new(lumenark_image::MergeError::Image(
                    lumenark_image::ImageError::Io(std::io::Error::other("disk failure")),
                ))),
                MessageId::ErrorImageIo,
                "IO error: disk failure",
            ),
        ];
        for (error, expected_id, expected) in cases {
            let (id, args) = service_error_message(MessageId::ErrorMerge, &error);
            assert_eq!(id, expected_id, "variant {error:?}");
            assert_eq!(
                localization.format(id, &args.as_args()),
                expected,
                "variant {error:?}"
            );
            // Byte-identical to the previous raw Display output.
            assert_eq!(
                localization.format(id, &args.as_args()),
                error.to_string(),
                "Display mismatch for {error:?}"
            );
        }
    }

    /// Cancelled keeps the raw fallback with byte-identical Display: the app
    /// guard at merge_window.rs:210-212 discards the error when the same
    /// progress object is cancelled and shows StatusMergingStopped instead, so
    /// the mapper-routed display at merge_window.rs:213 never receives it.
    /// Excluded ImageError variants also keep the raw fallback through the
    /// Merge delegation (image_error_message returns None for them).
    #[test]
    fn excluded_merge_errors_keep_raw_fallback() {
        let localization = Localizer::bootstrap();
        let cases: [ServiceError; 2] = [
            ServiceError::Merge(Box::new(lumenark_image::MergeError::Cancelled)),
            ServiceError::Merge(Box::new(lumenark_image::MergeError::Image(
                lumenark_image::ImageError::HdrFormat,
            ))),
        ];
        for error in cases {
            let (id, args) = service_error_message(MessageId::ErrorMerge, &error);
            assert_eq!(id, MessageId::ErrorMerge, "variant {error:?}");
            assert_eq!(
                localization.format(id, &args.as_args()),
                format!("Failed to merge the photos: {}", error),
                "variant {error:?}"
            );
        }
    }

    /// Included MergeError variants keep owned arguments so a cached status
    /// re-renders from its stable source after a language change, with
    /// file-name and raw payloads preserved verbatim.
    #[test]
    fn merge_errors_keep_owned_args_for_rerender() {
        let localization = Localizer::bootstrap();

        // A file-name variant keeps the file name (not the full path) as an
        // owned arg, byte-identical to the previous Display.
        let error = ServiceError::Merge(Box::new(lumenark_image::MergeError::NoOverlap(
            "/tmp/photo.cr3".into(),
        )));
        let (id, args) = service_error_message(MessageId::ErrorMerge, &error);
        assert_eq!(id, MessageId::ErrorMergeNoOverlap);
        let mut status = StatusMessage::localized(&localization, id, &args.as_args(), true);
        let expected = "photo.cr3 does not overlap enough with the other photos";
        assert_eq!(status.text(), expected);
        status.reload(&localization);
        assert_eq!(status.text(), expected);

        // A mixed variant keeps its raw diagnostic payload as an owned arg.
        let error = ServiceError::Merge(Box::new(lumenark_image::MergeError::from(
            std::io::Error::other("disk full"),
        )));
        let (id, args) = service_error_message(MessageId::ErrorMerge, &error);
        assert_eq!(id, MessageId::ErrorMergeWrite);
        let mut status = StatusMessage::localized(&localization, id, &args.as_args(), true);
        let expected = "The merged photo could not be saved: disk full";
        assert_eq!(status.text(), expected);
        status.reload(&localization);
        assert_eq!(status.text(), expected);

        // A unit variant re-renders from its stable source.
        let error = ServiceError::Merge(Box::new(lumenark_image::MergeError::SameExposure));
        let (id, args) = service_error_message(MessageId::ErrorMerge, &error);
        assert_eq!(id, MessageId::ErrorMergeSameExposure);
        let mut status = StatusMessage::localized(&localization, id, &args.as_args(), true);
        assert_eq!(status.text(), "The photos have the same exposure");
        status.reload(&localization);
        assert_eq!(status.text(), "The photos have the same exposure");
    }

    /// Every included CatalogError variant maps through the ServiceError::Catalog
    /// delegation to its registered message with byte-identical English to the
    /// previous Display output, typed/raw arguments, and the stable message ID
    /// as the log identity. CatalogError::Database(rusqlite::Error) cannot be
    /// constructed in the app crate because rusqlite is not an app dependency;
    /// its arm's message composition is verified directly below, the same shape
    /// as the tested Rule arm.
    #[test]
    fn catalog_errors_map_to_stable_messages_through_service_catalog() {
        let localization = Localizer::bootstrap();
        let cases: [(ServiceError, MessageId, &str); 11] = [
            (
                ServiceError::Catalog(CatalogError::NotFound("/tmp/cat.lumcat".into())),
                MessageId::ErrorCatalogNotFound,
                "Catalog not found at path: /tmp/cat.lumcat",
            ),
            (
                ServiceError::Catalog(CatalogError::UnsupportedVersion {
                    found: 5,
                    supported: 3,
                }),
                MessageId::ErrorCatalogUnsupportedVersion,
                "Catalog schema version 5 is newer than supported version 3",
            ),
            (
                ServiceError::Catalog(CatalogError::NameExists("My Folder".into())),
                MessageId::ErrorCatalogNameExists,
                "The name My Folder is already used here",
            ),
            (
                ServiceError::Catalog(CatalogError::EntryNotFound),
                MessageId::ErrorCatalogEntryNotFound,
                "Folder or keyword not found in catalog",
            ),
            (
                ServiceError::Catalog(CatalogError::InsideItself),
                MessageId::ErrorCatalogInsideItself,
                "Nothing can be moved into itself",
            ),
            (
                ServiceError::Catalog(CatalogError::SmartFolder),
                MessageId::ErrorCatalogSmartFolder,
                "A smart folder contains the photos that match its rule, nothing else",
            ),
            (
                ServiceError::Catalog(CatalogError::ProjectNesting),
                MessageId::ErrorCatalogProjectNesting,
                "A project must stay at the top level, it cannot be moved into a folder",
            ),
            (
                ServiceError::Catalog(CatalogError::Rule(serde_json::Error::io(
                    std::io::Error::other("bad json"),
                ))),
                MessageId::ErrorCatalogRule,
                "Cannot read or write the rule of a smart folder: bad json",
            ),
            (
                ServiceError::Catalog(CatalogError::InvalidKeyword),
                MessageId::ErrorCatalogInvalidKeyword,
                "A keyword needs a name without /",
            ),
            (
                ServiceError::Catalog(CatalogError::Damaged("corrupt header".into())),
                MessageId::ErrorCatalogDamaged,
                "The catalog is damaged: corrupt header",
            ),
            (
                ServiceError::Catalog(CatalogError::InvalidComment("too long".into())),
                MessageId::ErrorCatalogInvalidComment,
                "Invalid comment: too long",
            ),
        ];
        for (error, expected_id, expected) in cases {
            let (id, args) = service_error_message(MessageId::ErrorOpenImage, &error);
            assert_eq!(id, expected_id, "variant {error:?}");
            assert_eq!(
                localization.format(id, &args.as_args()),
                expected,
                "variant {error:?}"
            );
            // Byte-identical to the previous raw Display output.
            assert_eq!(
                localization.format(id, &args.as_args()),
                error.to_string(),
                "Display mismatch for {error:?}"
            );
        }

        // CatalogError::Database(rusqlite::Error) cannot be constructed in the
        // app crate because rusqlite is not an app dependency; its arm maps the
        // raw rusqlite diagnostic as technical details, the same shape as the
        // tested Rule arm. Verify the message composition directly.
        let args = owned_text_argument(TECHNICAL_DETAILS, "unable to open database file");
        assert_eq!(
            localization.format(MessageId::ErrorCatalogDatabase, &args.as_args()),
            "Database error: unable to open database file"
        );
    }

    /// Every included CoreError variant arriving through CatalogError::Edits
    /// maps to its registered message with the "Cannot read or write edits: "
    /// wrapper prefix baked in, byte-identical to the previous Display output.
    #[test]
    fn catalog_edits_core_errors_map_with_wrapper_prefix() {
        let localization = Localizer::bootstrap();
        let cases: [(ServiceError, MessageId, &str); 4] = [
            (
                ServiceError::Catalog(CatalogError::Edits(
                    lumenark_core::CoreError::Serialization(serde_json::Error::io(
                        std::io::Error::other("bad json"),
                    )),
                )),
                MessageId::ErrorCatalogEditsSerialization,
                "Cannot read or write edits: Serialization error: bad json",
            ),
            (
                ServiceError::Catalog(CatalogError::Edits(
                    lumenark_core::CoreError::UnsupportedEditVersion {
                        found: 7,
                        supported: 5,
                    },
                )),
                MessageId::ErrorCatalogEditsUnsupportedEditVersion,
                "Cannot read or write edits: Edits use format version 7, but this app supports up to 5",
            ),
            (
                ServiceError::Catalog(CatalogError::Edits(
                    lumenark_core::CoreError::UnsupportedCaptureTimeVersion {
                        found: 3,
                        supported: 2,
                    },
                )),
                MessageId::ErrorCatalogEditsUnsupportedCaptureTimeVersion,
                "Cannot read or write edits: Capture-time details use version 3, but this app supports 2",
            ),
            (
                ServiceError::Catalog(CatalogError::Edits(
                    lumenark_core::CoreError::InvalidCaptureTimeDetails("bad offset".into()),
                )),
                MessageId::ErrorCatalogEditsInvalidCaptureTimeDetails,
                "Cannot read or write edits: Invalid capture-time details: bad offset",
            ),
        ];
        for (error, expected_id, expected) in cases {
            let (id, args) = service_error_message(MessageId::ErrorOpenImage, &error);
            assert_eq!(id, expected_id, "variant {error:?}");
            assert_eq!(
                localization.format(id, &args.as_args()),
                expected,
                "variant {error:?}"
            );
            // Byte-identical to the previous raw Display output.
            assert_eq!(
                localization.format(id, &args.as_args()),
                error.to_string(),
                "Display mismatch for {error:?}"
            );
        }
    }

    /// Every included CoreError variant arriving through ServiceError::Template
    /// maps to its registered message with the "The template cannot be used: "
    /// wrapper prefix baked in, byte-identical to the previous Display output.
    #[test]
    fn template_core_errors_map_with_wrapper_prefix() {
        let localization = Localizer::bootstrap();
        let cases: [(ServiceError, MessageId, &str); 2] = [
            (
                ServiceError::Template(lumenark_core::CoreError::Serialization(
                    serde_json::Error::io(std::io::Error::other("bad template")),
                )),
                MessageId::ErrorTemplateSerialization,
                "The template cannot be used: Serialization error: bad template",
            ),
            (
                ServiceError::Template(lumenark_core::CoreError::UnsupportedEditVersion {
                    found: 4,
                    supported: 3,
                }),
                MessageId::ErrorTemplateUnsupportedEditVersion,
                "The template cannot be used: Edits use format version 4, but this app supports up to 3",
            ),
        ];
        for (error, expected_id, expected) in cases {
            let (id, args) = service_error_message(MessageId::ErrorOpenImage, &error);
            assert_eq!(id, expected_id, "variant {error:?}");
            assert_eq!(
                localization.format(id, &args.as_args()),
                expected,
                "variant {error:?}"
            );
            // Byte-identical to the previous raw Display output.
            assert_eq!(
                localization.format(id, &args.as_args()),
                error.to_string(),
                "Display mismatch for {error:?}"
            );
        }
    }

    /// Excluded CatalogError variants keep the raw fallback with byte-identical
    /// Display: AlreadyExists, InUse, Io, and Audit have no mapper-routed UI
    /// display path. The five custom-metadata variants stay owned by
    /// custom_metadata_error_message and are not rewired through the catalog
    /// delegation.
    #[test]
    fn excluded_catalog_errors_keep_raw_fallback() {
        let localization = Localizer::bootstrap();
        let cases: [ServiceError; 4] = [
            ServiceError::Catalog(CatalogError::AlreadyExists("/tmp/cat.lumcat".into())),
            ServiceError::Catalog(CatalogError::InUse),
            ServiceError::Catalog(CatalogError::Io(std::io::Error::other("disk failure"))),
            ServiceError::Catalog(CatalogError::Audit("audit failed".into())),
        ];
        for error in cases {
            let (id, args) = service_error_message(MessageId::ErrorOpenImage, &error);
            assert_eq!(id, MessageId::ErrorOpenImage, "variant {error:?}");
            assert_eq!(
                localization.format(id, &args.as_args()),
                format!("Failed to open image: {}", error),
                "variant {error:?}"
            );
        }
    }

    /// Excluded CoreError values keep the raw fallback with byte-identical
    /// Display: InvalidCustomMetadata and InvalidComment are flattened into
    /// CatalogError/ServiceError/XMP strings before display, so they never
    /// arrive as CoreError values through a mapper-routed UI path. CoreError
    /// variants without a mapper-routed UI path through ServiceError::Template
    /// (UnsupportedCaptureTimeVersion, InvalidCaptureTimeDetails) also keep the
    /// raw fallback there.
    #[test]
    fn excluded_core_errors_keep_raw_fallback() {
        let localization = Localizer::bootstrap();

        // InvalidCustomMetadata and InvalidComment as CoreError values through
        // CatalogError::Edits keep the raw fallback (flattened before display).
        let cases: [ServiceError; 2] = [
            ServiceError::Catalog(CatalogError::Edits(
                lumenark_core::CoreError::InvalidCustomMetadata("bad metadata".into()),
            )),
            ServiceError::Catalog(CatalogError::Edits(
                lumenark_core::CoreError::InvalidComment("bad comment".into()),
            )),
        ];
        for error in cases {
            let (id, args) = service_error_message(MessageId::ErrorOpenImage, &error);
            assert_eq!(id, MessageId::ErrorOpenImage, "variant {error:?}");
            assert_eq!(
                localization.format(id, &args.as_args()),
                format!("Failed to open image: {}", error),
                "variant {error:?}"
            );
        }

        // CoreError variants without a mapper-routed UI path through
        // ServiceError::Template keep the raw fallback there.
        let template_cases: [ServiceError; 4] = [
            ServiceError::Template(lumenark_core::CoreError::UnsupportedCaptureTimeVersion {
                found: 3,
                supported: 2,
            }),
            ServiceError::Template(lumenark_core::CoreError::InvalidCaptureTimeDetails(
                "bad offset".into(),
            )),
            ServiceError::Template(lumenark_core::CoreError::InvalidCustomMetadata(
                "bad metadata".into(),
            )),
            ServiceError::Template(lumenark_core::CoreError::InvalidComment(
                "bad comment".into(),
            )),
        ];
        for error in template_cases {
            let (id, args) = service_error_message(MessageId::ErrorOpenImage, &error);
            assert_eq!(id, MessageId::ErrorOpenImage, "variant {error:?}");
            assert_eq!(
                localization.format(id, &args.as_args()),
                format!("Failed to open image: {}", error),
                "variant {error:?}"
            );
        }
    }

    /// Included CatalogError and CoreError variants keep owned arguments so a
    /// cached status re-renders from its stable source after a language change,
    /// with raw payloads preserved verbatim.
    #[test]
    fn catalog_and_core_errors_keep_owned_args_for_rerender() {
        let localization = Localizer::bootstrap();

        // A path-payload variant keeps the path as an owned arg.
        let error = ServiceError::Catalog(CatalogError::NotFound("/tmp/cat.lumcat".into()));
        let (id, args) = service_error_message(MessageId::ErrorOpenImage, &error);
        assert_eq!(id, MessageId::ErrorCatalogNotFound);
        let mut status = StatusMessage::localized(&localization, id, &args.as_args(), true);
        let expected = "Catalog not found at path: /tmp/cat.lumcat";
        assert_eq!(status.text(), expected);
        status.reload(&localization);
        assert_eq!(status.text(), expected);

        // A numeric-payload variant keeps pre-formatted numbers as owned args.
        let error = ServiceError::Catalog(CatalogError::UnsupportedVersion {
            found: 5,
            supported: 3,
        });
        let (id, args) = service_error_message(MessageId::ErrorOpenImage, &error);
        assert_eq!(id, MessageId::ErrorCatalogUnsupportedVersion);
        let mut status = StatusMessage::localized(&localization, id, &args.as_args(), true);
        let expected = "Catalog schema version 5 is newer than supported version 3";
        assert_eq!(status.text(), expected);
        status.reload(&localization);
        assert_eq!(status.text(), expected);

        // A wrapper-prefix variant keeps its raw payload as an owned arg.
        let error = ServiceError::Catalog(CatalogError::Edits(
            lumenark_core::CoreError::Serialization(serde_json::Error::io(std::io::Error::other(
                "bad json",
            ))),
        ));
        let (id, args) = service_error_message(MessageId::ErrorOpenImage, &error);
        assert_eq!(id, MessageId::ErrorCatalogEditsSerialization);
        let mut status = StatusMessage::localized(&localization, id, &args.as_args(), true);
        let expected = "Cannot read or write edits: Serialization error: bad json";
        assert_eq!(status.text(), expected);
        status.reload(&localization);
        assert_eq!(status.text(), expected);

        // A unit variant re-renders from its stable source.
        let error = ServiceError::Catalog(CatalogError::EntryNotFound);
        let (id, args) = service_error_message(MessageId::ErrorOpenImage, &error);
        assert_eq!(id, MessageId::ErrorCatalogEntryNotFound);
        let mut status = StatusMessage::localized(&localization, id, &args.as_args(), true);
        assert_eq!(status.text(), "Folder or keyword not found in catalog");
        status.reload(&localization);
        assert_eq!(status.text(), "Folder or keyword not found in catalog");
    }

    /// The included PeopleError variant maps to its registered message through
    /// the ServiceError::People delegation, byte-identical to the previous
    /// Display output. PeopleError has a single variant, Model(String), whose
    /// verified mapper-routed UI display paths are develop/people_tool.rs:261,
    /// develop/repair_search.rs:332, develop/area_tools.rs:428, and
    /// develop/layer_templates.rs:460 (all via show_task_error); the raw
    /// payload string stays an identified technical detail.
    #[test]
    fn people_errors_map_to_stable_messages_through_service_people() {
        let localization = Localizer::bootstrap();
        let cases: [(ServiceError, MessageId, &str); 1] = [(
            ServiceError::People(lumenark_services::PeopleError::Model(
                "a calculation stopped unexpectedly".into(),
            )),
            MessageId::ErrorPeopleModel,
            "Searching the photo failed: a calculation stopped unexpectedly",
        )];
        for (error, expected_id, expected) in cases {
            let (id, args) = service_error_message(MessageId::ErrorOpenImage, &error);
            assert_eq!(id, expected_id, "variant {error:?}");
            assert_eq!(
                localization.format(id, &args.as_args()),
                expected,
                "variant {error:?}"
            );
            // Byte-identical to the previous raw Display output.
            assert_eq!(
                localization.format(id, &args.as_args()),
                error.to_string(),
                "Display mismatch for {error:?}"
            );
        }
    }

    /// The included PeopleError variant keeps owned arguments so a cached
    /// status re-renders from its stable source after a language change, with
    /// the raw payload preserved verbatim.
    #[test]
    fn people_errors_keep_owned_args_for_rerender() {
        let localization = Localizer::bootstrap();
        let error = ServiceError::People(lumenark_services::PeopleError::Model(
            "unexpected results".into(),
        ));
        let (id, args) = service_error_message(MessageId::ErrorOpenImage, &error);
        assert_eq!(id, MessageId::ErrorPeopleModel);
        let mut status = StatusMessage::localized(&localization, id, &args.as_args(), true);
        let expected = "Searching the photo failed: unexpected results";
        assert_eq!(status.text(), expected);
        status.reload(&localization);
        assert_eq!(status.text(), expected);
    }
}
