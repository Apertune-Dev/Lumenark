//! The AI models in Settings: what can be downloaded, the question before it, and its progress.
//!
//! `lumenark-services` downloads and checks the models. This module only shows widgets.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

use eframe::egui;
use lumenark_ai::{
    AiCapability, CatalogEntry, ModelCatalogEntry, ModelDownloadError, ModelDownloadProgress,
    ModelDownloadState,
};
use lumenark_services::{
    DownloadedModel, ModelDownloadHandle, app_folders, available_models, build_consent,
    download_offered_model,
};

use crate::app::LumenarkApp;
use crate::backup_window::size_text_localized;
use crate::localization::{Localizer, MessageArgs, MessageId, TECHNICAL_DETAILS};
use crate::tasks::{TaskError, TaskResult};

/// How long closing the app waits for the removal of temporary files. A network drive can block it forever.
const LONGEST_END: Duration = Duration::from_secs(10);

const QUESTION_WIDTH: f32 = 480.0;
const FOLDER_WIDTH: f32 = 380.0;

/// What the download reports from its own thread.
type SharedProgress = Arc<Mutex<Option<ModelDownloadProgress>>>;

/// The question whether to download a model.
struct Question {
    catalog_id: String,
    /// The folder as text, because the user can also type it.
    destination: String,
}

struct Running {
    handle: ModelDownloadHandle,
    /// Disconnected once the download has ended and removed its temporary files.
    end: mpsc::Receiver<()>,
}

#[derive(Default)]
pub(crate) struct ModelDownloadUi {
    question: Option<Question>,
    /// Stops the running download, if there is one.
    running: Option<Running>,
    /// Stays after a download, to say how it ended.
    progress: SharedProgress,
    /// Why the last download failed, in English and without private details.
    error: Option<String>,
}

impl ModelDownloadUi {
    pub(crate) fn cancel(&self) {
        if let Some(running) = &self.running {
            running.handle.cancel();
        }
    }

    /// Stop the download, and wait until its temporary files are removed. The app drops async tasks when it ends,
    /// which would leave them behind.
    pub(crate) fn end(&mut self) {
        self.cancel();
        if let Some(running) = self.running.take()
            && running.end.recv_timeout(LONGEST_END) == Err(mpsc::RecvTimeoutError::Timeout)
        {
            tracing::warn!("Temporary files of an AI model could not be removed in time");
        }
    }

    fn latest_progress(&self) -> Option<ModelDownloadProgress> {
        self.progress.lock().ok()?.clone()
    }

    /// Show how a download ended. Returns the model if it can be used.
    fn finish(&mut self, result: Result<DownloadedModel, TaskError>) -> Option<DownloadedModel> {
        self.running = None;
        let error = match result {
            Ok(model) => return Some(model),
            Err(error) => error,
        };
        let known = error.downcast_ref::<ModelDownloadError>();
        // The progress says already that it was stopped. Files that could not be removed are a problem.
        if !matches!(known, Some(ModelDownloadError::Cancelled)) {
            tracing::warn!(error = %error, "Failed to download an AI model");
            self.error =
                Some(known.map_or_else(|| error.to_string(), ModelDownloadError::public_message));
            self.progress = SharedProgress::default();
        }
        None
    }
}

impl LumenarkApp {
    pub(crate) fn ui_ai_model_downloads(&mut self, ui: &mut egui::Ui) {
        let localization = Arc::clone(&self.localization);
        ui.separator();
        ui.heading(localization.text(MessageId::AiModelsHeading));
        ui.weak(localization.text(MessageId::AiModelsExplanation));
        for model in available_models() {
            self.ui_model(ui, &model, &localization);
        }
        self.ui_model_question(ui.ctx(), &localization);
        if let Some(progress) = self.model_download_ui.latest_progress() {
            self.ui_model_progress(ui, &progress, &localization);
        }
        if let Some(error) = &self.model_download_ui.error {
            let args = MessageArgs::new().with(TECHNICAL_DETAILS, error.as_str());
            let text = localization.format(MessageId::AiModelDownloadFailed, &args);
            ui.colored_label(ui.visuals().error_fg_color, text);
        }
    }

    fn ui_model(&mut self, ui: &mut egui::Ui, model: &CatalogEntry, localization: &Localizer) {
        let entry = &model.entry;
        ui.group(|ui| {
            if !model.enabled {
                // The rest of its entry was not reviewed.
                ui.horizontal(|ui| {
                    ui.strong(&entry.name);
                    ui.weak(localization.text(MessageId::AiModelDisabled));
                });
                return;
            }
            let downloaded = self.settings.downloaded_models.get(&entry.id);
            ui.horizontal(|ui| {
                ui.strong(&entry.name);
                ui.weak(&entry.version);
                if downloaded.is_some_and(|model| model.is_version_of(entry)) {
                    ui.label(localization.text(MessageId::AiModelDownloaded));
                }
            });
            ui.horizontal(|ui| {
                ui.weak(localization.text(MessageId::AiModelCapability));
                ui.label(capability_text(localization, entry.capability));
                ui.separator();
                ui.weak(localization.text(MessageId::AiModelSize));
                ui.label(size_text_localized(localization, entry.expected_bytes));
                ui.separator();
                ui.weak(localization.text(MessageId::AiModelLicense));
                ui.hyperlink_to(&entry.license_name, &entry.license_url);
            });
            let folder = suggested_folder(entry, downloaded);
            if let Some(model) = downloaded {
                ui.weak(model.path.display().to_string());
            }
            // Also for a downloaded model, because its file can be gone. One that is still there is used again.
            let button = egui::Button::new(localization.text(MessageId::AiModelDownload));
            let can_download = self.model_download_ui.running.is_none();
            if ui.add_enabled(can_download, button).clicked() {
                self.model_download_ui.question = Some(Question {
                    catalog_id: entry.id.clone(),
                    destination: folder
                        .map(|folder| folder.display().to_string())
                        .unwrap_or_default(),
                });
            }
        });
    }

    fn ui_model_question(&mut self, ctx: &egui::Context, localization: &Localizer) {
        let Some(mut question) = self.model_download_ui.question.take() else {
            return;
        };
        let models = available_models();
        let model = models
            .iter()
            .find(|model| model.entry.id == question.catalog_id);
        let Some(model) = model else {
            return;
        };
        let destination = &mut question.destination;
        let answer = show_question(ctx, &model.entry, destination, localization);
        match answer {
            None => self.model_download_ui.question = Some(question),
            Some(Answer::Cancel) => {}
            Some(Answer::Download(folder)) => {
                self.start_model_download(ctx, &question.catalog_id, folder);
            }
        }
    }

    fn ui_model_progress(
        &self,
        ui: &mut egui::Ui,
        progress: &ModelDownloadProgress,
        localization: &Localizer,
    ) {
        let is_running = self.model_download_ui.running.is_some();
        ui.group(|ui| {
            ui.horizontal(|ui| {
                ui.label(localization.text(state_text(progress.state)));
                let cancel = localization.text(MessageId::AiModelCancelDownload);
                if is_running && ui.button(cancel).clicked() {
                    self.model_download_ui.cancel();
                }
            });
            if is_running {
                let fraction = progress.downloaded_bytes as f32 / progress.expected_bytes as f32;
                let text = format!(
                    "{} / {}",
                    size_text_localized(localization, progress.downloaded_bytes),
                    size_text_localized(localization, progress.expected_bytes)
                );
                ui.add(egui::ProgressBar::new(fraction).text(text));
            }
        });
    }

    fn start_model_download(&mut self, ctx: &egui::Context, catalog_id: &str, folder: PathBuf) {
        let download = &mut self.model_download_ui;
        download.error = None;
        // Not the previous one, which could still be changed by its task.
        download.progress = SharedProgress::default();
        let consent = match build_consent(catalog_id, folder) {
            Ok(consent) => consent,
            Err(error) => {
                download.error = Some(error.public_message());
                return;
            }
        };
        let handle = ModelDownloadHandle::default();
        let (ended, end) = mpsc::channel();
        download.running = Some(Running {
            handle: handle.clone(),
            end,
        });
        let shared = Arc::clone(&download.progress);
        let repaint = ctx.clone();
        let show = move |progress| {
            if let Ok(mut shared) = shared.lock() {
                *shared = Some(progress);
            }
            repaint.request_repaint();
        };
        self.tasks.run_async(
            ctx,
            async move {
                // Dropped after the download.
                let _ended: mpsc::Sender<()> = ended;
                download_offered_model(&handle, consent, show)
                    .await
                    .map_err(TaskError::from)
            },
            TaskResult::ModelDownloaded,
        );
    }

    /// A model that failed does not replace the one from before.
    pub(crate) fn finish_model_download(&mut self, result: Result<DownloadedModel, TaskError>) {
        if let Some(model) = self.model_download_ui.finish(result) {
            let models = &mut self.settings.downloaded_models;
            models.insert(model.catalog_id.clone(), model);
            self.save_settings();
        }
    }
}

enum Answer {
    Download(PathBuf),
    Cancel,
}

/// A modal, because a window can open behind the settings.
fn show_question(
    ctx: &egui::Context,
    entry: &ModelCatalogEntry,
    destination: &mut String,
    localization: &Localizer,
) -> Option<Answer> {
    let modal = egui::Modal::new(egui::Id::unique("download AI model")).show(ctx, |ui| {
        ui.set_width(QUESTION_WIDTH);
        ui.heading(localization.text(MessageId::AiModelConsentTitle));
        ui_question(ui, entry, destination, localization)
    });
    let is_closed = modal.should_close();
    modal.inner.or(is_closed.then_some(Answer::Cancel))
}

fn ui_question(
    ui: &mut egui::Ui,
    entry: &ModelCatalogEntry,
    destination: &mut String,
    localization: &Localizer,
) -> Option<Answer> {
    ui.strong(&entry.name);
    ui.weak(format!(
        "{} · {}",
        entry.version,
        capability_text(localization, entry.capability)
    ));
    ui.separator();
    ui.label(localization.text(MessageId::AiModelConsentSource));
    ui.hyperlink(&entry.source_url);
    if entry.max_redirects > 0 {
        ui.weak(localization.text(MessageId::AiModelConsentRedirects));
    }
    ui.label(localization.text(MessageId::AiModelConsentLicense));
    ui.hyperlink_to(&entry.license_name, &entry.license_url);
    ui.weak(&entry.commercial_output_review);
    ui.label(localization.text(MessageId::AiModelConsentSize));
    ui.label(format!(
        "{} ({})",
        size_text_localized(localization, entry.expected_bytes),
        localization.text(MessageId::AiModelConsentVerified)
    ));
    ui.separator();
    ui.label(localization.text(MessageId::AiModelConsentDestination));
    ui.horizontal(|ui| {
        ui.add(egui::TextEdit::singleline(destination).desired_width(FOLDER_WIDTH));
        if ui
            .button(localization.text(MessageId::BackupFolderButton))
            .clicked()
            && let Some(folder) = rfd::FileDialog::new().pick_folder()
        {
            *destination = folder.display().to_string();
        }
    });
    ui.weak(localization.text(MessageId::AiModelConsentPrivacy));
    ui.separator();
    ui.horizontal(|ui| {
        let folder = chosen_folder(destination);
        let confirm = egui::Button::new(localization.text(MessageId::AiModelConsentConfirm));
        let needs_folder = localization.text(MessageId::AiModelConsentNeedsFolder);
        let confirm = ui.add_enabled(folder.is_some(), confirm);
        if confirm.on_disabled_hover_text(needs_folder).clicked() {
            return folder.map(Answer::Download);
        }
        let cancel = localization.text(MessageId::AiModelConsentCancel);
        ui.button(cancel).clicked().then_some(Answer::Cancel)
    })
    .inner
}

/// Only complete paths. Others depend on where Lumenark was started.
fn chosen_folder(text: &str) -> Option<PathBuf> {
    let folder = Path::new(text.trim());
    folder.is_absolute().then(|| folder.to_path_buf())
}

/// `None` without a home folder. The user has to choose one then.
fn default_folder() -> Option<PathBuf> {
    app_folders().map(|folders| folders.data_dir().join("models"))
}

/// Where the model is already, because its file is used again there. Another version needs another folder than the
/// previous one, which is never replaced.
fn suggested_folder(
    entry: &ModelCatalogEntry,
    downloaded: Option<&DownloadedModel>,
) -> Option<PathBuf> {
    downloaded
        .filter(|model| model.is_version_of(entry))
        .and_then(|model| model.path.parent())
        .map(Path::to_path_buf)
        .or_else(default_folder)
}

fn capability_text(localization: &Localizer, capability: AiCapability) -> String {
    let args = MessageArgs::new().with("capability", capability.display_key());
    localization.format(MessageId::AiCapabilityName, &args)
}

fn state_text(state: ModelDownloadState) -> MessageId {
    match state {
        ModelDownloadState::Validating => MessageId::AiModelStateValidating,
        ModelDownloadState::Downloading => MessageId::AiModelStateDownloading,
        ModelDownloadState::Verifying => MessageId::AiModelStateVerifying,
        ModelDownloadState::CheckingHealth => MessageId::AiModelStateCheckingHealth,
        ModelDownloadState::Finalizing => MessageId::AiModelStateFinalizing,
        ModelDownloadState::Complete => MessageId::AiModelStateComplete,
        ModelDownloadState::Failed => MessageId::AiModelStateFailed,
        ModelDownloadState::Cancelled => MessageId::AiModelStateCancelled,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn running(state: ModelDownloadState) -> ModelDownloadUi {
        let progress = ModelDownloadProgress {
            state,
            downloaded_bytes: 1,
            expected_bytes: 2,
            message: None,
        };
        ModelDownloadUi {
            running: Some(Running {
                handle: ModelDownloadHandle::default(),
                end: mpsc::channel().1,
            }),
            progress: Arc::new(Mutex::new(Some(progress))),
            ..Default::default()
        }
    }

    #[test]
    fn a_stopped_download_is_not_an_error() {
        let mut download = running(ModelDownloadState::Cancelled);
        let result = download.finish(Err(ModelDownloadError::Cancelled.into()));
        assert!(result.is_none() && download.running.is_none());
        assert_eq!(download.error, None);
        let progress = download.latest_progress().unwrap();
        assert_eq!(progress.state, ModelDownloadState::Cancelled);
    }

    #[test]
    fn a_failed_download_says_why_without_private_details() {
        let mut download = running(ModelDownloadState::Failed);
        let error = ModelDownloadError::DestinationExists(PathBuf::from("/home/anna/model.onnx"));
        let message = error.public_message();
        assert!(download.finish(Err(error.into())).is_none());
        assert!(download.running.is_none());
        assert!(download.latest_progress().is_none());
        assert_eq!(download.error.as_ref(), Some(&message));
        assert!(!message.contains("anna"));
    }

    #[test]
    fn closing_the_app_waits_for_the_removal_of_temporary_files() {
        let mut download = running(ModelDownloadState::Downloading);
        let (ended, end) = mpsc::channel::<()>();
        let handle = ModelDownloadHandle::default();
        download.running = Some(Running {
            handle: handle.clone(),
            end,
        });
        let is_removed = Arc::new(Mutex::new(false));
        let removed = Arc::clone(&is_removed);
        let mut tasks = crate::tasks::Tasks::new().unwrap();
        let work = async move {
            let _ended = ended;
            while !handle.is_cancelled() {
                tokio::time::sleep(Duration::from_millis(1)).await;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
            *removed.lock().unwrap() = true;
            Err(ModelDownloadError::Cancelled.into())
        };
        tasks.run_async(&egui::Context::default(), work, TaskResult::ModelDownloaded);
        download.end();
        drop(tasks);
        assert!(*is_removed.lock().unwrap());
    }

    #[test]
    fn a_repeated_download_suggests_the_folder_of_the_model() {
        let mut entry = available_models().remove(0).entry;
        let folder = std::env::temp_dir();
        let model = DownloadedModel {
            catalog_id: entry.id.clone(),
            version: entry.version.clone(),
            path: folder.join(&entry.file_name),
            blake3: entry.blake3,
            review_fingerprint: entry.review_fingerprint().unwrap(),
        };
        assert_eq!(suggested_folder(&entry, None), default_folder());
        assert_eq!(suggested_folder(&entry, Some(&model)), Some(folder));
        entry.version.push_str(" new");
        assert_eq!(suggested_folder(&entry, Some(&model)), default_folder());
    }

    #[test]
    fn models_are_only_saved_to_complete_paths() {
        for text in ["", "  ", "models", "./models", "../models"] {
            assert_eq!(chosen_folder(text), None, "{text}");
        }
        let folder = std::env::temp_dir();
        let text = format!(" {} ", folder.display());
        assert_eq!(chosen_folder(&text), Some(folder));
    }

    #[test]
    fn the_question_opens_in_front_of_the_settings_each_time() {
        let localization = Localizer::bootstrap();
        let entry = &available_models()[0].entry;
        let mut folder = String::new();
        let ctx = egui::Context::default();
        let size = egui::vec2(1200.0, 900.0);
        let mut frame = |is_asking: bool, is_clicked: bool| {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
                ..Default::default()
            };
            let mut settings = None;
            let mut output = ctx.run_ui(input, |ui| {
                let window = egui::Window::new("Settings").fixed_rect(ui.max_rect());
                let window = window.show(ui.ctx(), |ui| ui.allocate_space(ui.available_size()));
                settings = window.map(|window| window.response.layer_id);
                if is_clicked && let Some(layer) = settings {
                    ui.ctx().move_to_top(layer);
                }
                if is_asking {
                    show_question(ui.ctx(), entry, &mut folder, &localization);
                }
            });
            output.textures_delta.clear();
            let front = ctx.layer_id_at((size / 2.0).to_pos2());
            front.is_some() && front != settings
        };
        for _ in 0..2 {
            // The click that opens it also raises the settings.
            frame(true, true);
            assert!(frame(true, false));
            frame(false, true);
            assert!(!frame(false, false));
        }
    }
}
