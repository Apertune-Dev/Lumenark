//! Backups of the catalog: the window for them, and the question when the app closes. What happens
//! with a damaged catalog is in [`recovery`].

use std::path::{Path, PathBuf};

use chrono::{DateTime, Local, Utc};
use eframe::egui;
use lumenark_catalog::{Catalog, CatalogError, needs_update};
use lumenark_services::{
    BackupFile, BackupInterval, BackupKind, BackupSettings, Backups, RestoreReport, RestoredAddOns,
    RestoredSettings,
};

use crate::app::LumenarkApp;
use crate::export::run::progress_bar;
use crate::library::description_editor::DescriptionReader;
use crate::library::shared_projects::SharedProjects;
use crate::library::sidebar::ui_confirm_with;
use crate::library::view::photo_count;
use crate::localization::MessageId;
use crate::print::print_progress_bar;
use crate::settings::window::centered;
use crate::tasks::{TaskError, TaskResult};
use crate::toggle::ToggleUi;

mod recovery;

use recovery::Recovery;

#[derive(Default)]
pub(crate) struct BackupWindow {
    is_open: bool,
    /// `None` while they are read.
    files: Option<Vec<BackupFile>>,
    /// The backup to restore if the user agrees.
    question: Option<Question>,
    is_backing_up: bool,
    is_restoring: bool,
    updating: Updating,
    closing: Closing,
    /// Why there is no catalog.
    problem: Option<String>,
    recovery: Recovery,
    /// Shown until the user closes it, because photos can look different.
    add_ons: Option<RestoredAddOns>,
}

struct Question {
    path: PathBuf,
    /// Names the backup in the question.
    name: String,
    with_settings: bool,
}

/// Tell why photos can look different after restoring. Returns whether the user closes it.
fn ui_add_on_report(ctx: &egui::Context, add_ons: &RestoredAddOns) -> bool {
    let mut is_done = false;
    let modal = egui::Modal::new(egui::Id::unique("restored add-ons")).show(ctx, |ui| {
        ui.set_width(420.0);
        ui.heading("Some photos can look different");
        egui::ScrollArea::vertical()
            .max_height(360.0)
            .show(ui, |ui| {
                if !add_ons.missing.is_empty() {
                    ui.add_space(4.0);
                    ui.label("Photos use these, but they are not on this computer:");
                    egui::Grid::new("missing add-ons")
                        .num_columns(3)
                        .show(ui, |ui| {
                            for missing in &add_ons.missing {
                                ui.weak(missing.kind.name());
                                ui.label(&missing.name);
                                ui.weak(photo_count(missing.photo_count));
                                ui.end_row();
                            }
                        });
                    ui.label(
                        "Import looks and camera profiles under “Looks” in Develop, and install \
                         plugins in the settings. The photos keep their edits, and look as before \
                         afterwards.",
                    );
                }
                for (text, names) in [
                    (
                        "These are damaged in the backup, or could not be saved:",
                        &add_ons.failed,
                    ),
                    (
                        "These plugins are installed in another version, which was kept:",
                        &add_ons.other_versions,
                    ),
                ] {
                    if !names.is_empty() {
                        ui.add_space(4.0);
                        ui.label(text);
                        ui.strong(names.join(", "));
                    }
                }
            });
        ui.add_space(8.0);
        is_done = ui.button("Close").clicked();
    });
    is_done || modal.should_close()
}

impl BackupWindow {
    pub fn is_restoring(&self) -> bool {
        self.is_restoring
    }

    /// Whether the user may be about to replace the catalog, or closes the app.
    pub fn uses_catalog(&self) -> bool {
        let is_closing = !matches!(self.closing, Closing::No);
        self.is_open
            || self.question.is_some()
            || self.is_restoring
            || !matches!(self.updating, Updating::No)
            || self.add_ons.is_some()
            || self.recovery.is_active()
            || is_closing
    }
}

/// What happens before this version of the app changes the format of the catalog.
#[derive(Default)]
enum Updating {
    #[default]
    No,
    BackingUp,
    /// The backup failed for this reason, so the user decides.
    Failed(String),
}

/// What happens before the app closes.
#[derive(Default)]
enum Closing {
    #[default]
    No,
    /// Whether to stop the running export or print.
    Working,
    /// Close when the export and the print have ended.
    WaitingForWork,
    /// Whether to create a backup first.
    Asking,
    BackingUp,
    /// The backup failed, for this reason.
    Failed(String),
    /// Nothing is left to ask.
    Ready,
}

/// What the user wants to do in the window.
enum Action {
    BackUp,
    /// Read the list again.
    Refresh,
    ChooseFolder,
    ChooseFile,
    Ask(Question),
}

const CONTENT: &str = "A backup contains your library, all edits, presets, and settings. Also \
                       imported looks, camera and lens profiles, plugins, and the color profiles that \
                       you chose, but not the photos themselves.";

impl LumenarkApp {
    fn backups(&self) -> Backups {
        Backups::new(
            crate::app::default_catalog(),
            crate::app::backup_files(),
            &self.settings.backup,
        )
    }

    /// Open the catalog when the app starts. If this version changes its format, back it up first,
    /// because older versions cannot open it afterwards.
    pub(crate) fn start_catalog(&mut self, ctx: &egui::Context) {
        let path = crate::app::default_catalog();
        // If something else uses it, the backup waits longer. Opening it reports other problems.
        let is_outdated = needs_update(&path).unwrap_or_else(|e| e.is_no_access());
        if path.exists() && is_outdated {
            self.backup_window.updating = Updating::BackingUp;
            let backups = self.backups();
            let work = move || backups.create_before_update();
            let to_result = TaskResult::BackedUpBeforeUpdate;
            self.tasks.run(ctx, work, to_result);
        } else {
            self.backup_window.updating = Updating::No;
            self.open_catalog(ctx);
        }
    }

    pub(crate) fn finish_backup_before_update(
        &mut self,
        ctx: &egui::Context,
        result: Result<Option<BackupFile>, TaskError>,
    ) {
        match result {
            Ok(backup) => {
                self.open_updated_catalog(ctx);
                if let Some(backup) = backup.filter(|_| self.catalog.is_some()) {
                    let path = backup.path.display();
                    self.show_status(format!(
                        "The library was updated for this version. A backup is in {path}"
                    ));
                }
            }
            // A damaged catalog cannot be backed up.
            Err(e) => self.check_after_failed_backup(ctx, e.to_string()),
        }
    }

    fn open_updated_catalog(&mut self, ctx: &egui::Context) {
        self.backup_window.updating = Updating::No;
        self.backup_window.files = None;
        self.open_catalog(ctx);
        // There was no catalog when the app started.
        self.import.history.reload();
        self.missing_files.check();
    }

    /// Render the progress of the backup before an update, or what to do if it failed. Returns
    /// whether it is shown.
    fn ui_updating(&mut self, ctx: &egui::Context) -> bool {
        let reason = match &self.backup_window.updating {
            Updating::No => return false,
            Updating::BackingUp => {
                ui_progress(ctx, "Backing up the library before it is updated…");
                return true;
            }
            Updating::Failed(reason) => reason,
        };
        let (mut tries_again, mut continues, mut closes) = (false, false, false);
        egui::Modal::new(egui::Id::unique("updating")).show(ctx, |ui| {
            ui.set_width(400.0);
            ui.heading("The library was not backed up");
            ui.colored_label(ui.visuals().error_fg_color, reason);
            ui.label(
                "This version of Lumenark has to update your library. Older versions cannot open \
                 it afterwards, and without a backup you cannot go back.",
            );
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                tries_again = ui.button("Try again").clicked();
                continues = ui.button("Update without backup").clicked();
                closes = ui.button("Close Lumenark").clicked();
            });
        });
        if tries_again {
            self.start_catalog(ctx);
        } else if continues {
            self.open_updated_catalog(ctx);
        } else if closes {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        true
    }

    /// Open the catalog. If that fails, show the backups.
    pub(crate) fn open_catalog(&mut self, ctx: &egui::Context) {
        let path = crate::app::default_catalog();
        let result = match crate::app::previous_catalog() {
            Some(previous) => Catalog::open_or_copy(&path, &previous),
            None => Catalog::open_or_create(&path),
        };
        match result {
            Ok(catalog) => {
                self.catalog = Some(catalog);
                // What could be undone belongs to the previous catalog.
                self.library.library = lumenark_services::Library::default();
                self.library.is_outdated = true;
                self.load_export_queue(crate::app::export_queue_path());
                self.backup_window.problem = None;
                self.retry_sidecars();
                self.watch_assistants(ctx);
                self.library.shared.check();
                self.description_reader = DescriptionReader::default();
                self.check_catalog(ctx);
            }
            Err(e) => {
                self.show_error("Catalog unavailable, edits will not be saved", &e);
                self.backup_window.problem = Some(e.to_string());
                let is_known =
                    e.is_no_access() || matches!(e, CatalogError::UnsupportedVersion { .. });
                if is_known {
                    self.backup_window.is_open = true;
                } else {
                    self.check_unusable_catalog(ctx);
                }
            }
        }
        self.refresh_catalog_info();
    }

    pub(crate) fn open_backups(&mut self) {
        self.backup_window.is_open = true;
        self.backup_window.files = None;
    }

    /// When the user closes the app, ask whether to create a backup first.
    fn ask_before_closing(&mut self, ctx: &egui::Context) {
        if !ctx.input(|i| i.viewport().close_requested()) {
            return;
        }
        if self.hub.needs_the_app() {
            self.show_status("Save the recovery code of the Hub before you close Lumenark");
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            return;
        }
        match self.backup_window.closing {
            Closing::Ready => return,
            Closing::No
                if self.export_state.is_running() || self.print_state.progress().is_some() =>
            {
                self.backup_window.closing = Closing::Working;
            }
            Closing::No => {
                // Saving again on exit reports a failure. It would then be too early to ask.
                if self.catalog.is_none() || self.save_edits().is_err() {
                    return;
                }
                // Before the question, because this changes the catalog.
                self.finish_descriptions(&[]);
                self.write_last_sidecars();
                match self.backups().is_due(&self.settings.backup) {
                    Ok(true) => self.backup_window.closing = Closing::Asking,
                    Ok(false) => return,
                    Err(e) => self.backup_window.closing = Closing::Failed(e.to_string()),
                }
            }
            // The question is still open.
            Closing::Working
            | Closing::WaitingForWork
            | Closing::Asking
            | Closing::BackingUp
            | Closing::Failed(_) => {}
        }
        ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
    }

    /// Render the question before the app closes. Returns whether it is shown.
    fn ui_closing(&mut self, ctx: &egui::Context) -> bool {
        self.ask_before_closing(ctx);
        let (title, text, accept, close) = match &self.backup_window.closing {
            Closing::No | Closing::Ready => return false,
            Closing::Working | Closing::WaitingForWork => {
                self.ui_closing_work(ctx);
                return true;
            }
            Closing::BackingUp => {
                ui_progress(ctx, "Backing up the catalog…");
                return true;
            }
            Closing::Asking => (
                "Back up the catalog before closing?",
                CONTENT.into(),
                "Back up and close",
                "Close without backup",
            ),
            Closing::Failed(reason) => (
                "The catalog was not backed up",
                reason.clone(),
                "Try again",
                "Close anyway",
            ),
        };
        let is_question = matches!(self.backup_window.closing, Closing::Asking);
        let mut answer = None;
        let modal = egui::Modal::new(egui::Id::unique("closing")).show(ctx, |ui| {
            ui.set_width(380.0);
            ui.heading(title);
            ui.label(text);
            if is_question {
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label("Ask me");
                    ui_interval(ui, &mut self.settings.backup.interval);
                });
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.button(accept).clicked() {
                    answer = Some(Closing::BackingUp);
                }
                if ui.button(close).clicked() {
                    answer = Some(Closing::Ready);
                }
                if ui.button("Cancel").clicked() {
                    answer = Some(Closing::No);
                }
            });
        });
        let answer = answer.or(modal.should_close().then_some(Closing::No));
        if let Some(answer) = answer {
            match answer {
                Closing::BackingUp => {
                    self.save_settings();
                    let (backups, settings) = (self.backups(), self.settings.backup.clone());
                    let work = move || backups.create_on_exit(&settings);
                    self.tasks.run(ctx, work, TaskResult::BackedUp);
                }
                Closing::Ready => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
                _ => {}
            }
            self.backup_window.closing = answer;
        }
        true
    }

    /// Ask what to do with the running export or print, or show its progress until the app closes.
    fn ui_closing_work(&mut self, ctx: &egui::Context) {
        let export = self.export_state.progress();
        let print = self.print_state.progress();
        let localization = &self.localization;
        let (question, waiting, (bar, text), hint) = if let Some(progress) = export {
            (
                "Photos are still being exported".to_string(),
                if progress.is_cancelled() {
                    "Lumenark closes after the current photo"
                } else {
                    "Lumenark closes after the export"
                }
                .to_string(),
                progress_bar(progress),
                "If you stop now, you can continue with the rest the next time.".to_string(),
            )
        } else if let Some(progress) = print {
            (
                localization.text(MessageId::ClosingPrintTitle),
                localization.text(MessageId::ClosingPrintWaiting),
                print_progress_bar(progress, localization),
                localization.text(MessageId::ClosingPrintHint),
            )
        } else {
            // It has ended. The next question may be about a backup.
            self.backup_window.closing = Closing::No;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        };
        let is_waiting = matches!(self.backup_window.closing, Closing::WaitingForWork);
        let is_cancelled = export.is_none_or(|progress| progress.is_cancelled())
            && print.is_none_or(|progress| progress.is_cancelled());
        let mut answer = None;
        let modal = egui::Modal::new(egui::Id::unique("closing work")).show(ctx, |ui| {
            ui.set_width(380.0);
            ui.heading(if is_waiting { waiting } else { question });
            ui.add_space(4.0);
            ui.label(text);
            ui.add(bar.desired_height(6.0));
            ui.add_space(4.0);
            ui.label(hint);
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if !is_waiting && ui.button("Finish, then close").clicked() {
                    answer = Some(Closing::WaitingForWork);
                }
                if !is_cancelled && ui.button("Stop and close").clicked() {
                    if let Some(progress) = export {
                        progress.cancel();
                    }
                    if let Some(progress) = print {
                        progress.cancel();
                    }
                    answer = Some(Closing::WaitingForWork);
                }
                if ui.button("Cancel").on_hover_text("Do not close").clicked() {
                    answer = Some(Closing::No);
                }
            });
        });
        let answer = answer.or(modal.should_close().then_some(Closing::No));
        if let Some(answer) = answer {
            self.backup_window.closing = answer;
        }
    }

    pub(crate) fn finish_backup(
        &mut self,
        ctx: &egui::Context,
        result: Result<BackupFile, TaskError>,
    ) {
        if matches!(self.backup_window.closing, Closing::BackingUp) {
            self.backup_window.closing = match result {
                Ok(_) => {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    Closing::Ready
                }
                Err(e) => Closing::Failed(e.to_string()),
            };
            return;
        }
        self.backup_window.is_backing_up = false;
        self.backup_window.files = None;
        match result {
            Ok(backup) => self.show_status(format!("Backed up to {}", backup.path.display())),
            Err(e) => self.show_error("Failed to back up the catalog", e.as_ref()),
        }
    }

    pub(crate) fn show_backup_list(&mut self, result: Result<Vec<BackupFile>, TaskError>) {
        self.backup_window.files = Some(result.unwrap_or_else(|e| {
            self.show_error("Failed to read the backup folder", e.as_ref());
            Vec::new()
        }));
    }

    fn restore(&mut self, ctx: &egui::Context, question: Question) {
        if !self.may_close_session() {
            return;
        }
        // They are backed up first.
        self.save_settings();
        self.close_catalog();
        self.backup_window.is_restoring = true;
        let backups = self.backups();
        let work = move || backups.restore(&question.path, question.with_settings);
        self.tasks.run(ctx, work, TaskResult::Restored);
    }

    /// Stop everything that uses the catalog, because another file takes its place.
    fn close_catalog(&mut self) {
        self.end_publishing();
        self.close_everything();
        // Another connection must not change the catalog meanwhile.
        self.assistants.stop();
        self.library.shared = SharedProjects::default();
        self.catalog = None;
    }

    /// Open the catalog that took the place of another one.
    fn open_replaced_catalog(&mut self, ctx: &egui::Context) {
        // A photo that was opened meanwhile would not be saved.
        self.close_everything();
        self.open_catalog(ctx);
        // It belonged to the previous catalog.
        self.import.history.reload();
        self.library.thumbnails.invalidate_all();
        self.missing_files.check();
    }

    /// Whether nothing uses the catalog that would have to end before it can be replaced.
    fn can_replace_catalog(&self) -> bool {
        !self.import.is_running()
            && !self.import.is_choosing()
            && !self.watch.is_running()
            && !self.export_state.is_running()
            && !self.galleries.is_publishing()
            && !self.sidecars.is_running()
            && !self.missing_files.is_running()
            && !self.similar.is_running()
            && !self.merge.is_running()
            && !self.description_reader.is_running()
            && !self.backup_window.is_backing_up
    }

    pub(crate) fn finish_restore(
        &mut self,
        ctx: &egui::Context,
        result: Result<RestoreReport, TaskError>,
    ) {
        self.backup_window.is_restoring = false;
        self.backup_window.files = None;
        self.open_replaced_catalog(ctx);
        self.pause_restored_galleries();
        if result.is_ok() {
            self.reload_add_ons();
        }
        let settings = result.as_ref().map(|report| &report.settings);
        // A failure can leave some of them restored.
        let is_new = matches!(
            settings,
            Ok(RestoredSettings::Restored | RestoredSettings::Failed(_))
        );
        let mut problem = if is_new {
            self.reload_settings(ctx)
        } else {
            None
        };
        match result {
            Ok(_) if self.catalog.is_none() => {} // already shown
            Ok(report) => {
                if let RestoredSettings::Failed(e) = &report.settings {
                    problem = Some(format!("The settings and presets were not restored: {e}"));
                }
                let count = report.image_count;
                let plural = if count == 1 { "" } else { "s" };
                let mut text = format!("Catalog restored, with {count} photo{plural}");
                if let Some(damaged) = report.damaged {
                    text += &format!(". The damaged one is kept as {}", damaged.display());
                }
                if report.settings == RestoredSettings::Missing {
                    text += ". The backup contains no settings and presets";
                }
                if let Some(problem) = problem {
                    text += &format!(". {problem}");
                }
                let add_ons = report.add_ons;
                if add_ons.added > 0 {
                    let plural = if add_ons.added == 1 { "" } else { "s" };
                    let files = format!("look{plural}, profile{plural}, or plugin{plural}");
                    text += &format!(". Added {} {files}", add_ons.added);
                }
                self.show_status(text);
                let is_complete = add_ons.failed.is_empty()
                    && add_ons.other_versions.is_empty()
                    && add_ons.missing.is_empty();
                self.backup_window.add_ons = (!is_complete).then_some(add_ons);
            }
            Err(e) => self.show_error("The catalog was not restored", e.as_ref()),
        }
    }

    /// Render the window if it is open, or the question before the app closes.
    pub(crate) fn ui_backups(&mut self, ctx: &egui::Context) {
        if self.backup_window.is_restoring {
            ui_progress(ctx, "Restoring the catalog…");
            return;
        }
        if self.ui_updating(ctx) || self.ui_closing(ctx) {
            return;
        }
        if self.ui_recovery(ctx) {
            return;
        }
        if let Some(add_ons) = &self.backup_window.add_ons {
            if ui_add_on_report(ctx, add_ons) {
                self.backup_window.add_ons = None;
            }
            return;
        }
        if let Some(question) = &mut self.backup_window.question {
            let text = "The library and all edits go back to how they were then. Changes since \
                        then are lost, unless you restore the backup that is created now. Photo \
                        files do not change. The import history is cleared, also of imports that \
                        are not finished.";
            let title = format!("Restore {}?", question.name);
            let answer = ui_confirm_with(ctx, &title, text, "Restore", |ui| {
                ui.add_space(4.0);
                ui.toggle(
                    &mut question.with_settings,
                    "Also restore settings and presets",
                )
                .on_hover_text("Also adds missing color profiles (ICC). The settings of backups stay as they are");
                ui.weak("Missing looks, camera profiles, and plugins are always added.");
            });
            if let Some(answer) = answer {
                let question = self.backup_window.question.take();
                if let Some(question) = question.filter(|_| answer) {
                    self.restore(ctx, question);
                }
            }
            return;
        }
        if !self.backup_window.is_open {
            return;
        }
        if self.backup_window.files.is_none() {
            // Shown as an empty list until it is read.
            self.backup_window.files = Some(Vec::new());
            let backups = self.backups();
            self.tasks
                .run(ctx, move || backups.list(), TaskResult::BackupList);
        }

        let folder = self.backups().folder().to_path_buf();
        let can_restore = self.can_replace_catalog();
        let mut is_open = true;
        let mut action = None;
        let mut shows_recovery = false;
        let window = egui::Window::new("Catalog backups")
            .open(&mut is_open)
            .collapsible(false)
            .default_width(460.0);
        centered(window, ctx).show(ctx, |ui| {
            let window = &self.backup_window;
            if let Some(problem) = &window.problem {
                let color = ui.visuals().error_fg_color;
                ui.colored_label(color, format!("The catalog cannot be opened: {problem}"));
                ui.label("Restore a backup to continue. A damaged catalog is kept.");
                if window.recovery.is_damaged() {
                    let repair = self.localization.text(MessageId::RecoveryRepair);
                    shows_recovery = ui.button(repair).clicked();
                }
                ui.separator();
            }
            let can_back_up = self.catalog.is_some() && !window.is_backing_up;
            action = ui_settings(ui, &mut self.settings.backup, &folder, can_back_up);
            ui.separator();
            let files = window.files.as_deref().unwrap_or_default();
            ui.add_enabled_ui(can_restore, |ui| {
                action = ui_files(ui, files).or(action.take());
            });
        });
        self.backup_window.is_open = is_open;
        if shows_recovery {
            self.backup_window.recovery.show();
        }
        if let Some(action) = action {
            self.run_backup_action(ctx, action);
        }
    }

    /// Render the page of the settings.
    pub(crate) fn ui_backup_page(&mut self, ui: &mut egui::Ui) {
        let folder = self.backups().folder().to_path_buf();
        let can_back_up = self.catalog.is_some() && !self.backup_window.is_backing_up;
        let action = ui_settings(ui, &mut self.settings.backup, &folder, can_back_up);
        ui.add_space(4.0);
        if ui.button("Restore a backup…").clicked() {
            self.open_backups();
        }
        if let Some(action) = action {
            self.run_backup_action(ui.ctx(), action);
        }
    }

    fn run_backup_action(&mut self, ctx: &egui::Context, action: Action) {
        match action {
            Action::BackUp => {
                self.backup_window.is_backing_up = true;
                self.show_status("Backing up the catalog…");
                self.save_settings();
                let backups = self.backups();
                let work = move || backups.create(BackupKind::Manual);
                self.tasks.run(ctx, work, TaskResult::BackedUp);
            }
            Action::Refresh => self.backup_window.files = None,
            Action::ChooseFolder => {
                if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                    self.settings.backup.folder = Some(folder);
                    self.backup_window.files = None;
                }
            }
            Action::ChooseFile => {
                let dialog = rfd::FileDialog::new().add_filter("Catalogs", &["lumcat", "apcat"]);
                if let Some(path) = dialog.pick_file() {
                    let name = path.file_name().unwrap_or_default();
                    let name = name.to_string_lossy().into_owned();
                    self.backup_window.question = Some(Question {
                        path,
                        name,
                        with_settings: true,
                    });
                }
            }
            Action::Ask(question) => self.backup_window.question = Some(question),
        }
    }
}

/// Show that the user has to wait.
fn ui_progress(ctx: &egui::Context, text: &str) {
    egui::Modal::new(egui::Id::unique("progress")).show(ctx, |ui| {
        ui.horizontal(|ui| {
            ui.spinner();
            ui.label(text);
        });
    });
}

fn ui_interval(ui: &mut egui::Ui, interval: &mut BackupInterval) {
    egui::ComboBox::from_id_salt("backup interval")
        .selected_text(interval.name())
        .show_ui(ui, |ui| {
            for value in BackupInterval::ALL {
                ui.selectable_value(interval, value, value.name());
            }
        })
        .response
        .on_hover_text("Only if something changed since the last backup");
}

fn ui_settings(
    ui: &mut egui::Ui,
    settings: &mut BackupSettings,
    folder: &Path,
    can_back_up: bool,
) -> Option<Action> {
    let mut action = None;
    ui.weak(CONTENT);
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.label("Ask when closing");
        ui_interval(ui, &mut settings.interval);
        ui.label("and keep");
        ui.add(egui::DragValue::new(&mut settings.keep).range(BackupSettings::KEEP_RANGE))
            .on_hover_text("Older ones are deleted, except for those you create here");
    });
    ui.horizontal(|ui| {
        if ui
            .button("Folder…")
            .on_hover_text("Choose one on another drive, in case this one fails")
            .clicked()
        {
            action = Some(Action::ChooseFolder);
        }
        if settings.folder.is_some() && ui.button("Default").clicked() {
            settings.folder = None;
            action = Some(Action::Refresh);
        }
        let text = folder.display().to_string();
        ui.add(egui::Label::new(egui::RichText::new(&text).weak()).truncate())
            .on_hover_text(text);
    });
    ui.add_space(4.0);
    let button = egui::Button::new("Back up now");
    if ui.add_enabled(can_back_up, button).clicked() {
        action = Some(Action::BackUp);
    }
    action
}

/// The list of backups, each with a button to restore it.
fn ui_files(ui: &mut egui::Ui, files: &[BackupFile]) -> Option<Action> {
    let mut action = None;
    if files.is_empty() {
        ui.weak("No backups in this folder.");
    }
    egui::ScrollArea::vertical()
        .max_height(260.0)
        .show(ui, |ui| {
            egui::Grid::new("backups")
                .num_columns(4)
                .striped(true)
                .spacing(egui::vec2(16.0, 6.0))
                .show(ui, |ui| {
                    for file in files {
                        let time = local_time(file.created);
                        ui.label(&time);
                        ui.label(file.kind.name());
                        ui.weak(size_text(file.size));
                        if ui.button("Restore…").clicked() {
                            action = Some(Action::Ask(Question {
                                path: file.path.clone(),
                                name: format!("the backup from {time}"),
                                with_settings: true,
                            }));
                        }
                        ui.end_row();
                    }
                });
        });
    ui.add_space(4.0);
    if ui
        .button("Restore from file…")
        .on_hover_text("For example after moving to another computer")
        .clicked()
    {
        action = Some(Action::ChooseFile);
    }
    action
}

pub(crate) fn local_time(time: DateTime<Utc>) -> String {
    let time = time.with_timezone(&Local);
    time.format("%Y-%m-%d %H:%M").to_string()
}

pub(crate) fn size_text(bytes: u64) -> String {
    let kilobytes = bytes as f64 / 1000.0;
    if kilobytes < 1000.0 {
        format!("{kilobytes:.0} KB")
    } else {
        format!("{:.1} MB", kilobytes / 1000.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_size_text() {
        assert_eq!(size_text(81_920), "82 KB");
        assert_eq!(size_text(12_345_678), "12.3 MB");
    }
}
