//! Watching a folder and showing its new photos.

use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use eframe::egui;
use lumenark_core::CustomMetadataTemplate;
use lumenark_core::ImageId;
use lumenark_services::{
    Destination, DevelopPreset, FailedFile, ImportOptions, ImportPreset, ImportSource, Place,
    PresetStore, ProjectPlace, ServiceError, StartingEdits, WatchOptions, WatchUpdate,
    WatchedFolder, export_folders_inside,
};
use serde::{Deserialize, Serialize};

use crate::app::{LumenarkApp, Module};
use crate::controls::segmented;
use crate::import::presets::NewPhotoChoice;
use crate::import::project_files::{self, ProjectFiles};
use crate::import::ui_files;
use crate::import::view::{FolderChoice, import_service_error, ui_folder_field_localized};
use crate::library::sidebar::NodeTree;
use crate::localization::{Localizer, MessageArgs, MessageId, StatusMessage, TECHNICAL_DETAILS};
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
    /// The same choices, but copying to the folder of a project.
    fn for_project(&self, project: &ProjectPlace) -> Self {
        Self {
            copies_files: true,
            destination: project.originals().display().to_string(),
            ..self.clone()
        }
    }

    /// Render the choices for the folder with new photos.
    pub(crate) fn ui_source(&mut self, ui: &mut egui::Ui, localization: &Localizer) {
        ui_folder_field_localized(
            ui,
            &mut self.folder,
            MessageId::ImportWatchFolderWithNewPhotos,
            localization,
        );
        ui.toggle(
            &mut self.include_subfolders,
            localization.text(MessageId::ImportIncludeSubfolders),
        );
        ui.toggle(
            &mut self.combines_pairs,
            localization.text(MessageId::ImportCombineRawJpeg),
        )
        .on_hover_text(localization.text(MessageId::ImportWatchCombineHint));
    }

    /// Render the choices for what happens with the files.
    pub(crate) fn ui_files(&mut self, ui: &mut egui::Ui, localization: &Localizer) {
        let leave = localization.text(MessageId::ImportLeaveFiles);
        let copy = localization.text(MessageId::ImportCopyToFolder);
        let choices = [(false, leave.as_str()), (true, copy.as_str())];
        segmented(ui, &mut self.copies_files, &choices);
        ui.add_enabled_ui(self.copies_files, |ui| {
            ui_folder_field_localized(
                ui,
                &mut self.destination,
                MessageId::ImportDestinationFolder,
                localization,
            );
            ui.toggle(
                &mut self.by_date,
                localization.text(MessageId::ImportByDate),
            );
        });
    }

    pub(crate) fn ui_shows_photos(&mut self, ui: &mut egui::Ui, localization: &Localizer) {
        ui.toggle(
            &mut self.shows_photos,
            localization.text(MessageId::ImportWatchShowEachLarge),
        );
    }
}

/// What the user chooses before watching.
#[derive(Default)]
struct WatchDialog {
    library_folder: FolderChoice,
    /// What happens with the files, if they are for a project with a folder on disk.
    project_files: ProjectFiles<WatchSettings>,
    new_photos: NewPhotoChoice,
    imports_existing: bool,
    /// The current start problem, retained for re-rendering.
    error: Option<StatusMessage>,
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
    /// Raw watch-service diagnostic, shown unchanged on hover.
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
    fn missing_choice(&self, settings: &WatchSettings) -> Option<MessageId> {
        let files = self.project_files.choice(settings);
        if settings.folder.trim().is_empty() {
            Some(MessageId::ImportWatchMissingFolder)
        } else if files.copies_files && files.destination.trim().is_empty() {
            Some(MessageId::ImportMissingDestination)
        } else if self.library_folder.has_missing_name() {
            Some(MessageId::ImportMissingFolderName)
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
        localization: &Localizer,
    ) {
        ui.label(localization.text(MessageId::ImportWatchDescription));
        ui.add_space(8.0);
        ui.strong(localization.text(MessageId::ImportWatchFolderToWatch));
        settings.ui_source(ui, localization);
        ui.toggle(
            &mut self.imports_existing,
            localization.text(MessageId::ImportWatchImportExisting),
        );
        ui.separator();
        ui.strong(localization.text(MessageId::SettingsFiles));
        let files = self.project_files.choice_mut(settings);
        files.ui_files(ui, localization);
        let files = self.project_files.choice(settings);
        if files.copies_files {
            let destination = &files.destination;
            self.project_files.ui_note(ui, destination, localization);
        }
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
        settings.ui_shows_photos(ui, localization);
    }

    fn ui(
        &mut self,
        ctx: &egui::Context,
        settings: &mut WatchSettings,
        folders: &NodeTree,
        presets: Presets,
        localization: &Localizer,
    ) -> Option<Answer> {
        if let Some(error) = &mut self.error {
            error.reload(localization);
        }
        let mut answer = None;
        // The buttons stay visible in small windows.
        let max_height = (ctx.content_rect().height() - 110.0).max(100.0);
        let modal = egui::Modal::new(egui::Id::unique("watch folder")).show(ctx, |ui| {
            ui.set_width(440.0);
            ui.heading(localization.text(MessageId::ImportWatchTitle));
            let content = egui::ScrollArea::vertical().max_height(max_height);
            content.show(ui, |ui| {
                self.ui_choices(ui, settings, folders, presets, localization)
            });
            if let Some(error) = &self.error {
                ui.colored_label(ui.visuals().error_fg_color, error.text());
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let missing = self.missing_choice(settings);
                let button = egui::Button::new(localization.text(MessageId::ImportWatchStart));
                let button = ui.add_enabled(missing.is_none(), button);
                let missing_text = missing.map(|id| localization.text(id)).unwrap_or_default();
                if button.on_disabled_hover_text(missing_text).clicked() {
                    answer = Some(Answer::Start);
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
        let localization = Arc::clone(&self.localization);
        dialog.project_files.update(
            &self.library.library,
            self.catalog.as_ref(),
            dialog.library_folder.folder,
            |project| self.settings.watch.for_project(project),
        );
        match dialog.ui(
            ctx,
            &mut self.settings.watch,
            &folders,
            presets,
            localization.as_ref(),
        ) {
            Some(Answer::Start) => self.start_watching(ctx),
            Some(Answer::Cancel) => self.watch.dialog = None,
            None => {}
        }
    }

    fn start_watching(&mut self, ctx: &egui::Context) {
        let localization = Arc::clone(&self.localization);
        let Some(dialog) = &mut self.watch.dialog else {
            return;
        };
        let settings = &self.settings.watch;
        let folder = PathBuf::from(settings.folder.trim());
        let files = dialog.project_files.choice(settings);
        let path = PathBuf::from(files.destination.trim());
        let copies_files = files.copies_files;
        if copies_files && let Err(e) = project_files::prepare(self.catalog.as_ref(), &path) {
            dialog.error = Some(import_service_error(
                localization.as_ref(),
                MessageId::TechnicalDetails,
                &e,
            ));
            return;
        }
        let destination = Destination {
            project_folder: dialog.project_files.folder_around(&path),
            path,
            by_date: files.by_date,
            remove_source: false,
            eject_source: false,
        };
        let adjustments = match dialog.new_photos.adjustments(&self.preset_store) {
            Ok(adjustments) => adjustments,
            Err(e) => {
                dialog.error = Some(import_service_error(
                    localization.as_ref(),
                    MessageId::TechnicalDetails,
                    &e,
                ));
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
            destination: copies_files.then_some(destination),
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
                    dialog.error = Some(import_service_error(
                        localization.as_ref(),
                        MessageId::TechnicalDetails,
                        &e,
                    ));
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
        let has_exports = options.include_subfolders
            && export_folders_inside(catalog, &folder).is_ok_and(|folders| !folders.is_empty());
        let watched = WatchedFolder::start(catalog, options, watch, on_change)?;
        let waker = watched.waker();
        if self.settings.watch.shows_photos {
            self.library.place = place;
            self.library.refresh();
        }
        let folder_text = folder.display().to_string();
        let args = MessageArgs::new().with("folder", folder_text.as_str());
        let message = if has_exports {
            MessageId::ImportWatchingWithoutExports
        } else {
            MessageId::ImportWatching
        };
        self.show_message(message, &args);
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
                let args = MessageArgs::new().with("count", running.count);
                let id = if running.is_session {
                    MessageId::ImportWatchSessionEnded
                } else {
                    MessageId::ImportWatchStopped
                };
                self.show_message(id, &args);
            } else {
                tracing::error!("Stopped watching the folder: there was an internal error");
                let status = StatusMessage::localized(
                    &self.localization,
                    MessageId::ImportWatchInternalError,
                    &MessageArgs::new(),
                    true,
                );
                self.show_status_message(status);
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
        if let Some(id) = update.latest {
            // Not held back while the main window is busy, because this is another screen. Known
            // before its JPEG is removed, which stays visible until this photo is ready.
            self.second_window.latest.arrive(id);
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
            let args = MessageArgs::new().with("count", update.added);
            self.show_message(MessageId::ImportWatchNewPhotos, &args);
        }
        if let Some(id) = update.latest {
            self.show_new_photo(ctx, id);
        }
    }

    /// Show a photo large in the main window, unless that would disturb the user.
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
        let localization = Arc::clone(&self.localization);
        let localization = localization.as_ref();
        let Some(running) = &self.watch.running else {
            return;
        };
        if running.is_stopping {
            ui.label(localization.text(MessageId::StatusImportStopping));
            ui.ctx().request_repaint_after(Duration::from_millis(100));
            return;
        }
        // Notices if the thread ended without telling.
        ui.ctx().request_repaint_after(Duration::from_secs(5));
        // The session has a button of its own next to the cameras.
        let stops = !running.is_session
            && ui
                .small_button(localization.text(MessageId::ImportWatchStop))
                .clicked();
        ui.toggle(
            &mut self.settings.watch.shows_photos,
            localization.text(MessageId::ImportWatchShowNewPhotos),
        )
        .on_hover_text(localization.text(MessageId::ImportWatchShowNewPhotosHint));
        let error = ui.visuals().error_fg_color;
        if !running.failed.is_empty() {
            let args = MessageArgs::new().with("count", running.failed.len());
            let title = localization.text(MessageId::ImportWatchRetryHint);
            ui.colored_label(
                error,
                localization.format(MessageId::ImportWatchNotImported, &args),
            )
            .on_hover_ui(|ui| ui_files(ui, &title, &running.failed, localization));
        }
        if let Some(problem) = &running.problem {
            let args = MessageArgs::new().with(TECHNICAL_DETAILS, problem.as_str());
            let hover = localization.format(MessageId::TechnicalDetails, &args);
            ui.colored_label(error, localization.text(MessageId::ImportWatchUnavailable))
                .on_hover_text(hover);
        }
        let name = running
            .folder
            .file_name()
            .unwrap_or_default()
            .display()
            .to_string();
        let count = running.count;
        let args = MessageArgs::new()
            .with("name", name.as_str())
            .with("count", count);
        let id = if running.is_session {
            MessageId::ImportWatchSessionCount
        } else {
            MessageId::ImportWatchFolderCount
        };
        ui.label(localization.format(id, &args))
            .on_hover_text(running.folder.display().to_string());
        ui.separator();
        if stops {
            self.watch.stop();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn watch_messages_preserve_english_plurals_values_and_internal_error() {
        let localization = Localizer::bootstrap();
        for (count, expected) in [
            (1_usize, "New photos: 1 photo"),
            (2_usize, "New photos: 2 photos"),
        ] {
            let args = MessageArgs::new().with("count", count);
            assert_eq!(
                localization.format(MessageId::ImportWatchNewPhotos, &args),
                expected
            );
        }
        let args = MessageArgs::new().with("count", 1_usize);
        assert_eq!(
            localization.format(MessageId::ImportWatchSessionEnded, &args),
            "The session has ended: 1 photo added"
        );
        let args = MessageArgs::new()
            .with("name", "card")
            .with("count", 2_usize);
        assert_eq!(
            localization.format(MessageId::ImportWatchFolderCount, &args),
            "Watching card: 2 new"
        );
        assert_eq!(
            localization.text(MessageId::ImportWatchInternalError),
            "Stopped watching the folder: there was an internal error"
        );
    }
}
