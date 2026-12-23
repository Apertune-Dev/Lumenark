//! The dialog for importing photos, and the progress of the import.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use eframe::egui;
use lumenark_core::FolderId;
use lumenark_services::{
    Destination, FailedFile, ImportJob, ImportOptions, ImportProgress, ImportReport,
    find_memory_cards, is_on_camera,
};
use serde::{Deserialize, Serialize};

use crate::app::LumenarkApp;
use crate::tasks::{TaskError, TaskResult};

/// Seconds between updates of the grid while photos are imported.
const REFRESH_SECONDS: f64 = 3.0;

/// Choices that are suggested for the next import.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ImportSettings {
    pub include_subfolders: bool,
    /// Copy files to `destination` instead of leaving them where they are.
    pub copies_files: bool,
    pub destination: String,
    pub by_date: bool,
    pub removes_source: bool,
}

impl Default for ImportSettings {
    fn default() -> Self {
        Self {
            include_subfolders: true,
            copies_files: false,
            destination: String::new(),
            by_date: false,
            removes_source: false,
        }
    }
}

/// State of importing photos.
#[derive(Default)]
pub(crate) struct Import {
    dialog: Option<Dialog>,
    running: Option<Running>,
    /// Result of the last import, if it has something the user should know.
    report: Option<ImportReport>,
}

#[derive(Default)]
struct Dialog {
    source: String,
    /// The source that `is_camera` is about.
    checked_source: String,
    is_camera: bool,
    /// Connected memory cards. `None` while searching.
    cards: Option<Vec<PathBuf>>,
    folder: Option<FolderId>,
    recreates_folders: bool,
    error: Option<String>,
}

struct Running {
    progress: Arc<ImportProgress>,
    /// When the grid was updated, and how many files were done.
    last_refresh: (f64, usize),
}

impl Import {
    /// Stop a running import. Imported photos stay.
    pub fn cancel(&self) {
        if let Some(running) = &self.running {
            running.progress.cancel();
        }
    }
}

impl LumenarkApp {
    /// Ask what to import. `folder` is the suggested virtual folder.
    pub(crate) fn open_import_dialog(&mut self, ctx: &egui::Context, folder: Option<FolderId>) {
        if self.import.running.is_some() {
            self.show_status("Wait until the current import is finished");
            return;
        }
        if self.settings.import.destination.is_empty()
            && let Some(folders) = directories::UserDirs::new()
            && let Some(pictures) = folders.picture_dir()
        {
            let suggestion = pictures.join("Lumenark");
            self.settings.import.destination = suggestion.display().to_string();
        }
        self.import.dialog = Some(Dialog {
            folder,
            ..Default::default()
        });
        self.tasks
            .run(ctx, || Ok(find_memory_cards()), TaskResult::MemoryCards);
    }

    pub(crate) fn show_memory_cards(&mut self, result: Result<Vec<PathBuf>, TaskError>) {
        if let Some(dialog) = &mut self.import.dialog {
            dialog.cards = Some(result.unwrap_or_default());
        }
    }

    /// Render the import dialog and the report, if they are open.
    pub(crate) fn ui_import(&mut self, ctx: &egui::Context) {
        self.ui_import_report(ctx);
        let Some(dialog) = &mut self.import.dialog else {
            return;
        };
        let settings = &mut self.settings.import;
        let folders = self.library.library.folders();
        let mut starts = false;
        let modal = egui::Modal::new(egui::Id::unique("import")).show(ctx, |ui| {
            ui.set_width(480.0);
            ui.heading("Import photos");
            ui.add_space(8.0);
            dialog.ui_source(ui, settings);
            ui.separator();
            dialog.ui_destination(ui, settings);
            ui.separator();

            ui.strong("Folder in the library");
            let name_of = |id| folders.iter().find(|f| f.id == id).map(|f| f.name.as_str());
            let selected = dialog.folder.and_then(name_of).unwrap_or("None");
            egui::ComboBox::from_id_salt("import_folder")
                .selected_text(selected)
                .width(240.0)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut dialog.folder, None, "None");
                    for folder in folders {
                        let name = folder_path(folders, folder.id);
                        ui.selectable_value(&mut dialog.folder, Some(folder.id), name);
                    }
                });
            ui.checkbox(
                &mut dialog.recreates_folders,
                "Create the folders of the source in the library",
            );

            if let Some(error) = &dialog.error {
                ui.add_space(4.0);
                ui.colored_label(ui.visuals().error_fg_color, error);
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let can_start = !dialog.source.trim().is_empty();
                starts = ui
                    .add_enabled(can_start, egui::Button::new("Import"))
                    .on_disabled_hover_text("Choose the folder with the photos first")
                    .clicked();
                if ui.button("Cancel").clicked() {
                    ui.close();
                }
            });
        });
        if starts {
            self.start_import(ctx);
        } else if modal.should_close() {
            self.import.dialog = None;
        }
    }

    fn start_import(&mut self, ctx: &egui::Context) {
        let (Some(catalog), Some(dialog)) = (&self.catalog, &mut self.import.dialog) else {
            return;
        };
        let settings = &self.settings.import;
        let destination = Destination {
            path: settings.destination.trim().into(),
            by_date: settings.by_date,
            remove_source: settings.removes_source,
        };
        let source = PathBuf::from(dialog.source.trim());
        if !source.is_dir() {
            dialog.error = Some(format!("This folder does not exist: {}", source.display()));
            return;
        }
        let copies_files = settings.copies_files || is_on_camera(&source);
        let options = ImportOptions {
            source,
            include_subfolders: settings.include_subfolders,
            destination: copies_files.then_some(destination),
            folder: dialog.folder,
            recreate_folders: dialog.recreates_folders,
        };
        let job = match ImportJob::new(catalog, options) {
            Ok(job) => job,
            Err(e) => {
                dialog.error = Some(e.to_string());
                return;
            }
        };
        self.import.dialog = None;
        let progress = Arc::new(ImportProgress::default());
        self.import.running = Some(Running {
            progress: Arc::clone(&progress),
            last_refresh: (ctx.input(|i| i.time), 0),
        });
        self.show_status("Importing photos…");
        self.tasks
            .run(ctx, move || job.run(&progress), TaskResult::Imported);
    }

    /// Render the progress in the status bar.
    pub(crate) fn ui_import_progress(&mut self, ui: &mut egui::Ui) {
        let Some(running) = &mut self.import.running else {
            return;
        };
        let (done, total) = running.progress.files();
        if running.progress.is_cancelled() {
            ui.label("Stopping…");
        } else if ui.small_button("Stop import").clicked() {
            running.progress.cancel();
        }
        let bar = egui::ProgressBar::new(done as f32 / total.max(1) as f32)
            .desired_width(160.0)
            .text(format!("{done} of {total}"));
        ui.add(bar);

        let now = ui.input(|i| i.time);
        let (last_time, last_done) = running.last_refresh;
        if done != last_done && now - last_time > REFRESH_SECONDS {
            running.last_refresh = (now, done);
            self.library.is_outdated = true;
        }
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(200));
    }

    pub(crate) fn finish_import(&mut self, result: Result<ImportReport, TaskError>) {
        self.import.running = None;
        self.refresh_catalog_info();
        self.library.thumbnails.invalidate_all();
        match result {
            Ok(report) => {
                self.show_status(summary(&report));
                let is_complete = report.failed.is_empty() && report.not_removed.is_empty();
                self.import.report = (!is_complete).then_some(report);
            }
            Err(e) => self.show_error("Import failed", e.as_ref()),
        }
    }

    /// List the files that had problems.
    fn ui_import_report(&mut self, ctx: &egui::Context) {
        let Some(report) = &self.import.report else {
            return;
        };
        let mut is_open = true;
        egui::Window::new("Import report")
            .open(&mut is_open)
            .collapsible(false)
            .default_width(480.0)
            .show(ctx, |ui| {
                ui.label(summary(report));
                egui::ScrollArea::vertical()
                    .max_height(320.0)
                    .show(ui, |ui| {
                        ui_files(ui, "Not imported", &report.failed);
                        let title = "Imported, but still on the camera or card";
                        ui_files(ui, title, &report.not_removed);
                    });
            });
        if !is_open {
            self.import.report = None;
        }
    }
}

impl Dialog {
    fn ui_source(&mut self, ui: &mut egui::Ui, settings: &mut ImportSettings) {
        ui.strong("From");
        ui_folder_field(ui, &mut self.source, "Folder with photos");
        match &self.cards {
            None => {
                ui.weak("Looking for cameras and memory cards…");
            }
            Some(cards) => {
                for card in cards {
                    let name = card.parent().unwrap_or(card).display();
                    if ui.button(format!("Memory card: {name}")).clicked() {
                        self.source = card.display().to_string();
                    }
                }
            }
        }
        ui.checkbox(&mut settings.include_subfolders, "Include subfolders");
        // Looking at a memory card can be slow, so not in every frame.
        if self.source != self.checked_source {
            self.checked_source.clone_from(&self.source);
            self.is_camera = is_on_camera(Path::new(self.source.trim()));
            self.error = None;
        }
    }

    fn ui_destination(&self, ui: &mut egui::Ui, settings: &mut ImportSettings) {
        ui.strong("Files");
        let mut copies_files = settings.copies_files || self.is_camera;
        ui.add_enabled_ui(!self.is_camera, |ui| {
            ui.radio_value(&mut copies_files, false, "Leave them where they are")
                .on_disabled_hover_text(
                    "Photos on a camera or memory card must be copied, \
                     because it will not always be connected",
                );
            ui.radio_value(&mut copies_files, true, "Copy them to this folder:");
        });
        if !self.is_camera {
            settings.copies_files = copies_files;
        }
        ui.add_enabled_ui(copies_files, |ui| {
            ui.indent("destination", |ui| {
                ui_folder_field(ui, &mut settings.destination, "Folder for the photos");
                ui.checkbox(
                    &mut settings.by_date,
                    "Use subfolders for year, month, and day",
                );
                ui.checkbox(
                    &mut settings.removes_source,
                    "Move: delete each photo from the source after checking its copy",
                );
            });
        });
    }
}

/// Render a field for the path of a folder, with a button to choose it.
fn ui_folder_field(ui: &mut egui::Ui, path: &mut String, hint: &str) {
    ui.horizontal(|ui| {
        ui.add(
            egui::TextEdit::singleline(path)
                .hint_text(hint)
                .desired_width(380.0),
        );
        if ui.button("Choose…").clicked() {
            let mut dialog = rfd::FileDialog::new();
            if Path::new(path).is_dir() {
                dialog = dialog.set_directory(&*path);
            }
            if let Some(folder) = dialog.pick_folder() {
                *path = folder.display().to_string();
            }
        }
    });
}

fn ui_files(ui: &mut egui::Ui, title: &str, files: &[FailedFile]) {
    if files.is_empty() {
        return;
    }
    ui.add_space(6.0);
    ui.strong(title);
    for file in files {
        ui.label(file.path.display().to_string());
        ui.weak(&file.reason);
    }
}

/// Names of a folder and the folders around it.
fn folder_path(folders: &[lumenark_core::Folder], id: FolderId) -> String {
    let mut names = Vec::new();
    let mut next = Some(id);
    while let Some(folder) = next.and_then(|id| folders.iter().find(|f| f.id == id)) {
        names.push(folder.name.as_str());
        next = folder.parent;
    }
    names.reverse();
    names.join(" / ")
}

fn summary(report: &ImportReport) -> String {
    let start = if report.is_cancelled {
        "Import stopped"
    } else {
        "Import finished"
    };
    let mut parts = vec![format!("{} added", report.added)];
    for (count, text) in [
        (report.duplicates, "already in the library"),
        (report.found_again, "found again"),
        (report.unsupported, "in other formats skipped"),
        (report.failed.len(), "failed"),
        (report.not_removed.len(), "not removed from the source"),
    ] {
        if count > 0 {
            parts.push(format!("{count} {text}"));
        }
    }
    format!("{start}: {}", parts.join(", "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_summary() {
        let mut report = ImportReport {
            added: 3,
            ..Default::default()
        };
        assert_eq!(summary(&report), "Import finished: 3 added");
        report.duplicates = 2;
        report.is_cancelled = true;
        let expected = "Import stopped: 3 added, 2 already in the library";
        assert_eq!(summary(&report), expected);
    }

    #[test]
    fn test_folder_path() {
        let folder = |id, parent: Option<i64>, name: &str| lumenark_core::Folder {
            id: FolderId(id),
            parent: parent.map(FolderId),
            name: name.into(),
        };
        let folders = [folder(1, None, "Trips"), folder(2, Some(1), "Italy")];
        assert_eq!(folder_path(&folders, FolderId(2)), "Trips / Italy");
    }
}
