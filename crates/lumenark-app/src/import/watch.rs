//! Watching a folder and showing its new photos.

use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use eframe::egui;
use lumenark_core::CustomMetadataTemplate;
use lumenark_core::ImageId;
use lumenark_services::{
    Destination, DevelopPreset, FailedFile, ImportOptions, ImportPreset, ImportSource, Place,
    PresetStore, ServiceError, StartingEdits, WatchOptions, WatchUpdate, WatchedFolder,
};
use serde::{Deserialize, Serialize};

use crate::app::{LumenarkApp, Module};
use crate::controls::segmented;
use crate::import::presets::NewPhotoChoice;
use crate::import::ui_files;
use crate::import::view::{FolderChoice, ui_folder_field};
use crate::library::sidebar::NodeTree;
use crate::library::view::photo_count;
use crate::toggle::ToggleUi;

/// Choices that are suggested the next time.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct WatchSettings {
    pub folder: String,
    pub include_subfolders: bool,
    /// Copy files to `destination` instead of leaving them where they are.
    pub copies_files: bool,
    pub destination: String,
    pub by_date: bool,
    pub combines_pairs: bool,
    /// Show each new photo large.
    pub shows_photos: bool,
}

impl Default for WatchSettings {
    fn default() -> Self {
        Self {
            folder: String::new(),
            include_subfolders: true,
            copies_files: false,
            destination: String::new(),
            by_date: false,
            combines_pairs: true,
            shows_photos: true,
        }
    }
}

impl WatchSettings {
    /// Render the choices for the folder with new photos.
    pub(crate) fn ui_source(&mut self, ui: &mut egui::Ui) {
        ui_folder_field(ui, &mut self.folder, "Folder with new photos");
        ui.toggle(&mut self.include_subfolders, "Include subfolders");
        let hint = "The RAW and the JPEG file of a shot become one photo";
        ui.toggle(&mut self.combines_pairs, "Combine RAW and JPEG")
            .on_hover_text(hint);
    }

    /// Render the choices for what happens with the files.
    pub(crate) fn ui_files(&mut self, ui: &mut egui::Ui) {
        let choices = [
            (false, "Leave them where they are"),
            (true, "Copy them to a folder"),
        ];
        segmented(ui, &mut self.copies_files, &choices);
        ui.add_enabled_ui(self.copies_files, |ui| {
            ui_folder_field(ui, &mut self.destination, "Folder for the photos");
            let text = "Use subfolders for year, month, and day";
            ui.toggle(&mut self.by_date, text);
        });
    }

    pub(crate) fn ui_shows_photos(&mut self, ui: &mut egui::Ui) {
        ui.toggle(&mut self.shows_photos, "Show each new photo large");
    }
}

/// What the user chooses before watching.
#[derive(Default)]
struct WatchDialog {
    library_folder: FolderChoice,
    new_photos: NewPhotoChoice,
    imports_existing: bool,
    error: Option<String>,
}

enum Answer {
    Start,
    Cancel,
}

struct Running {
    watched: WatchedFolder,
    folder: PathBuf,
    /// Whether the photos come from a tethered session, which decides when to stop.
    is_session: bool,
    /// Photos that were added since the start.
    count: usize,
    failed: Vec<FailedFile>,
    problem: Option<String>,
    is_stopping: bool,
}

/// State of watching a folder.
#[derive(Default)]
pub(crate) struct Watch {
    dialog: Option<WatchDialog>,
    running: Option<Running>,
}

impl Watch {
    pub fn is_running(&self) -> bool {
        self.running.is_some()
    }

    pub fn stop(&mut self) {
        if let Some(running) = &mut self.running {
            running.watched.stop();
            running.is_stopping = true;
        }
    }

    /// Stop after importing the photos that are there already.
    #[cfg(not(windows))]
    pub fn finish(&mut self) {
        if let Some(running) = &mut self.running {
            running.watched.finish();
            running.is_stopping = true;
        }
    }

    #[cfg(not(windows))]
    pub fn change_new_photos(&self, options: lumenark_services::NewPhotoOptions) {
        if let Some(running) = &self.running {
            running.watched.change_new_photos(options);
        }
    }

    /// Prepare for the end of the app. Waits for the photo that is being imported, and for all
    /// photos of a session.
    pub fn end(&mut self) {
        if let Some(running) = self.running.take()
            && running.is_session
        {
            running.watched.finish_now();
        }
    }
}

pub(crate) type Presets<'a> = (
    &'a PresetStore<DevelopPreset>,
    &'a mut PresetStore<ImportPreset>,
    &'a [CustomMetadataTemplate],
);

impl WatchDialog {
    fn missing_choice(&self, settings: &WatchSettings) -> Option<&'static str> {
        if settings.folder.trim().is_empty() {
            Some("Choose the folder to watch first")
        } else if settings.copies_files && settings.destination.trim().is_empty() {
            Some("Choose the folder for the photos first")
        } else if self.library_folder.has_missing_name() {
            Some("Enter a name for the new folder first")
        } else {
            None
        }
    }

    fn ui_choices(
        &mut self,
        ui: &mut egui::Ui,
        settings: &mut WatchSettings,
        folders: &NodeTree,
        (develop_presets, import_presets, templates): Presets,
    ) {
        ui.label(
            "New photos in this folder are imported at once. Choose the folder where the \
                 software of your camera saves its photos.",
        );
        ui.add_space(8.0);
        ui.strong("Folder to watch");
        settings.ui_source(ui);
        ui.toggle(
            &mut self.imports_existing,
            "Import the photos that are there already",
        );
        ui.separator();
        ui.strong("Files");
        settings.ui_files(ui);
        ui.separator();
        self.library_folder.ui(ui, folders);
        ui.separator();
        self.new_photos
            .ui(ui, develop_presets, import_presets, templates, true);
        ui.separator();
        settings.ui_shows_photos(ui);
    }

    fn ui(
        &mut self,
        ctx: &egui::Context,
        settings: &mut WatchSettings,
        folders: &NodeTree,
        presets: Presets,
    ) -> Option<Answer> {
        let mut answer = None;
        // The buttons stay visible in small windows.
        let max_height = (ctx.content_rect().height() - 110.0).max(100.0);
        let modal = egui::Modal::new(egui::Id::unique("watch folder")).show(ctx, |ui| {
            ui.set_width(440.0);
            ui.heading("Watch a folder");
            let content = egui::ScrollArea::vertical().max_height(max_height);
            content.show(ui, |ui| self.ui_choices(ui, settings, folders, presets));
            if let Some(error) = &self.error {
                ui.colored_label(ui.visuals().error_fg_color, error);
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let missing = self.missing_choice(settings);
                let button = egui::Button::new("Start watching");
                let button = ui.add_enabled(missing.is_none(), button);
                if button
                    .on_disabled_hover_text(missing.unwrap_or_default())
                    .clicked()
                {
                    answer = Some(Answer::Start);
                }
                if ui.button("Cancel").clicked() {
                    answer = Some(Answer::Cancel);
                }
            });
        });
        answer.or_else(|| modal.should_close().then_some(Answer::Cancel))
    }
}

impl LumenarkApp {
    pub(crate) fn open_watch_dialog(&mut self) {
        self.watch.dialog = Some(WatchDialog {
            library_folder: FolderChoice::new(self.library.folder_for_import()),
            ..WatchDialog::default()
        });
    }

    pub(crate) fn ui_watch_dialog(&mut self, ctx: &egui::Context) {
        let Some(dialog) = &mut self.watch.dialog else {
            return;
        };
        let folders = Rc::clone(&self.library.folders);
        let templates = self.library.library.custom_templates();
        let presets = (&self.preset_store, &mut self.import_presets, templates);
        match dialog.ui(ctx, &mut self.settings.watch, &folders, presets) {
            Some(Answer::Start) => self.start_watching(ctx),
            Some(Answer::Cancel) => self.watch.dialog = None,
            None => {}
        }
    }

    fn start_watching(&mut self, ctx: &egui::Context) {
        let Some(dialog) = &mut self.watch.dialog else {
            return;
        };
        let settings = &self.settings.watch;
        let folder = PathBuf::from(settings.folder.trim());
        let destination = Destination {
            path: settings.destination.trim().into(),
            by_date: settings.by_date,
            remove_source: false,
        };
        let adjustments = match dialog.new_photos.adjustments(&self.preset_store) {
            Ok(adjustments) => adjustments,
            Err(e) => {
                dialog.error = Some(e.to_string());
                return;
            }
        };
        let new_folder = dialog.library_folder.new_name();
        // The new folder does not exist yet.
        let place = match dialog.library_folder.folder {
            Some(id) if new_folder.is_none() => Place::Folder(id),
            _ => Place::AllPhotos,
        };
        let options = ImportOptions {
            source: ImportSource::Folder(folder.clone()),
            include_subfolders: settings.include_subfolders,
            selection: None,
            destination: settings.copies_files.then_some(destination),
            folder: dialog.library_folder.folder,
            new_folder,
            recreate_folders: false,
            template: self.settings.description_template.clone(),
            combines_pairs: settings.combines_pairs,
            adjustments,
            keywords: dialog.new_photos.keywords(),
            custom_template: dialog.new_photos.custom_template,
            duplicates: Default::default(),
            comparison: Default::default(),
        };
        let watch = WatchOptions {
            imports_existing: dialog.imports_existing,
            copies_previous: dialog.new_photos.edits == StartingEdits::Previous,
            has_complete_files: false,
        };
        match self.import_new_photos(ctx, folder, options, watch, place) {
            Ok(_) => self.watch.dialog = None,
            Err(e) => {
                if let Some(dialog) = &mut self.watch.dialog {
                    dialog.error = Some(e.to_string());
                }
            }
        }
    }

    /// Import the photos that appear in a folder, and show them in `place`. Returns a function
    /// that tells about a new photo.
    pub(crate) fn import_new_photos(
        &mut self,
        ctx: &egui::Context,
        folder: PathBuf,
        options: ImportOptions,
        watch: WatchOptions,
        place: Place,
    ) -> Result<impl Fn() + Send + Sync + use<>, ServiceError> {
        let Some(catalog) = &self.catalog else {
            return Err(ServiceError::Cancelled);
        };
        let on_change = {
            let ctx = ctx.clone();
            move || ctx.request_repaint()
        };
        let watched = WatchedFolder::start(catalog, options, watch, on_change)?;
        let waker = watched.waker();
        if self.settings.watch.shows_photos {
            self.library.place = place;
            self.library.refresh();
        }
        self.show_status(format!("Watching {}", folder.display()));
        self.watch.running = Some(Running {
            watched,
            folder,
            is_session: watch.has_complete_files,
            count: 0,
            failed: Vec::new(),
            problem: None,
            is_stopping: false,
        });
        Ok(waker)
    }

    /// Show what the watched folder imported.
    pub(crate) fn handle_watched_photos(&mut self, ctx: &egui::Context) {
        let Some(running) = &self.watch.running else {
            return;
        };
        // Before reading the updates, so that none is lost.
        let has_ended = running.watched.has_ended();
        while let Some(update) =
            (self.watch.running.as_ref()).and_then(|running| running.watched.next_update())
        {
            self.show_watch_update(ctx, update);
        }
        if has_ended && let Some(running) = self.watch.running.take() {
            if running.is_stopping {
                let count = photo_count(running.count);
                self.show_status(if running.is_session {
                    format!("The session has ended: {count} added")
                } else {
                    format!("Stopped watching the folder: {count} added")
                });
            } else {
                let reason = std::io::Error::other("there was an internal error");
                self.show_error("Stopped watching the folder", &reason);
            }
        }
    }

    fn show_watch_update(&mut self, ctx: &egui::Context, update: WatchUpdate) {
        let Some(running) = &mut self.watch.running else {
            return;
        };
        running.count += update.added;
        running.failed = update.failed;
        running.problem = update.problem;
        if update.found_again > 0 {
            self.library.thumbnails.invalidate_all();
            self.missing_files.check();
        }
        if update.added + update.combined + update.found_again > 0 {
            self.refresh_catalog_info();
        }
        if !update.late_pairs.is_empty() {
            self.combine_pairs(ctx, &update.late_pairs);
            // Both photos were counted, but one of them is a part of the other now.
            let is_gone = |id: &&ImageId| {
                let catalog = self.catalog.as_ref();
                catalog.is_some_and(|catalog| catalog.get_image(**id).is_err())
            };
            let gone = update.late_pairs.iter().filter(is_gone).count();
            if let Some(running) = &mut self.watch.running {
                running.count = running.count.saturating_sub(gone);
            }
        }
        if update.added > 0 {
            let count = photo_count(update.added);
            self.show_status(format!("New photos: {count}"));
        }
        if let Some(id) = update.latest {
            self.show_new_photo(ctx, id);
        }
    }

    /// Show a photo large, unless that would disturb the user.
    fn show_new_photo(&mut self, ctx: &egui::Context, id: ImageId) {
        let is_busy = self.module != Module::Library
            || self.compare_active
            || self.import.is_choosing()
            || ctx.text_edit_focused()
            || self.is_any_pointer_down(ctx)
            || ctx.memory(|memory| memory.top_modal_layer().is_some());
        if is_busy || !self.settings.watch.shows_photos {
            return;
        }
        self.reload_library();
        if self.library.visible.contains(&id) {
            self.library.select_photo(id);
            self.loupe_active = true;
            self.open_from_library(ctx, id);
        }
    }

    /// Render the state in the status bar, from right to left.
    pub(crate) fn ui_watch_status(&mut self, ui: &mut egui::Ui) {
        let Some(running) = &self.watch.running else {
            return;
        };
        if running.is_stopping {
            ui.label("Stopping…");
            ui.ctx().request_repaint_after(Duration::from_millis(100));
            return;
        }
        // Notices if the thread ended without telling.
        ui.ctx().request_repaint_after(Duration::from_secs(5));
        // The session has a button of its own next to the cameras.
        let stops = !running.is_session && ui.small_button("Stop watching").clicked();
        ui.toggle(&mut self.settings.watch.shows_photos, "Show new photos")
            .on_hover_text("Show each new photo large while the Library is open");
        let error = ui.visuals().error_fg_color;
        if !running.failed.is_empty() {
            ui.colored_label(error, format!("{} not imported", running.failed.len()))
                .on_hover_ui(|ui| ui_files(ui, "Tried again automatically", &running.failed));
        }
        if let Some(problem) = &running.problem {
            ui.colored_label(error, "Watched folder not available")
                .on_hover_text(problem);
        }
        let name = running.folder.file_name().unwrap_or_default().display();
        let count = running.count;
        ui.label(if running.is_session {
            format!("{name}: {count} new")
        } else {
            format!("Watching {name}: {count} new")
        })
        .on_hover_text(running.folder.display().to_string());
        ui.separator();
        if stops {
            self.watch.stop();
        }
    }
}
