//! Taking photos with connected cameras: starting a session, the panel with the settings of the
//! cameras, and live view.

use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use eframe::egui::{self, vec2};
use lumenark_services::{
    ConnectedCamera, ImportOptions, ImportSource, Place, ServiceError, SessionFolder,
    SessionSubfolders, Setting, SettingKind, StartingEdits, TetherError, Tethering, WatchOptions,
    check_library, setting_text,
};
use serde::{Deserialize, Serialize};

use crate::app::LumenarkApp;
use crate::develop::focus_mode::show_panel;
use crate::import::presets::NewPhotoChoice;
use crate::import::project_files::{self, ProjectFiles};
use crate::import::view::{FolderChoice, import_service_error, ui_folder_field_localized};
use crate::import::watch::Presets;
use crate::library::sidebar::NodeTree;
use crate::localization::{Localizer, MessageArgs, MessageId, StatusMessage, TECHNICAL_DETAILS};
use crate::shortcuts::ShortcutAction;
use crate::toggle::ToggleUi;

/// Choices that are suggested for the next session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TetherSettings {
    /// The folder that contains the folders of the sessions.
    pub folder: String,
    pub subfolders: SessionSubfolders,
    pub combines_pairs: bool,
}

impl Default for TetherSettings {
    fn default() -> Self {
        Self {
            folder: String::new(),
            subfolders: SessionSubfolders::default(),
            combines_pairs: true,
        }
    }
}

/// The stable app-side key of a subfolder choice, for the catalog select. The
/// serialized value stays the service enum; only the display text is mapped
/// here, never by matching translated strings.
fn subfolders_key(subfolders: SessionSubfolders) -> &'static str {
    match subfolders {
        SessionSubfolders::None => "none",
        SessionSubfolders::ByHour => "by-hour",
        SessionSubfolders::ByShotNumber => "by-shot-number",
    }
}

/// The stable app-side key of a camera setting kind, for the catalog selects.
/// The camera contract stays the service enum; only display text is mapped.
fn setting_kind_key(kind: SettingKind) -> &'static str {
    match kind {
        SettingKind::ShutterSpeed => "shutter-speed",
        SettingKind::Aperture => "aperture",
        SettingKind::Iso => "iso",
        SettingKind::ExposureCompensation => "exposure-compensation",
        SettingKind::WhiteBalance => "white-balance",
        SettingKind::FocusMode => "focus-mode",
        SettingKind::Storage => "storage",
    }
}

/// The stable app-side key of the short name of a setting, if it has one.
fn short_name_key(kind: SettingKind) -> Option<&'static str> {
    match kind {
        SettingKind::Iso => Some("iso"),
        SettingKind::ExposureCompensation => Some("exposure-compensation"),
        SettingKind::WhiteBalance => Some("white-balance"),
        SettingKind::FocusMode => Some("focus-mode"),
        SettingKind::Storage => Some("storage"),
        _ => None,
    }
}

impl TetherSettings {
    /// Render all choices, for the settings.
    pub(crate) fn ui(&mut self, ui: &mut egui::Ui, localization: &Localizer) {
        ui_parent_folder(ui, &mut self.folder, localization);
        self.ui_subfolders(ui, localization);
        self.ui_pairs(ui, localization);
    }

    fn ui_subfolders(&mut self, ui: &mut egui::Ui, localization: &Localizer) {
        let args = MessageArgs::new().with("subfolders", subfolders_key(self.subfolders));
        let selected = localization.format(MessageId::ImportTetherSubfolders, &args);
        // The combo box identity is stable, never the translated text.
        egui::ComboBox::from_id_salt("session subfolders")
            .selected_text(selected)
            .width(ui.available_width())
            .show_ui(ui, |ui| {
                for subfolders in SessionSubfolders::ALL {
                    let args = MessageArgs::new().with("subfolders", subfolders_key(subfolders));
                    let name = localization.format(MessageId::ImportTetherSubfolders, &args);
                    ui.selectable_value(&mut self.subfolders, subfolders, name);
                }
            });
    }

    fn ui_pairs(&mut self, ui: &mut egui::Ui, localization: &Localizer) {
        let hint = localization.text(MessageId::ImportWatchCombineHint);
        ui.toggle(
            &mut self.combines_pairs,
            localization.text(MessageId::ImportCombineRawJpeg),
        )
        .on_hover_text(hint);
    }
}

/// Render the choice of the folder that contains the folders of the sessions.
fn ui_parent_folder(ui: &mut egui::Ui, folder: &mut String, localization: &Localizer) {
    let hint = MessageId::ImportTetherFolderHint;
    ui_folder_field_localized(ui, folder, hint, localization);
}

/// What the user chooses before a session.
#[derive(Default)]
struct StartDialog {
    name: String,
    library_folder: FolderChoice,
    /// The folder around the one of the session, if it is for a project with a folder on disk.
    project_files: ProjectFiles<String>,
    new_photos: NewPhotoChoice,
    /// Why cameras cannot be controlled.
    library_error: Option<TetherError>,
    /// Why the session could not be started, retained for re-rendering.
    error: Option<StatusMessage>,
}

/// Lets the user change what new photos get during a session.
struct NewPhotoDialog {
    choice: NewPhotoChoice,
    /// Why the choices could not be applied, retained for re-rendering.
    error: Option<StatusMessage>,
}

enum Answer {
    Ok,
    Cancel,
}

struct Session {
    tethering: Tethering,
    new_photos: NewPhotoChoice,
    is_ending: bool,
    /// The picture of live view, and its number.
    picture: Option<(egui::TextureHandle, u64)>,
    /// The camera that the shortcut is for.
    main_camera: usize,
}

/// State of tethering.
#[derive(Default)]
pub(crate) struct Tether {
    dialog: Option<StartDialog>,
    new_photo_dialog: Option<NewPhotoDialog>,
    session: Option<Session>,
}

impl Tether {
    pub fn is_running(&self) -> bool {
        self.session.is_some()
    }

    /// Whether live view is shown instead of the photos.
    pub fn is_live(&self) -> bool {
        self.live_camera().is_some()
    }

    fn live_camera(&self) -> Option<(usize, &ConnectedCamera)> {
        let session = self.session.as_ref()?;
        let mut cameras = session.tethering.cameras().iter().enumerate();
        cameras.find(|(_, camera)| camera.is_live())
    }

    /// Prepare for the end of the app. Waits until the last photos are saved.
    pub fn end(&mut self) {
        self.session = None;
    }
}

/// The default name of a new session. This is a stored value, not UI text,
/// and is never localized.
fn default_session_name() -> String {
    chrono::Local::now().format("Session %Y-%m-%d").to_string()
}

/// The display text of a structured tether error. Known variants map to their
/// registered messages; an unstructured diagnostic stays raw, byte for byte.
fn tether_error_text(localization: &Localizer, error: &TetherError) -> String {
    match error {
        TetherError::LibraryMissing(reason) => {
            let args = MessageArgs::new().with(TECHNICAL_DETAILS, reason.as_str());
            localization.format(MessageId::ImportTetherErrorLibraryMissing, &args)
        }
        TetherError::InUse => localization.text(MessageId::ImportTetherErrorInUse),
        TetherError::Disconnected => localization.text(MessageId::ImportTetherErrorDisconnected),
        TetherError::Busy => localization.text(MessageId::ImportTetherErrorBusy),
        TetherError::NotSupported => localization.text(MessageId::ImportTetherErrorNotSupported),
        TetherError::Other(_) => error.to_string(),
    }
}

/// The display text of a camera setting value. Storage choices map the stable
/// values of the camera contract app-side; other values keep the service
/// formatting, which is numeric or technical and not translated.
fn setting_value_text(kind: SettingKind, value: &str, localization: &Localizer) -> String {
    if kind == SettingKind::Storage {
        let key = match value {
            "Internal RAM" => "internal-ram",
            "Memory card" => "memory-card",
            _ => return value.to_string(),
        };
        let args = MessageArgs::new().with("storage", key);
        return localization.format(MessageId::ImportTetherStorageChoice, &args);
    }
    setting_text(kind, value)
}

impl StartDialog {
    fn missing_choice(&self, settings: &TetherSettings) -> Option<MessageId> {
        if self.library_error.is_some() {
            Some(MessageId::ImportTetherMissingLibrary)
        } else if self.name.trim().is_empty() {
            Some(MessageId::ImportTetherMissingSessionName)
        } else if (self.project_files.choice(&settings.folder).trim()).is_empty() {
            Some(MessageId::ImportTetherMissingFolder)
        } else if self.library_folder.has_missing_name() {
            Some(MessageId::ImportMissingFolderName)
        } else {
            None
        }
    }

    fn ui_library_error(&mut self, ui: &mut egui::Ui, localization: &Localizer) {
        let Some(error) = &self.library_error else {
            return;
        };
        let how = if cfg!(target_os = "macos") {
            localization.text(MessageId::ImportTetherInstallMacos)
        } else {
            localization.text(MessageId::ImportTetherInstallLinux)
        };
        let color = ui.visuals().warn_fg_color;
        let text = localization.text(MessageId::ImportTetherLibraryMissing);
        // The diagnostic of the missing library stays raw technical details.
        let hover = tether_error_text(localization, error);
        ui.colored_label(color, text).on_hover_text(hover);
        ui.add(egui::Label::new(how).selectable(true));
        ui.horizontal_wrapped(|ui| {
            if ui
                .button(localization.text(MessageId::ImportTetherCheckAgain))
                .clicked()
            {
                self.library_error = check_library().err();
            }
            ui.weak(localization.text(MessageId::ImportTetherWatchWorks));
        });
        ui.separator();
    }

    fn ui_choices(
        &mut self,
        ui: &mut egui::Ui,
        settings: &mut TetherSettings,
        shows_photos: &mut bool,
        folders: &NodeTree,
        (develop_presets, import_presets, templates): Presets,
        localization: &Localizer,
    ) {
        self.ui_library_error(ui, localization);
        ui.label(localization.text(MessageId::ImportTetherDescription));
        ui.add_space(8.0);
        ui.strong(localization.text(MessageId::ImportTetherSessionLabel));
        let hint = localization.text(MessageId::ImportTetherSessionNameHint);
        let field = egui::TextEdit::singleline(&mut self.name).hint_text(hint);
        ui.add(field.desired_width(f32::INFINITY));
        ui.add_space(4.0);
        ui.label(localization.text(MessageId::ImportTetherSaveFolderIn));
        let folder = self.project_files.choice_mut(&mut settings.folder);
        ui_parent_folder(ui, folder, localization);
        let folder = self.project_files.choice(&settings.folder);
        self.project_files.ui_note(ui, folder, localization);
        let folder = Path::new(folder.trim());
        let name = self.name.trim();
        if !name.is_empty() && folder.is_absolute() && folder.join(name).is_dir() {
            ui.weak(localization.text(MessageId::ImportTetherSessionExists));
        }
        settings.ui_subfolders(ui, localization);
        settings.ui_pairs(ui, localization);
        ui.separator();
        self.library_folder.ui_localized(ui, folders, localization);
        ui.separator();
        self.new_photos.ui_localized(
            ui,
            develop_presets,
            import_presets,
            templates,
            true,
            localization,
        );
        ui.separator();
        ui.toggle(
            shows_photos,
            localization.text(MessageId::ImportWatchShowEachLarge),
        );
    }

    fn ui(
        &mut self,
        ctx: &egui::Context,
        settings: &mut TetherSettings,
        shows_photos: &mut bool,
        folders: &NodeTree,
        presets: Presets,
        localization: &Localizer,
    ) -> Option<Answer> {
        let mut answer = None;
        if let Some(error) = &mut self.error {
            error.reload(localization);
        }
        // The buttons stay visible in small windows.
        let max_height = (ctx.content_rect().height() - 110.0).max(100.0);
        // The modal identity is a stable ID, never the translated heading.
        let modal = egui::Modal::new(egui::Id::unique("tethered session")).show(ctx, |ui| {
            ui.set_width(440.0);
            ui.heading(localization.text(MessageId::ImportTetherSessionTitle));
            let content = egui::ScrollArea::vertical().max_height(max_height);
            content.show(ui, |ui| {
                self.ui_choices(ui, settings, shows_photos, folders, presets, localization);
            });
            if let Some(error) = &self.error {
                ui.colored_label(ui.visuals().error_fg_color, error.text());
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let missing = self.missing_choice(settings);
                let button =
                    egui::Button::new(localization.text(MessageId::ImportTetherStartSession));
                let button = ui.add_enabled(missing.is_none(), button);
                let missing_text = missing.map(|id| localization.text(id)).unwrap_or_default();
                if button.on_disabled_hover_text(missing_text).clicked() {
                    answer = Some(Answer::Ok);
                }
                if ui
                    .button(localization.text(MessageId::DialogCancel))
                    .clicked()
                {
                    answer = Some(Answer::Cancel);
                }
            });
        });
        answer.or_else(|| modal.should_close().then_some(Answer::Cancel))
    }
}

impl NewPhotoDialog {
    fn ui(
        &mut self,
        ctx: &egui::Context,
        (develop_presets, import_presets, templates): Presets,
        localization: &Localizer,
    ) -> Option<Answer> {
        let mut answer = None;
        if let Some(error) = &mut self.error {
            error.reload(localization);
        }
        // The modal identity is a stable ID, never the translated heading.
        let modal = egui::Modal::new(egui::Id::unique("next photos")).show(ctx, |ui| {
            ui.set_width(400.0);
            ui.heading(localization.text(MessageId::ImportTetherNextPhotosTitle));
            ui.label(localization.text(MessageId::ImportTetherNextPhotosDescription));
            ui.add_space(8.0);
            (self.choice).ui_localized(
                ui,
                develop_presets,
                import_presets,
                templates,
                true,
                localization,
            );
            if let Some(error) = &self.error {
                ui.colored_label(ui.visuals().error_fg_color, error.text());
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui
                    .button(localization.text(MessageId::ImportTetherUseForNext))
                    .clicked()
                {
                    answer = Some(Answer::Ok);
                }
                if ui
                    .button(localization.text(MessageId::DialogCancel))
                    .clicked()
                {
                    answer = Some(Answer::Cancel);
                }
            });
        });
        answer.or_else(|| modal.should_close().then_some(Answer::Cancel))
    }
}

/// Something to do with a camera of the panel.
enum CameraAction {
    Capture,
    LiveView(bool),
    Disconnect,
}

fn ui_setting(
    ui: &mut egui::Ui,
    camera: &ConnectedCamera,
    setting: &Setting,
    localization: &Localizer,
) {
    let kind = setting.kind;
    let text = setting_value_text(kind, &setting.value, localization);
    let args = MessageArgs::new().with("kind", setting_kind_key(kind));
    let name = localization.format(MessageId::ImportTetherSettingName, &args);
    let name_args = MessageArgs::new().with("name", name.as_str());
    let fixed_hint = localization.format(MessageId::ImportTetherSettingFixedHint, &name_args);
    let mut chosen = None;
    // Keeps the name next to its value if the row wraps.
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        if let Some(key) = short_name_key(kind) {
            let args = MessageArgs::new().with("kind", key);
            ui.weak(localization.format(MessageId::ImportTetherSettingShortName, &args));
        }
        let is_enabled = !setting.is_fixed && !setting.choices.is_empty();
        ui.add_enabled_ui(is_enabled, |ui| {
            egui::ComboBox::from_id_salt(kind)
                .selected_text(text)
                .width(56.0)
                .show_ui(ui, |ui| {
                    for choice in &setting.choices {
                        let is_current = *choice == setting.value;
                        let text = setting_value_text(kind, choice, localization);
                        if ui.selectable_label(is_current, text).clicked() && !is_current {
                            chosen = Some(choice);
                        }
                    }
                })
                .response
                .on_hover_text(name)
                .on_disabled_hover_text(fixed_hint);
        });
    });
    if let Some(value) = chosen {
        camera.change_setting(kind, value);
    }
}

fn ui_capture_button(
    ui: &mut egui::Ui,
    camera: &ConnectedCamera,
    shortcut: Option<&str>,
    localization: &Localizer,
) -> bool {
    let text = if camera.is_capturing() {
        localization.text(MessageId::ImportTetherCapturing)
    } else {
        localization.text(MessageId::ImportTetherCapture)
    };
    let button = egui::Button::new(text).min_size(vec2(84.0, 26.0));
    let button = ui.add_enabled(camera.is_ready() && !camera.is_capturing(), button);
    let take_photo = localization.text(MessageId::ImportTetherTakePhoto);
    let hint = shortcut.unwrap_or(take_photo.as_str());
    button.on_hover_text(hint).clicked()
}

fn ui_camera(
    ui: &mut egui::Ui,
    camera: &ConnectedCamera,
    shortcut: Option<&str>,
    localization: &Localizer,
) -> Option<CameraAction> {
    let mut action = None;
    ui.horizontal_wrapped(|ui| {
        if ui_capture_button(ui, camera, shortcut, localization) {
            action = Some(CameraAction::Capture);
        }
        let info = camera.info();
        let firmware = info.firmware.map(|version| {
            let args = MessageArgs::new().with("version", version.as_str());
            localization.format(MessageId::ImportTetherFirmware, &args)
        });
        let unknown = localization.text(MessageId::ImportTetherFirmwareUnknown);
        ui.strong(info.model)
            .on_hover_text(firmware.as_deref().unwrap_or(unknown.as_str()));
        if camera.is_ready() {
            for setting in camera.settings() {
                ui_setting(ui, camera, &setting, localization);
            }
            let mut is_live = camera.is_live();
            if ui
                .toggle_value(
                    &mut is_live,
                    localization.text(MessageId::ImportTetherLiveView),
                )
                .clicked()
            {
                action = Some(CameraAction::LiveView(is_live));
            }
        } else {
            ui.spinner();
            ui.weak(localization.text(MessageId::ImportTetherConnecting));
        }
        if ui
            .button(localization.text(MessageId::ImportTetherDisconnect))
            .clicked()
        {
            action = Some(CameraAction::Disconnect);
        }
        if let Some(problem) = camera.problem() {
            // A raw diagnostic of the camera, not app-owned text.
            ui.colored_label(ui.visuals().error_fg_color, problem);
        }
    });
    action
}

impl LumenarkApp {
    pub(crate) fn ui_tether_button(&mut self, ui: &mut egui::Ui) {
        let text = self
            .localization
            .text(MessageId::ImportTetherSessionEllipsis);
        let button = egui::Button::new(text);
        let button = ui.add_sized([ui.available_width(), 22.0], button);
        let hint = self.localization.text(MessageId::ImportTetherButtonHint);
        if button.on_hover_text(hint).clicked() {
            self.open_tether_dialog();
        }
    }

    fn open_tether_dialog(&mut self) {
        let settings = &mut self.settings.tether;
        if settings.folder.is_empty()
            && let Some(folders) = directories::UserDirs::new()
            && let Some(pictures) = folders.picture_dir()
        {
            settings.folder = pictures.display().to_string();
        }
        self.tether.dialog = Some(StartDialog {
            name: default_session_name(),
            library_folder: FolderChoice::new(self.library.folder_for_import()),
            library_error: check_library().err(),
            ..StartDialog::default()
        });
    }

    pub(crate) fn ui_tether_dialogs(&mut self, ctx: &egui::Context) {
        let templates = self.library.library.custom_templates();
        let presets = (&self.preset_store, &mut self.import_presets, templates);
        let localization = Arc::clone(&self.localization);
        let localization = localization.as_ref();
        if let Some(dialog) = &mut self.tether.new_photo_dialog {
            match dialog.ui(ctx, presets, localization) {
                Some(Answer::Ok) => self.change_next_photos(),
                Some(Answer::Cancel) => self.tether.new_photo_dialog = None,
                None => {}
            }
        } else if let Some(dialog) = &mut self.tether.dialog {
            let folders = Rc::clone(&self.library.folders);
            let shows_photos = &mut self.settings.watch.shows_photos;
            let settings = &mut self.settings.tether;
            dialog.project_files.update(
                &self.library.library,
                self.catalog.as_ref(),
                dialog.library_folder.folder,
                |project| project.originals().display().to_string(),
            );
            match dialog.ui(ctx, settings, shows_photos, &folders, presets, localization) {
                Some(Answer::Ok) => {
                    if let Err(e) = self.start_session(ctx)
                        && let Some(dialog) = &mut self.tether.dialog
                    {
                        dialog.error = Some(import_service_error(
                            localization,
                            MessageId::TechnicalDetails,
                            &e,
                        ));
                    }
                }
                Some(Answer::Cancel) => self.tether.dialog = None,
                None => {}
            }
        }
    }

    fn start_session(&mut self, ctx: &egui::Context) -> Result<(), ServiceError> {
        let Some(dialog) = &self.tether.dialog else {
            return Ok(());
        };
        let settings = &self.settings.tether;
        let new_photos = dialog.new_photos.clone();
        let adjustments = new_photos.adjustments(&self.preset_store)?;
        let parent = dialog.project_files.choice(&settings.folder);
        let parent = Path::new(parent.trim());
        project_files::prepare(self.catalog.as_ref(), parent)?;
        let folder = SessionFolder::create(parent, &dialog.name, settings.subfolders)?;
        let new_folder = dialog.library_folder.new_name();
        // The new folder does not exist yet.
        let place = match dialog.library_folder.folder {
            Some(id) if new_folder.is_none() => Place::Folder(id),
            _ => Place::AllPhotos,
        };
        let options = ImportOptions {
            source: ImportSource::Folder(folder.path().to_path_buf()),
            include_subfolders: true,
            selection: None,
            destination: None,
            folder: dialog.library_folder.folder,
            new_folder,
            recreate_folders: false,
            template: self.settings.description_template.clone(),
            combines_pairs: settings.combines_pairs,
            adjustments,
            keywords: new_photos.keywords(),
            custom_template: new_photos.custom_template,
            duplicates: Default::default(),
            comparison: Default::default(),
        };
        let watch = WatchOptions {
            imports_existing: false,
            copies_previous: new_photos.edits == StartingEdits::Previous,
            has_complete_files: true,
        };
        let path = folder.path().to_path_buf();
        let on_photo = self.import_new_photos(ctx, path, options, watch, place)?;
        let on_change = {
            let ctx = ctx.clone();
            move || ctx.request_repaint()
        };
        let args = MessageArgs::new().with("name", folder.name());
        self.show_message(MessageId::ImportTetherSessionStarted, &args);
        self.tether.dialog = None;
        self.tether.session = Some(Session {
            tethering: Tethering::start(folder, on_photo, on_change),
            new_photos,
            is_ending: false,
            picture: None,
            main_camera: 0,
        });
        Ok(())
    }

    fn change_next_photos(&mut self) {
        let localization = Arc::clone(&self.localization);
        let (Some(dialog), Some(session)) =
            (&mut self.tether.new_photo_dialog, &mut self.tether.session)
        else {
            return;
        };
        match dialog.choice.options(&self.preset_store) {
            Ok(options) => {
                self.watch.change_new_photos(options);
                session.new_photos = dialog.choice.clone();
                self.tether.new_photo_dialog = None;
            }
            Err(e) => {
                dialog.error = Some(import_service_error(
                    localization.as_ref(),
                    MessageId::TechnicalDetails,
                    &e,
                ));
            }
        }
    }

    /// Notice lost cameras and the end of the session.
    pub(crate) fn handle_tethering(&mut self, ctx: &egui::Context) {
        let Some(session) = &mut self.tether.session else {
            return;
        };
        let lost = session.tethering.remove_lost();
        let count = session.tethering.cameras().len();
        session.main_camera = session.main_camera.min(count.saturating_sub(1));
        if session.is_ending && session.tethering.has_ended() {
            self.tether.session = None;
            self.tether.new_photo_dialog = None;
            self.watch.finish();
        } else {
            // Notices if a thread ended without telling.
            let wait = if session.is_ending { 100 } else { 2000 };
            ctx.request_repaint_after(Duration::from_millis(wait));
        }
        for (model, problem) in lost {
            let error = std::io::Error::other(problem);
            // The raw diagnostic and its log stay as they were; only the
            // app-owned assembly of the status text is localized.
            tracing::error!(error = %error, "{model}");
            let details = error.to_string();
            let args = MessageArgs::new()
                .with("model", model.as_str())
                .with(TECHNICAL_DETAILS, details.as_str());
            let status = StatusMessage::localized(
                &self.localization,
                MessageId::ImportTetherCameraLost,
                &args,
                true,
            );
            self.show_status_message(status);
        }
    }

    pub(crate) fn handle_capture_shortcut(&mut self, ctx: &egui::Context) {
        let Some(session) = &self.tether.session else {
            return;
        };
        if self
            .settings
            .shortcuts
            .consume(ShortcutAction::Capture, ctx)
            && let Some(camera) = session.tethering.cameras().get(session.main_camera)
            && camera.is_ready()
            && !camera.is_capturing()
        {
            camera.capture();
        }
    }

    fn apply_camera_action(&mut self, index: usize, action: &CameraAction) {
        let Some(session) = &mut self.tether.session else {
            return;
        };
        let cameras = session.tethering.cameras();
        match action {
            CameraAction::Capture => {
                cameras[index].capture();
                session.main_camera = index;
            }
            CameraAction::LiveView(is_live) => {
                // There is only space for one.
                for (other, camera) in cameras.iter().enumerate() {
                    if other != index && camera.is_live() {
                        camera.show_live_view(false);
                    }
                }
                cameras[index].show_live_view(*is_live);
                session.main_camera = index;
                session.picture = None;
            }
            CameraAction::Disconnect => session.tethering.disconnect(index),
        }
    }

    /// Render the cameras and their settings below the photos.
    pub(crate) fn ui_tether_panel(&mut self, ui: &mut egui::Ui) {
        if self.tether.session.is_none() {
            return;
        }
        let panel = egui::Panel::bottom("tethering").resizable(false);
        show_panel(ui, panel, !self.is_focused(), |ui| {
            ui.add_space(4.0);
            self.ui_cameras(ui);
            ui.add_space(4.0);
        });
    }

    fn ui_cameras(&mut self, ui: &mut egui::Ui) {
        let localization = Arc::clone(&self.localization);
        let localization = localization.as_ref();
        let capture_hint = self.settings.shortcuts.localized_hint(
            localization,
            MessageId::ImportTetherTakePhoto,
            ShortcutAction::Capture,
        );
        let Some(session) = &mut self.tether.session else {
            return;
        };
        if session.is_ending {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(localization.text(MessageId::ImportTetherSaving));
            });
            return;
        }
        let mut action = None;
        for (index, camera) in session.tethering.cameras().iter().enumerate() {
            let shortcut = (index == session.main_camera).then_some(capture_hint.as_str());
            ui.push_id(index, |ui| {
                if let Some(new) = ui_camera(ui, camera, shortcut, localization) {
                    action = Some((index, new));
                }
            });
        }
        let available = session.tethering.available();
        let mut connected = None;
        ui.horizontal_wrapped(|ui| {
            match available {
                Ok(cameras) => {
                    if cameras.is_empty() && session.tethering.cameras().is_empty() {
                        ui.spinner();
                        ui.label(localization.text(MessageId::ImportTetherConnectHint));
                    }
                    for camera in cameras {
                        let args = MessageArgs::new().with("model", camera.model.as_str());
                        let text = localization.format(MessageId::ImportTetherConnectCamera, &args);
                        if ui.button(text).clicked() {
                            connected = Some(camera);
                        }
                    }
                }
                Err(e) => {
                    let text = tether_error_text(localization, &e);
                    ui.colored_label(ui.visuals().error_fg_color, text);
                }
            }
            let hint = localization.text(MessageId::ImportTetherNextPhotosHint);
            if ui
                .button(localization.text(MessageId::ImportTetherNextPhotosEllipsis))
                .on_hover_text(hint)
                .clicked()
            {
                self.tether.new_photo_dialog = Some(NewPhotoDialog {
                    choice: session.new_photos.clone(),
                    error: None,
                });
            }
            if ui
                .button(localization.text(MessageId::ImportTetherEndSession))
                .clicked()
            {
                session.tethering.end();
                session.is_ending = true;
            }
        });
        if let Some(camera) = connected {
            session.tethering.connect(camera);
        }
        if let Some((index, action)) = action {
            self.apply_camera_action(index, &action);
        }
    }

    /// Render what a camera sees.
    pub(crate) fn ui_live_view(&mut self, ui: &mut egui::Ui) {
        let Some((index, camera)) = self.tether.live_camera() else {
            return;
        };
        let localization = Arc::clone(&self.localization);
        let localization = localization.as_ref();
        let mut action = None;
        ui.horizontal(|ui| {
            let model = camera.info().model;
            let args = MessageArgs::new().with("model", model.as_str());
            ui.strong(localization.format(MessageId::ImportTetherLiveViewOf, &args));
            if ui
                .button(localization.text(MessageId::ImportTetherCloseLiveView))
                .clicked()
            {
                action = Some(CameraAction::LiveView(false));
            }
        });
        let frame = camera.frame();
        if let Some(session) = &mut self.tether.session
            && let Some(frame) = frame
        {
            let is_new =
                (session.picture.as_ref()).is_none_or(|(_, number)| *number != frame.number);
            if is_new {
                let image = egui::ColorImage::from_rgba_unmultiplied(frame.size, &frame.rgba);
                let options = egui::TextureOptions::LINEAR;
                match &mut session.picture {
                    Some((texture, number)) => {
                        texture.set(image, options);
                        *number = frame.number;
                    }
                    None => {
                        let texture = ui.ctx().load_texture("live view", image, options);
                        session.picture = Some((texture, frame.number));
                    }
                }
            }
            if let Some((texture, _)) = &session.picture {
                let image = egui::Image::new(texture)
                    .fit_to_exact_size(ui.available_size())
                    .maintain_aspect_ratio(true);
                ui.centered_and_justified(|ui| ui.add(image));
            }
        } else {
            ui.centered_and_justified(|ui| ui.spinner());
        }
        if let Some(action) = action {
            self.apply_camera_action(index, &action);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::localization::{
        CatalogEntry, CatalogMetadata, CatalogRegistry, Direction, Origin, Review, Technical,
        app_catalog_registry, app_message_registry,
    };

    /// A partial German catalog over the complete app registry, for
    /// re-rendering tests. Test fixtures live here, not in production catalogs.
    fn german_localizer() -> Localizer {
        let mut entries = app_catalog_registry().unwrap().entries().to_vec();
        let source = Box::leak(
            r#"# lumenark: tag = de
# lumenark: autonym = Deutsch
# lumenark: script = Latn
# lumenark: direction = ltr
# lumenark: origin = ai-assisted
# lumenark: review = unreviewed
# lumenark: technical = validated

import-tether-session-started = „{ $name }“ gestartet
import-tether-camera-lost = Kamera { $model }: { $technical-details }
import-tether-subfolders = { $subfolders ->
    [none] Keine Unterordner
    [by-hour] Ein Unterordner pro Stunde
   *[by-shot-number] Ein Unterordner pro 100 Aufnahmen
}
import-tether-error-disconnected = Die Verbindung zur Kamera wurde unterbrochen
error-photo-missing = Das Foto fehlt, oder seine Festplatte ist nicht verbunden
"#
            .to_string()
            .into_bytes()
            .into_boxed_slice(),
        );
        entries.push(CatalogEntry {
            metadata: CatalogMetadata {
                tag: "de".to_string(),
                autonym: "Deutsch".to_string(),
                script: "Latn".to_string(),
                variant: None,
                direction: Direction::Ltr,
                origin: Origin::AiAssisted,
                review: Review::Unreviewed,
                technical: Technical::Validated,
            },
            aliases: &[],
            source,
        });
        let registry = CatalogRegistry::new(entries).unwrap();
        Localizer::load(&registry, app_message_registry(), &["de"])
    }

    #[test]
    fn tether_messages_keep_their_exact_english_text() {
        let localization = Localizer::bootstrap();
        let cases: &[(MessageId, &str)] = &[
            (MessageId::ImportTetherFolderHint, "Folder for all sessions"),
            (
                MessageId::ImportTetherMissingLibrary,
                "Install libgphoto2 first",
            ),
            (
                MessageId::ImportTetherMissingSessionName,
                "Enter a name for the session first",
            ),
            (
                MessageId::ImportTetherMissingFolder,
                "Choose where to save the photos first",
            ),
            (
                MessageId::ImportTetherInstallMacos,
                "Install it with Homebrew: brew install libgphoto2",
            ),
            (
                MessageId::ImportTetherInstallLinux,
                "Install the package libgphoto2 (Fedora) or libgphoto2-6 (Debian and Ubuntu)",
            ),
            (
                MessageId::ImportTetherLibraryMissing,
                "Controlling cameras needs the free library libgphoto2, which was not found.",
            ),
            (
                MessageId::ImportTetherErrorInUse,
                "Another program uses the camera. Close programs that show its photos",
            ),
            (
                MessageId::ImportTetherErrorDisconnected,
                "The connection to the camera was lost",
            ),
            (MessageId::ImportTetherErrorBusy, "The camera is busy"),
            (
                MessageId::ImportTetherErrorNotSupported,
                "The camera does not support this",
            ),
            (MessageId::ImportTetherCheckAgain, "Check again"),
            (
                MessageId::ImportTetherWatchWorks,
                "“Watch a folder…” works without it.",
            ),
            (
                MessageId::ImportTetherDescription,
                "The photos of a session are saved in a folder of their own, and imported.",
            ),
            (MessageId::ImportTetherSessionLabel, "Session"),
            (
                MessageId::ImportTetherSessionNameHint,
                "Name of the session",
            ),
            (MessageId::ImportTetherSaveFolderIn, "Save its folder in"),
            (
                MessageId::ImportTetherSessionExists,
                "This session exists already, and is continued.",
            ),
            (MessageId::ImportTetherSessionTitle, "Tethered session"),
            (MessageId::ImportTetherStartSession, "Start session"),
            (MessageId::ImportTetherNextPhotosTitle, "Next photos"),
            (
                MessageId::ImportTetherNextPhotosDescription,
                "What the next photos of this session get when they are imported.",
            ),
            (MessageId::ImportTetherUseForNext, "Use for next photos"),
            (MessageId::ImportTetherCapturing, "Capturing…"),
            (MessageId::ImportTetherCapture, "Capture"),
            (MessageId::ImportTetherTakePhoto, "Take a photo"),
            (MessageId::ImportTetherFirmwareUnknown, "Firmware not known"),
            (MessageId::ImportTetherLiveView, "Live view"),
            (MessageId::ImportTetherConnecting, "Connecting…"),
            (MessageId::ImportTetherDisconnect, "Disconnect"),
            (MessageId::ImportTetherSessionEllipsis, "Tethered session…"),
            (
                MessageId::ImportTetherButtonHint,
                "Control a camera that is connected by USB, and import its photos at once",
            ),
            (MessageId::ImportTetherSaving, "Saving the last photos…"),
            (
                MessageId::ImportTetherConnectHint,
                "Connect a camera with a USB cable, and switch it on.",
            ),
            (
                MessageId::ImportTetherNextPhotosHint,
                "Choose the edits and keywords that the next photos get",
            ),
            (MessageId::ImportTetherNextPhotosEllipsis, "Next photos…"),
            (MessageId::ImportTetherEndSession, "End session"),
            (MessageId::ImportTetherCloseLiveView, "Close live view"),
        ];
        for (id, expected) in cases {
            assert_eq!(localization.text(*id), *expected, "{}", id.as_str());
        }

        let args = MessageArgs::new().with("name", "Studio");
        assert_eq!(
            localization.format(MessageId::ImportTetherSessionStarted, &args),
            "Started “Studio”"
        );
        let args = MessageArgs::new().with("version", "1.2.3");
        assert_eq!(
            localization.format(MessageId::ImportTetherFirmware, &args),
            "Firmware 1.2.3"
        );
        let args = MessageArgs::new().with("name", "Aperture");
        assert_eq!(
            localization.format(MessageId::ImportTetherSettingFixedHint, &args),
            "Aperture, chosen by the camera"
        );
        let args = MessageArgs::new().with("model", "EOS R5");
        assert_eq!(
            localization.format(MessageId::ImportTetherConnectCamera, &args),
            "Connect EOS R5"
        );
        assert_eq!(
            localization.format(MessageId::ImportTetherLiveViewOf, &args),
            "Live view of EOS R5"
        );
        let args = MessageArgs::new()
            .with("model", "EOS R5")
            .with(TECHNICAL_DETAILS, "raw diagnostic");
        assert_eq!(
            localization.format(MessageId::ImportTetherCameraLost, &args),
            "EOS R5: raw diagnostic"
        );
        let args = MessageArgs::new().with(TECHNICAL_DETAILS, "not found");
        assert_eq!(
            localization.format(MessageId::ImportTetherErrorLibraryMissing, &args),
            "libgphoto2 is not installed: not found"
        );
    }

    #[test]
    fn select_keys_map_every_choice_to_its_own_variant() {
        let localization = Localizer::bootstrap();
        for (subfolders, expected) in [
            (SessionSubfolders::None, "No subfolders"),
            (SessionSubfolders::ByHour, "A subfolder for each hour"),
            (
                SessionSubfolders::ByShotNumber,
                "A subfolder for every 100 shots",
            ),
        ] {
            let args = MessageArgs::new().with("subfolders", subfolders_key(subfolders));
            assert_eq!(
                localization.format(MessageId::ImportTetherSubfolders, &args),
                expected
            );
        }
        for (kind, expected) in [
            (SettingKind::ShutterSpeed, "Shutter speed"),
            (SettingKind::Aperture, "Aperture"),
            (SettingKind::Iso, "ISO"),
            (SettingKind::ExposureCompensation, "Exposure compensation"),
            (SettingKind::WhiteBalance, "White balance"),
            (SettingKind::FocusMode, "Focus mode"),
            (SettingKind::Storage, "Save photos on"),
        ] {
            let args = MessageArgs::new().with("kind", setting_kind_key(kind));
            assert_eq!(
                localization.format(MessageId::ImportTetherSettingName, &args),
                expected
            );
        }
        for (kind, expected) in [
            (SettingKind::Iso, "ISO"),
            (SettingKind::ExposureCompensation, "±"),
            (SettingKind::WhiteBalance, "WB"),
            (SettingKind::FocusMode, "Focus"),
            (SettingKind::Storage, "Save on"),
        ] {
            let key = short_name_key(kind).unwrap();
            let args = MessageArgs::new().with("kind", key);
            assert_eq!(
                localization.format(MessageId::ImportTetherSettingShortName, &args),
                expected
            );
        }
        assert_eq!(short_name_key(SettingKind::ShutterSpeed), None);
        assert_eq!(short_name_key(SettingKind::Aperture), None);
        for (value, expected) in [
            ("Internal RAM", "This computer only"),
            ("Memory card", "Also the memory card"),
        ] {
            assert_eq!(
                setting_value_text(SettingKind::Storage, value, &localization),
                expected
            );
        }
        // Unknown camera values and non-storage values stay as they are.
        assert_eq!(
            setting_value_text(SettingKind::Storage, "Other", &localization),
            "Other"
        );
        assert_eq!(
            setting_value_text(SettingKind::Aperture, "2.8", &localization),
            "f/2.8"
        );
        assert_eq!(
            setting_value_text(SettingKind::Iso, "100", &localization),
            "100"
        );
    }

    #[test]
    fn structured_tether_errors_map_and_raw_diagnostics_stay_raw() {
        let localization = Localizer::bootstrap();
        // Every variant keeps its exact previous English output.
        for error in [
            TetherError::LibraryMissing("not found".to_string()),
            TetherError::InUse,
            TetherError::Disconnected,
            TetherError::Busy,
            TetherError::NotSupported,
            TetherError::Other("raw diagnostic".to_string()),
        ] {
            assert_eq!(
                tether_error_text(&localization, &error),
                error.to_string(),
                "{error:?}"
            );
        }
        assert_eq!(
            tether_error_text(&localization, &TetherError::InUse),
            "Another program uses the camera. Close programs that show its photos"
        );
        assert_eq!(
            tether_error_text(&localization, &TetherError::Other("raw".to_string())),
            "raw"
        );

        // A known variant re-renders in another catalog; raw stays raw.
        let german = german_localizer();
        assert_eq!(
            tether_error_text(&german, &TetherError::Disconnected),
            "Die Verbindung zur Kamera wurde unterbrochen"
        );
        assert_eq!(
            tether_error_text(&german, &TetherError::Other("raw".to_string())),
            "raw"
        );
    }

    #[test]
    fn cached_errors_and_statuses_rerender_with_owned_arguments() {
        let english = Localizer::bootstrap();
        let german = german_localizer();

        let name = String::from("Studio");
        let args = MessageArgs::new().with("name", name.as_str());
        let mut status = StatusMessage::localized(
            &english,
            MessageId::ImportTetherSessionStarted,
            &args,
            false,
        );
        drop(args);
        drop(name);
        assert_eq!(status.text(), "Started “Studio”");
        status.reload(&german);
        assert_eq!(status.text(), "„Studio“ gestartet");

        let args = MessageArgs::new()
            .with("model", "EOS R5")
            .with(TECHNICAL_DETAILS, "raw diagnostic");
        let mut status =
            StatusMessage::localized(&english, MessageId::ImportTetherCameraLost, &args, true);
        assert_eq!(status.text(), "EOS R5: raw diagnostic");
        status.reload(&german);
        // The raw diagnostic is not translated, only the wrapper is.
        assert_eq!(status.text(), "Kamera EOS R5: raw diagnostic");

        // Dialog errors map structured service errors and keep raw ones raw.
        let mut status = import_service_error(
            &english,
            MessageId::TechnicalDetails,
            &ServiceError::PhotoMissing,
        );
        assert_eq!(
            status.text(),
            "The photo is missing, or its drive is not connected"
        );
        status.reload(&german);
        assert_eq!(
            status.text(),
            "Das Foto fehlt, oder seine Festplatte ist nicht verbunden"
        );
        // Cancelled is now mapped; its English stays byte-identical. A deferred
        // transparent wrapper keeps the raw fallback.
        let (id, _) = crate::app::service_error_message(
            MessageId::TechnicalDetails,
            &ServiceError::Cancelled,
        );
        assert_eq!(id, MessageId::ErrorCancelled);
        let mapped = import_service_error(
            &english,
            MessageId::TechnicalDetails,
            &ServiceError::Cancelled,
        );
        assert_eq!(mapped.text(), "Cancelled");
        let raw = import_service_error(
            &english,
            MessageId::TechnicalDetails,
            &ServiceError::Io(std::io::Error::other("disk failure")),
        );
        assert_eq!(raw.text(), "disk failure");
    }

    #[test]
    fn stored_names_and_contract_keys_are_not_localized() {
        // The default session name is a stored value with an exact format.
        let name = default_session_name();
        let date = name.strip_prefix("Session ").unwrap();
        assert_eq!(date.len(), "YYYY-MM-DD".len());
        assert_eq!(&date[4..5], "-");
        assert_eq!(&date[7..8], "-");
        assert!(date.bytes().all(|b| b.is_ascii_digit() || b == b'-'));

        // A stored name passes through every catalog verbatim.
        let german = german_localizer();
        let args = MessageArgs::new().with("name", name.as_str());
        let text = german.format(MessageId::ImportTetherSessionStarted, &args);
        assert!(text.contains(name.as_str()), "{text}");

        // The app-side select keys are stable and cover every service variant.
        assert_eq!(subfolders_key(SessionSubfolders::None), "none");
        assert_eq!(subfolders_key(SessionSubfolders::ByHour), "by-hour");
        assert_eq!(
            subfolders_key(SessionSubfolders::ByShotNumber),
            "by-shot-number"
        );
        for kind in SettingKind::ALL {
            assert!(!setting_kind_key(kind).is_empty());
        }

        // Selects re-render in another catalog.
        let args = MessageArgs::new().with("subfolders", subfolders_key(SessionSubfolders::ByHour));
        assert_eq!(
            german.format(MessageId::ImportTetherSubfolders, &args),
            "Ein Unterordner pro Stunde"
        );
    }
}
