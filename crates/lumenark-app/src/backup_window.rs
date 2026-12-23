//! Backups of the catalog: the window for them, and creating them in the background.

use std::path::{Path, PathBuf};
use std::time::Duration;

use chrono::{DateTime, Local, Utc};
use eframe::egui;
use lumenark_services::{
    BackupFile, BackupInterval, BackupKind, BackupSettings, Backups, RestoreReport,
};

use crate::app::LumenarkApp;
use crate::library_sidebar::ui_confirm;
use crate::tasks::{TaskError, TaskResult};

/// When to look for the first time whether a backup is due, in seconds since the start.
const FIRST_CHECK: f64 = 5.0;
/// Seconds between checks. The app can stay open for days.
const CHECK_INTERVAL: f64 = 3600.0;

pub(crate) struct BackupWindow {
    is_open: bool,
    /// `None` while they are read.
    files: Option<Vec<BackupFile>>,
    /// The backup to restore if the user agrees.
    question: Option<Question>,
    is_backing_up: bool,
    is_restoring: bool,
    next_check: f64,
    /// Why there is no catalog.
    problem: Option<String>,
}

struct Question {
    path: PathBuf,
    /// Names the backup in the question.
    name: String,
}

impl Default for BackupWindow {
    fn default() -> Self {
        Self {
            is_open: false,
            files: None,
            question: None,
            is_backing_up: false,
            is_restoring: false,
            next_check: FIRST_CHECK,
            problem: None,
        }
    }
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

impl LumenarkApp {
    fn backups(&self) -> Backups {
        Backups::new(crate::app::default_catalog(), &self.settings.backup)
    }

    /// Open the catalog. If that fails, show the backups.
    pub(crate) fn open_catalog(&mut self) {
        match self.backups().open_catalog(&crate::app::previous_catalog()) {
            Ok(catalog) => {
                self.catalog = Some(catalog);
                self.backup_window.problem = None;
            }
            Err(e) => {
                self.show_error("Catalog unavailable, edits will not be saved", &e);
                self.backup_window.problem = Some(e.to_string());
                self.backup_window.is_open = true;
            }
        }
        self.refresh_catalog_info();
    }

    pub(crate) fn open_backups(&mut self) {
        self.backup_window.is_open = true;
        self.backup_window.files = None;
    }

    /// Create a backup in the background if it is time for one.
    fn back_up_automatically(&mut self, ctx: &egui::Context) {
        let window = &mut self.backup_window;
        let now = ctx.input(|i| i.time);
        if self.catalog.is_none() || window.is_backing_up {
            return;
        }
        if now >= window.next_check {
            window.next_check = now + CHECK_INTERVAL;
            window.is_backing_up = true;
            let (backups, settings) = (self.backups(), self.settings.backup.clone());
            let work = move || backups.run_automatic(&settings);
            self.tasks.run(ctx, work, TaskResult::BackedUp);
        }
        let wait = self.backup_window.next_check - now;
        ctx.request_repaint_after(Duration::from_secs_f64(wait.max(0.0)));
    }

    pub(crate) fn finish_backup(&mut self, result: Result<Option<BackupFile>, TaskError>) {
        self.backup_window.is_backing_up = false;
        self.backup_window.files = None;
        match result {
            Ok(Some(backup)) if backup.kind == BackupKind::Manual => {
                self.show_status(format!("Backed up to {}", backup.path.display()));
            }
            // Nobody asked for it.
            Ok(_) => {}
            Err(e) => self.show_error("Failed to back up the catalog", e.as_ref()),
        }
    }

    pub(crate) fn show_backup_list(&mut self, result: Result<Vec<BackupFile>, TaskError>) {
        self.backup_window.files = Some(result.unwrap_or_else(|e| {
            self.show_error("Failed to read the backup folder", e.as_ref());
            Vec::new()
        }));
    }

    fn restore(&mut self, ctx: &egui::Context, backup: PathBuf) {
        if !self.may_close_session() {
            return;
        }
        self.close_everything();
        // Another connection must not change the catalog meanwhile.
        self.catalog = None;
        self.backup_window.is_restoring = true;
        let backups = self.backups();
        let work = move || backups.restore(&backup);
        self.tasks.run(ctx, work, TaskResult::Restored);
    }

    pub(crate) fn finish_restore(&mut self, result: Result<RestoreReport, TaskError>) {
        self.backup_window.is_restoring = false;
        self.backup_window.files = None;
        // A photo that was opened meanwhile would not be saved.
        self.close_everything();
        self.open_catalog();
        self.library.thumbnails.invalidate_all();
        match result {
            Ok(_) if self.catalog.is_none() => {} // already shown
            Ok(report) => {
                let count = report.image_count;
                let plural = if count == 1 { "" } else { "s" };
                let mut text = format!("Catalog restored, with {count} photo{plural}");
                if let Some(damaged) = report.damaged {
                    text += &format!(". The damaged one is kept as {}", damaged.display());
                }
                self.show_status(text);
            }
            Err(e) => self.show_error("The catalog was not restored", e.as_ref()),
        }
    }

    /// Render the window if it is open, and create automatic backups.
    pub(crate) fn ui_backups(&mut self, ctx: &egui::Context) {
        self.back_up_automatically(ctx);
        if self.backup_window.is_restoring {
            egui::Modal::new(egui::Id::unique("restoring")).show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label("Restoring the catalog…");
                });
            });
            return;
        }
        if let Some(question) = &self.backup_window.question {
            let text = "The library and all edits go back to how they were then. Changes since \
                        then are lost, unless you restore the backup that is created now. Photo \
                        files do not change.";
            let title = format!("Restore {}?", question.name);
            if let Some(answer) = ui_confirm(ctx, &title, text, "Restore") {
                let question = self.backup_window.question.take();
                if let Some(question) = question.filter(|_| answer) {
                    self.restore(ctx, question.path);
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
        let can_restore = !self.import.is_running() && !self.backup_window.is_backing_up;
        let mut is_open = true;
        let mut action = None;
        egui::Window::new("Catalog backups")
            .open(&mut is_open)
            .collapsible(false)
            .default_width(460.0)
            .show(ctx, |ui| {
                let window = &self.backup_window;
                if let Some(problem) = &window.problem {
                    let color = ui.visuals().error_fg_color;
                    ui.colored_label(color, format!("The catalog cannot be opened: {problem}"));
                    ui.label("Restore a backup to continue. A damaged catalog is kept.");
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
        if let Some(action) = action {
            self.run_backup_action(ctx, action);
        }
    }

    fn run_backup_action(&mut self, ctx: &egui::Context, action: Action) {
        match action {
            Action::BackUp => {
                self.backup_window.is_backing_up = true;
                self.show_status("Backing up the catalog…");
                let backups = self.backups();
                let work = move || backups.create(BackupKind::Manual).map(Some);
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
                    self.backup_window.question = Some(Question { path, name });
                }
            }
            Action::Ask(question) => self.backup_window.question = Some(question),
        }
    }
}

fn ui_settings(
    ui: &mut egui::Ui,
    settings: &mut BackupSettings,
    folder: &Path,
    can_back_up: bool,
) -> Option<Action> {
    let mut action = None;
    ui.label("The catalog contains your library and all edits, but not the photos themselves.");
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.label("Back up");
        egui::ComboBox::from_id_salt("backup interval")
            .selected_text(settings.interval.name())
            .show_ui(ui, |ui| {
                for interval in BackupInterval::ALL {
                    ui.selectable_value(&mut settings.interval, interval, interval.name());
                }
            })
            .response
            .on_hover_text("While Lumenark is open, and only if something changed");
        ui.label("and keep");
        ui.add(egui::DragValue::new(&mut settings.keep).range(BackupSettings::KEEP_RANGE))
            .on_hover_text("Older ones are deleted, except for those you create yourself");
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

fn local_time(time: DateTime<Utc>) -> String {
    let time = time.with_timezone(&Local);
    time.format("%Y-%m-%d %H:%M").to_string()
}

fn size_text(bytes: u64) -> String {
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
