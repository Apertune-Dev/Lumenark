//! Taking photos with connected cameras: starting a session, the panel with the settings of the
//! cameras, and live view.

use std::path::Path;
use std::rc::Rc;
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
use crate::import::view::{FolderChoice, ui_folder_field};
use crate::import::watch::Presets;
use crate::library::sidebar::NodeTree;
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

impl TetherSettings {
    /// Render all choices, for the settings.
    pub(crate) fn ui(&mut self, ui: &mut egui::Ui) {
        self.ui_folder(ui);
        self.ui_pairs(ui);
    }

    fn ui_folder(&mut self, ui: &mut egui::Ui) {
        ui_folder_field(ui, &mut self.folder, "Folder for all sessions");
        egui::ComboBox::from_id_salt("session subfolders")
            .selected_text(self.subfolders.name())
            .width(ui.available_width())
            .show_ui(ui, |ui| {
                for subfolders in SessionSubfolders::ALL {
                    ui.selectable_value(&mut self.subfolders, subfolders, subfolders.name());
                }
            });
    }

    fn ui_pairs(&mut self, ui: &mut egui::Ui) {
        let hint = "The RAW and the JPEG file of a shot become one photo";
        ui.toggle(&mut self.combines_pairs, "Combine RAW and JPEG")
            .on_hover_text(hint);
    }
}

/// What the user chooses before a session.
#[derive(Default)]
struct StartDialog {
    name: String,
    library_folder: FolderChoice,
    new_photos: NewPhotoChoice,
    /// Why cameras cannot be controlled.
    library_error: Option<TetherError>,
    error: Option<String>,
}

/// Lets the user change what new photos get during a session.
struct NewPhotoDialog {
    choice: NewPhotoChoice,
    error: Option<String>,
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

impl StartDialog {
    fn missing_choice(&self, settings: &TetherSettings) -> Option<&'static str> {
        if self.library_error.is_some() {
            Some("Install libgphoto2 first")
        } else if self.name.trim().is_empty() {
            Some("Enter a name for the session first")
        } else if settings.folder.trim().is_empty() {
            Some("Choose where to save the photos first")
        } else if self.library_folder.has_missing_name() {
            Some("Enter a name for the new folder first")
        } else {
            None
        }
    }

    fn ui_library_error(&mut self, ui: &mut egui::Ui) {
        let Some(error) = &self.library_error else {
            return;
        };
        let how = if cfg!(target_os = "macos") {
            "Install it with Homebrew: brew install libgphoto2"
        } else {
            "Install the package libgphoto2 (Fedora) or libgphoto2-6 (Debian and Ubuntu)"
        };
        let color = ui.visuals().warn_fg_color;
        let text = "Controlling cameras needs the free library libgphoto2, which was not found.";
        ui.colored_label(color, text)
            .on_hover_text(error.to_string());
        ui.add(egui::Label::new(how).selectable(true));
        ui.horizontal_wrapped(|ui| {
            if ui.button("Check again").clicked() {
                self.library_error = check_library().err();
            }
            ui.weak("“Watch a folder…” works without it.");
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
    ) {
        self.ui_library_error(ui);
        ui.label("The photos of a session are saved in a folder of their own, and imported.");
        ui.add_space(8.0);
        ui.strong("Session");
        let field = egui::TextEdit::singleline(&mut self.name).hint_text("Name of the session");
        ui.add(field.desired_width(f32::INFINITY));
        ui.add_space(4.0);
        ui.label("Save its folder in");
        settings.ui_folder(ui);
        let folder = Path::new(settings.folder.trim());
        let name = self.name.trim();
        if !name.is_empty() && folder.is_absolute() && folder.join(name).is_dir() {
            ui.weak("This session exists already, and is continued.");
        }
        settings.ui_pairs(ui);
        ui.separator();
        self.library_folder.ui(ui, folders);
        ui.separator();
        self.new_photos
            .ui(ui, develop_presets, import_presets, templates, true);
        ui.separator();
        ui.toggle(shows_photos, "Show each new photo large");
    }

    fn ui(
        &mut self,
        ctx: &egui::Context,
        settings: &mut TetherSettings,
        shows_photos: &mut bool,
        folders: &NodeTree,
        presets: Presets,
    ) -> Option<Answer> {
        let mut answer = None;
        // The buttons stay visible in small windows.
        let max_height = (ctx.content_rect().height() - 110.0).max(100.0);
        let modal = egui::Modal::new(egui::Id::unique("tethered session")).show(ctx, |ui| {
            ui.set_width(440.0);
            ui.heading("Tethered session");
            let content = egui::ScrollArea::vertical().max_height(max_height);
            content.show(ui, |ui| {
                self.ui_choices(ui, settings, shows_photos, folders, presets);
            });
            if let Some(error) = &self.error {
                ui.colored_label(ui.visuals().error_fg_color, error);
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let missing = self.missing_choice(settings);
                let button = egui::Button::new("Start session");
                let button = ui.add_enabled(missing.is_none(), button);
                if button
                    .on_disabled_hover_text(missing.unwrap_or_default())
                    .clicked()
                {
                    answer = Some(Answer::Ok);
                }
                if ui.button("Cancel").clicked() {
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
    ) -> Option<Answer> {
        let mut answer = None;
        let modal = egui::Modal::new(egui::Id::unique("next photos")).show(ctx, |ui| {
            ui.set_width(400.0);
            ui.heading("Next photos");
            ui.label("What the next photos of this session get when they are imported.");
            ui.add_space(8.0);
            (self.choice).ui(ui, develop_presets, import_presets, templates, true);
            if let Some(error) = &self.error {
                ui.colored_label(ui.visuals().error_fg_color, error);
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.button("Use for next photos").clicked() {
                    answer = Some(Answer::Ok);
                }
                if ui.button("Cancel").clicked() {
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

fn setting_name(kind: SettingKind) -> &'static str {
    match kind {
        SettingKind::ShutterSpeed => "Shutter speed",
        SettingKind::Aperture => "Aperture",
        SettingKind::Iso => "ISO",
        SettingKind::ExposureCompensation => "Exposure compensation",
        SettingKind::WhiteBalance => "White balance",
        SettingKind::FocusMode => "Focus mode",
        SettingKind::Storage => "Save photos on",
    }
}

/// The name in front of a value that does not explain itself.
fn short_name(kind: SettingKind) -> Option<&'static str> {
    match kind {
        SettingKind::Iso => Some("ISO"),
        SettingKind::ExposureCompensation => Some("±"),
        SettingKind::WhiteBalance => Some("WB"),
        SettingKind::FocusMode => Some("Focus"),
        SettingKind::Storage => Some("Save on"),
        _ => None,
    }
}

fn ui_setting(ui: &mut egui::Ui, camera: &ConnectedCamera, setting: &Setting) {
    let kind = setting.kind;
    let text = setting_text(kind, &setting.value);
    let mut chosen = None;
    // Keeps the name next to its value if the row wraps.
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        if let Some(name) = short_name(kind) {
            ui.weak(name);
        }
        let is_enabled = !setting.is_fixed && !setting.choices.is_empty();
        ui.add_enabled_ui(is_enabled, |ui| {
            egui::ComboBox::from_id_salt(kind)
                .selected_text(text)
                .width(56.0)
                .show_ui(ui, |ui| {
                    for choice in &setting.choices {
                        let is_current = *choice == setting.value;
                        let text = setting_text(kind, choice);
                        if ui.selectable_label(is_current, text).clicked() && !is_current {
                            chosen = Some(choice);
                        }
                    }
                })
                .response
                .on_hover_text(setting_name(kind))
                .on_disabled_hover_text(format!("{}, chosen by the camera", setting_name(kind)));
        });
    });
    if let Some(value) = chosen {
        camera.change_setting(kind, value);
    }
}

fn ui_capture_button(ui: &mut egui::Ui, camera: &ConnectedCamera, shortcut: Option<&str>) -> bool {
    let text = if camera.is_capturing() {
        "Capturing…"
    } else {
        "Capture"
    };
    let button = egui::Button::new(text).min_size(vec2(84.0, 26.0));
    let button = ui.add_enabled(camera.is_ready() && !camera.is_capturing(), button);
    let hint = shortcut.unwrap_or("Take a photo");
    button.on_hover_text(hint).clicked()
}

fn ui_camera(
    ui: &mut egui::Ui,
    camera: &ConnectedCamera,
    shortcut: Option<&str>,
) -> Option<CameraAction> {
    let mut action = None;
    ui.horizontal_wrapped(|ui| {
        if ui_capture_button(ui, camera, shortcut) {
            action = Some(CameraAction::Capture);
        }
        let info = camera.info();
        let firmware = info.firmware.map(|version| format!("Firmware {version}"));
        ui.strong(info.model)
            .on_hover_text(firmware.as_deref().unwrap_or("Firmware not known"));
        if camera.is_ready() {
            for setting in camera.settings() {
                ui_setting(ui, camera, &setting);
            }
            let mut is_live = camera.is_live();
            if ui.toggle_value(&mut is_live, "Live view").clicked() {
                action = Some(CameraAction::LiveView(is_live));
            }
        } else {
            ui.spinner();
            ui.weak("Connecting…");
        }
        if ui.button("Disconnect").clicked() {
            action = Some(CameraAction::Disconnect);
        }
        if let Some(problem) = camera.problem() {
            ui.colored_label(ui.visuals().error_fg_color, problem);
        }
    });
    action
}

impl LumenarkApp {
    pub(crate) fn ui_tether_button(&mut self, ui: &mut egui::Ui) {
        let button = egui::Button::new("Tethered session…");
        let button = ui.add_sized([ui.available_width(), 22.0], button);
        let hint = "Control a camera that is connected by USB, and import its photos at once";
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
            name: chrono::Local::now().format("Session %Y-%m-%d").to_string(),
            library_folder: FolderChoice::new(self.library.folder_for_import()),
            library_error: check_library().err(),
            ..StartDialog::default()
        });
    }

    pub(crate) fn ui_tether_dialogs(&mut self, ctx: &egui::Context) {
        let templates = self.library.library.custom_templates();
        let presets = (&self.preset_store, &mut self.import_presets, templates);
        if let Some(dialog) = &mut self.tether.new_photo_dialog {
            match dialog.ui(ctx, presets) {
                Some(Answer::Ok) => self.change_next_photos(),
                Some(Answer::Cancel) => self.tether.new_photo_dialog = None,
                None => {}
            }
        } else if let Some(dialog) = &mut self.tether.dialog {
            let folders = Rc::clone(&self.library.folders);
            let shows_photos = &mut self.settings.watch.shows_photos;
            let settings = &mut self.settings.tether;
            match dialog.ui(ctx, settings, shows_photos, &folders, presets) {
                Some(Answer::Ok) => {
                    if let Err(e) = self.start_session(ctx)
                        && let Some(dialog) = &mut self.tether.dialog
                    {
                        dialog.error = Some(e.to_string());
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
        let parent = Path::new(settings.folder.trim());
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
        self.show_status(format!("Started “{}”", folder.name()));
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
            Err(e) => dialog.error = Some(e.to_string()),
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
            self.show_error(&model, &std::io::Error::other(problem));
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
        let shortcuts = &self.settings.shortcuts;
        let capture_hint = shortcuts.hint("Take a photo", ShortcutAction::Capture);
        let Some(session) = &mut self.tether.session else {
            return;
        };
        if session.is_ending {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label("Saving the last photos…");
            });
            return;
        }
        let mut action = None;
        for (index, camera) in session.tethering.cameras().iter().enumerate() {
            let shortcut = (index == session.main_camera).then_some(capture_hint.as_str());
            ui.push_id(index, |ui| {
                if let Some(new) = ui_camera(ui, camera, shortcut) {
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
                        ui.label("Connect a camera with a USB cable, and switch it on.");
                    }
                    for camera in cameras {
                        let text = format!("Connect {}", camera.model);
                        if ui.button(text).clicked() {
                            connected = Some(camera);
                        }
                    }
                }
                Err(e) => {
                    ui.colored_label(ui.visuals().error_fg_color, e.to_string());
                }
            }
            let hint = "Choose the edits and keywords that the next photos get";
            if ui.button("Next photos…").on_hover_text(hint).clicked() {
                self.tether.new_photo_dialog = Some(NewPhotoDialog {
                    choice: session.new_photos.clone(),
                    error: None,
                });
            }
            if ui.button("End session").clicked() {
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
        let mut action = None;
        ui.horizontal(|ui| {
            ui.strong(format!("Live view of {}", camera.info().model));
            if ui.button("Close live view").clicked() {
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
