//! User interface for downloading verified AI models.
//!
//! Shows the curated catalog, collects explicit consent for the exact model
//! version, source, license, and destination, then streams the download with
//! progress and cancellation. All workflow logic lives in
//! `lumenark-services`; this module only renders widgets and forwards user
//! decisions.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use eframe::egui;
use lumenark_ai::{
    CatalogEntry, ModelCatalogEntry, ModelDownloadProgress, ModelDownloadResult, ModelDownloadState,
};
use lumenark_services::{
    ModelDownloadHandle, available_models, build_consent, download_model_with_handle,
};

use crate::app::LumenarkApp;
use crate::localization::{Localizer, MessageId};
use crate::tasks::TaskResult;

/// Shared progress state between the download task and the UI thread.
type SharedProgress = Arc<Mutex<Option<ModelDownloadProgress>>>;

/// State of the model download UI.
#[derive(Default)]
pub(crate) struct ModelDownloadUi {
    /// Catalog ID of the model whose consent dialog is open.
    pub consent_catalog_id: Option<String>,
    /// Destination directory text input for the consent dialog.
    pub destination_input: String,
    /// Handle to cancel the ongoing download, if any.
    pub download_handle: Option<ModelDownloadHandle>,
    /// Catalog ID of the model currently downloading.
    pub downloading_catalog_id: Option<String>,
    /// Shared progress updated by the download task.
    pub shared_progress: SharedProgress,
    /// Error message from the last failed download.
    pub error: Option<String>,
}

impl ModelDownloadUi {
    /// Whether a download is currently in progress.
    pub fn is_downloading(&self) -> bool {
        self.download_handle.is_some()
    }

    /// Reads the latest progress from shared state.
    pub fn latest_progress(&self) -> Option<ModelDownloadProgress> {
        self.shared_progress.lock().ok()?.clone()
    }
}

impl LumenarkApp {
    /// The "AI models" section of the AI settings page.
    pub(crate) fn ui_ai_model_downloads(&mut self, ui: &mut egui::Ui) {
        let localization = Arc::clone(&self.localization);
        ui.separator();
        ui.heading(localization.text(MessageId::AiModelsHeading));
        ui.weak(localization.text(MessageId::AiModelsExplanation));

        let catalog = available_models();
        if catalog.is_empty() {
            ui.weak(localization.text(MessageId::AiModelsEmpty));
            return;
        }

        for entry in &catalog {
            self.ui_model_catalog_entry(ui, entry, &localization);
        }

        // Consent dialog.
        if let Some(catalog_id) = self.model_download_ui.consent_catalog_id.clone() {
            self.ui_model_consent_dialog(ui, &catalog_id, &localization);
        }

        // Progress display.
        if let Some(progress) = self.model_download_ui.latest_progress() {
            self.ui_model_download_progress(ui, &progress, &localization);
        }

        // Error display.
        if let Some(error) = &self.model_download_ui.error {
            ui.colored_label(ui.visuals().error_fg_color, error);
        }
    }

    /// One row of the model catalog.
    fn ui_model_catalog_entry(
        &mut self,
        ui: &mut egui::Ui,
        catalog_entry: &CatalogEntry,
        localization: &Localizer,
    ) {
        let entry = &catalog_entry.entry;
        let downloaded = self.settings.ai.downloaded_models.get(&entry.id);

        ui.group(|ui| {
            ui.horizontal(|ui| {
                ui.strong(&entry.name);
                ui.weak(format!("v{}", entry.version));
                if downloaded.is_some() {
                    ui.colored_label(
                        ui.visuals().hyperlink_color,
                        localization.text(MessageId::AiModelDownloaded),
                    );
                }
            });

            ui.horizontal(|ui| {
                ui.weak(localization.text(MessageId::AiModelCapability));
                ui.label(entry.capability.name());
                ui.separator();
                ui.weak(localization.text(MessageId::AiModelSize));
                ui.label(format_bytes(entry.expected_bytes));
                ui.separator();
                ui.weak(localization.text(MessageId::AiModelLicense));
                ui.hyperlink_to(&entry.license_name, &entry.license_url);
            });

            if !catalog_entry.enabled {
                ui.colored_label(
                    ui.visuals().warn_fg_color,
                    format!(
                        "{}: {}",
                        localization.text(MessageId::AiModelDisabled),
                        catalog_entry.disabled_reason
                    ),
                );
            }

            ui.horizontal(|ui| {
                if let Some(model) = downloaded {
                    ui.weak(model.path.display().to_string());
                } else {
                    let can_download =
                        catalog_entry.enabled && !self.model_download_ui.is_downloading();
                    let button = ui.add_enabled(
                        can_download,
                        egui::Button::new(localization.text(MessageId::AiModelDownload)),
                    );
                    if button.clicked() {
                        self.model_download_ui.consent_catalog_id = Some(entry.id.clone());
                        self.model_download_ui.destination_input =
                            default_model_directory().display().to_string();
                        self.model_download_ui.error = None;
                    }
                }
            });
        });
    }

    /// Modal dialog for explicit download consent.
    fn ui_model_consent_dialog(
        &mut self,
        ui: &mut egui::Ui,
        catalog_id: &str,
        localization: &Localizer,
    ) {
        let Some(catalog_entry) = available_models()
            .into_iter()
            .find(|e| e.entry.id == catalog_id)
        else {
            self.model_download_ui.consent_catalog_id = None;
            return;
        };
        let entry = &catalog_entry.entry;

        egui::Window::new(localization.text(MessageId::AiModelConsentTitle))
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ui.ctx(), |ui| {
                ui.heading(&entry.name);
                ui.weak(format!("{} {}", entry.version, entry.capability.name()));

                ui.separator();
                ui.label(localization.text(MessageId::AiModelConsentSource));
                ui.hyperlink_to(&entry.source_url, &entry.source_url);

                ui.label(localization.text(MessageId::AiModelConsentLicense));
                ui.hyperlink_to(&entry.license_name, &entry.license_url);
                ui.weak(&entry.commercial_output_review);

                ui.label(localization.text(MessageId::AiModelConsentSize));
                ui.label(format!(
                    "{} ({})",
                    format_bytes(entry.expected_bytes),
                    localization.text(MessageId::AiModelConsentVerified)
                ));

                ui.separator();
                ui.label(localization.text(MessageId::AiModelConsentDestination));
                ui.text_edit_singleline(&mut self.model_download_ui.destination_input);

                ui.weak(localization.text(MessageId::AiModelConsentPrivacy));

                ui.separator();
                ui.horizontal(|ui| {
                    if ui
                        .button(localization.text(MessageId::AiModelConsentConfirm))
                        .clicked()
                    {
                        let destination =
                            PathBuf::from(self.model_download_ui.destination_input.trim());
                        self.start_model_download(ui.ctx(), entry, destination);
                        self.model_download_ui.consent_catalog_id = None;
                    }
                    if ui
                        .button(localization.text(MessageId::AiModelConsentCancel))
                        .clicked()
                    {
                        self.model_download_ui.consent_catalog_id = None;
                    }
                });
            });
    }

    /// Progress bar with cancellation for an ongoing download.
    fn ui_model_download_progress(
        &mut self,
        ui: &mut egui::Ui,
        progress: &ModelDownloadProgress,
        localization: &Localizer,
    ) {
        ui.group(|ui| {
            ui.horizontal(|ui| {
                let state_text = match progress.state {
                    ModelDownloadState::Validating => {
                        localization.text(MessageId::AiModelStateValidating)
                    }
                    ModelDownloadState::Downloading => {
                        localization.text(MessageId::AiModelStateDownloading)
                    }
                    ModelDownloadState::Verifying => {
                        localization.text(MessageId::AiModelStateVerifying)
                    }
                    ModelDownloadState::CheckingHealth => {
                        localization.text(MessageId::AiModelStateCheckingHealth)
                    }
                    ModelDownloadState::Finalizing => {
                        localization.text(MessageId::AiModelStateFinalizing)
                    }
                    ModelDownloadState::Complete => {
                        localization.text(MessageId::AiModelStateComplete)
                    }
                    ModelDownloadState::Failed => localization.text(MessageId::AiModelStateFailed),
                    ModelDownloadState::Cancelled => {
                        localization.text(MessageId::AiModelStateCancelled)
                    }
                };
                ui.label(state_text);

                if self.model_download_ui.is_downloading()
                    && ui
                        .button(localization.text(MessageId::AiModelCancelDownload))
                        .clicked()
                    && let Some(handle) = &self.model_download_ui.download_handle
                {
                    handle.cancel();
                }
            });

            if progress.expected_bytes > 0 {
                let fraction = progress.downloaded_bytes as f32 / progress.expected_bytes as f32;
                ui.add(
                    egui::ProgressBar::new(fraction.clamp(0.0, 1.0))
                        .text(format!(
                            "{} / {}",
                            format_bytes(progress.downloaded_bytes),
                            format_bytes(progress.expected_bytes)
                        ))
                        .animate(true),
                );
            }

            if let Some(message) = &progress.message {
                ui.weak(message);
            }
        });
    }

    /// Starts the download task for a catalog entry.
    fn start_model_download(
        &mut self,
        ctx: &egui::Context,
        entry: &ModelCatalogEntry,
        destination_dir: PathBuf,
    ) {
        let consent = match build_consent(entry, destination_dir.clone()) {
            Ok(consent) => consent,
            Err(error) => {
                self.model_download_ui.error = Some(error.public_message());
                return;
            }
        };

        let catalog_id = entry.id.clone();
        let handle = ModelDownloadHandle::new();
        let shared_progress: SharedProgress = Arc::new(Mutex::new(None));

        self.model_download_ui.download_handle = Some(handle.clone());
        self.model_download_ui.downloading_catalog_id = Some(catalog_id.clone());
        self.model_download_ui.shared_progress = Arc::clone(&shared_progress);
        self.model_download_ui.error = None;

        let ctx = ctx.clone();
        let entry_clone = entry.clone();
        let result_catalog_id = catalog_id.clone();

        self.tasks.run_async(
            &ctx,
            async move {
                let progress_callback = {
                    let shared = Arc::clone(&shared_progress);
                    move |progress: ModelDownloadProgress| {
                        if let Ok(mut guard) = shared.lock() {
                            *guard = Some(progress);
                        }
                    }
                };

                download_model_with_handle(
                    &handle,
                    &entry_clone,
                    consent,
                    destination_dir,
                    progress_callback,
                )
                .await
                .map_err(|e| -> crate::tasks::TaskError { Box::new(e) })
            },
            move |result| TaskResult::ModelDownloaded {
                catalog_id: result_catalog_id,
                result,
            },
        );
    }

    /// Handles the final result of a model download.
    pub(crate) fn finish_model_download(
        &mut self,
        catalog_id: &str,
        result: Result<ModelDownloadResult, crate::tasks::TaskError>,
    ) {
        self.model_download_ui.download_handle = None;
        self.model_download_ui.downloading_catalog_id = None;
        if let Ok(mut guard) = self.model_download_ui.shared_progress.lock() {
            *guard = None;
        }

        match result {
            Ok(download_result) => {
                let entry = available_models()
                    .into_iter()
                    .find(|e| e.entry.id == catalog_id);
                if let Some(catalog_entry) = entry {
                    let fingerprint = catalog_entry.entry.review_fingerprint().unwrap_or([0; 32]);
                    self.settings.ai.downloaded_models.insert(
                        catalog_id.to_string(),
                        lumenark_services::DownloadedModel {
                            catalog_id: catalog_id.to_string(),
                            version: catalog_entry.entry.version.clone(),
                            path: download_result.path,
                            blake3: download_result.blake3,
                            review_fingerprint: fingerprint,
                        },
                    );
                    self.save_settings();
                }
                self.model_download_ui.error = None;
            }
            Err(error) => {
                // Preserve the previous working selection on failure.
                self.model_download_ui.error = Some(error.to_string());
            }
        }
    }
}

/// Formats a byte count as a human-readable string.
fn format_bytes(bytes: u64) -> String {
    const KIB: u64 = 1024;
    const MIB: u64 = 1024 * 1024;
    const GIB: u64 = 1024 * 1024 * 1024;
    if bytes >= GIB {
        format!("{:.1} GiB", bytes as f64 / GIB as f64)
    } else if bytes >= MIB {
        format!("{:.1} MiB", bytes as f64 / MIB as f64)
    } else if bytes >= KIB {
        format!("{:.1} KiB", bytes as f64 / KIB as f64)
    } else {
        format!("{bytes} B")
    }
}

/// Returns the default directory for downloaded models.
fn default_model_directory() -> PathBuf {
    lumenark_services::app_folders()
        .map(|dirs| dirs.data_dir().join("models"))
        .unwrap_or_else(|| PathBuf::from("./models"))
}
