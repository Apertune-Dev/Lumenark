//! Finding out which files are missing, and connecting photos with their files again.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use eframe::egui;
use lumenark_catalog::Catalog;
use lumenark_core::ImageId;
use lumenark_services::{
    FileSearch, FileSearchReport, ImportProgress, find_missing_files, missing_photos,
};

use crate::app::{LumenarkApp, Module};
use crate::library::view::{LibraryView, PhotoAction, photo_count};
use crate::tasks::{TaskError, TaskResult};

pub(crate) struct MissingFiles {
    /// Whether the files must be checked again.
    is_outdated: bool,
    is_checking: bool,
    search: Option<Arc<ImportProgress>>,
}

impl Default for MissingFiles {
    fn default() -> Self {
        Self {
            is_outdated: true,
            is_checking: false,
            search: None,
        }
    }
}

impl MissingFiles {
    /// Check all files again soon.
    pub fn check(&mut self) {
        self.is_outdated = true;
    }

    /// Whether a task uses the catalog.
    pub fn is_running(&self) -> bool {
        self.is_checking || self.search.is_some()
    }

    /// Prepare for the end of the app. Files that were found stay.
    pub fn cancel(&self) {
        if let Some(progress) = &self.search {
            progress.cancel();
        }
    }
}

impl LibraryView {
    /// Whether the file of a photo does not exist, as far as it is known.
    pub(crate) fn is_missing(&self, id: ImageId) -> bool {
        self.missing.contains(&id)
    }

    /// Remember what creating a thumbnail found out about a file.
    pub(crate) fn set_missing(&mut self, id: ImageId, is_missing: bool) {
        let has_changed = if is_missing {
            self.missing.insert(id)
        } else {
            self.missing.remove(&id)
        };
        if has_changed {
            self.refresh();
        }
    }

    /// Render the buttons for finding the files of the photos `ids`.
    pub(crate) fn ui_missing_actions(
        &self,
        ui: &mut egui::Ui,
        ids: &[ImageId],
        action: &mut Option<PhotoAction>,
    ) {
        if !ids.iter().any(|id| self.is_missing(*id)) {
            return;
        }
        if ids.len() == 1 {
            let hint = "Choose where the file is now. Other missing photos that were moved in the \
                        same way are found as well";
            let button = ui.button("Find missing file…").on_hover_text(hint);
            if button.clicked() {
                *action = Some(PhotoAction::FindFile);
            }
        }
        if ui_search_button(ui) {
            *action = Some(PhotoAction::SearchFolder);
        }
    }

    /// Render a line about photos without a file, if there are any. Returns whether the user wants
    /// to search for them.
    pub(crate) fn ui_missing_filter(&mut self, ui: &mut egui::Ui) -> bool {
        if self.missing.is_empty() {
            return false;
        }
        let mut is_searching = false;
        ui.horizontal_wrapped(|ui| {
            let text = format!("Missing files: {}", self.missing_count);
            let hint =
                "Their files were moved, renamed, or deleted, or their disk is not connected";
            ui.colored_label(ui.visuals().error_fg_color, text)
                .on_hover_text(hint);
            let button = ui.selectable_label(self.shows_only_missing, "Show only these");
            if button.clicked() {
                self.shows_only_missing = !self.shows_only_missing;
                self.refresh();
            }
            is_searching = ui_search_button(ui);
        });
        is_searching
    }
}

fn ui_search_button(ui: &mut egui::Ui) -> bool {
    let hint = "Looks for all missing files of the library in a folder and its subfolders, by \
                name and content";
    let button = ui.button("Search a folder for missing files…");
    button.on_hover_text(hint).clicked()
}

impl LumenarkApp {
    /// Check in the background which files are missing, if it is time to.
    pub(crate) fn check_files(&mut self, ctx: &egui::Context) {
        let has_focus = |event: &egui::Event| matches!(event, egui::Event::WindowFocused(true));
        if !self.library.missing.is_empty() && ctx.input(|i| i.events.iter().any(has_focus)) {
            // A disk may be connected now.
            self.missing_files.check();
        }
        let Some(catalog) = &self.catalog else { return };
        if !self.missing_files.is_outdated
            || self.missing_files.is_running()
            || self.import.is_running()
            || self.backup_window.uses_catalog()
        {
            return;
        }
        self.missing_files.is_outdated = false;
        self.missing_files.is_checking = true;
        let path = catalog.path().to_path_buf();
        let work = move || missing_photos(&Catalog::open(&path)?);
        self.tasks.run(ctx, work, TaskResult::FilesChecked);
    }

    pub(crate) fn finish_checking_files(&mut self, result: Result<HashSet<ImageId>, TaskError>) {
        self.missing_files.is_checking = false;
        let missing = match result {
            Ok(missing) => missing,
            Err(e) => return self.show_error("Failed to check the files", e.as_ref()),
        };
        // Those that were found again have no thumbnail yet.
        for id in self.library.missing.difference(&missing) {
            self.library.thumbnails.invalidate(*id);
        }
        if missing != self.library.missing {
            self.library.missing = missing;
            self.library.refresh();
        }
    }

    /// Ask for the new file of a photo.
    pub(crate) fn find_file(&mut self, ctx: &egui::Context, photo: ImageId) {
        let Some(image) = self.library.library.image(photo) else {
            return;
        };
        if let Some(path) = choose_file(&image.path) {
            self.search_files(ctx, FileSearch::File { photo, path });
        }
    }

    /// Ask for a folder with missing files.
    pub(crate) fn search_folder(&mut self, ctx: &egui::Context) {
        if let Some(folder) = choose_folder() {
            self.search_files(ctx, FileSearch::Folder(folder));
        }
    }

    fn search_files(&mut self, ctx: &egui::Context, search: FileSearch) {
        if self.missing_files.search.is_some() || self.import.is_running() {
            self.show_status("Wait until the current search or import is finished");
            return;
        }
        let Some(catalog) = &self.catalog else { return };
        let progress = Arc::new(ImportProgress::default());
        self.missing_files.search = Some(Arc::clone(&progress));
        let path = catalog.path().to_path_buf();
        let work = move || {
            let catalog = Catalog::open(&path)?;
            catalog.set_patient()?;
            find_missing_files(&catalog, &search, &progress)
        };
        self.tasks.run(ctx, work, TaskResult::FilesFound);
        self.show_status("Looking for missing files…");
    }

    pub(crate) fn finish_finding_files(
        &mut self,
        ctx: &egui::Context,
        result: Result<FileSearchReport, TaskError>,
    ) {
        self.missing_files.search = None;
        // Some may have been found before an error.
        self.missing_files.check();
        self.refresh_catalog_info();
        let report = match result {
            Ok(report) => report,
            Err(e) => return self.show_error("No file was found again", e.as_ref()),
        };
        for id in &report.found {
            self.library.missing.remove(id);
            self.library.thumbnails.invalidate(*id);
        }
        self.reopen_found(ctx, &report.found);
        let text = found_text(&report);
        match report.failed.first() {
            Some(first) => {
                let reason = format!("{}: {}", first.path.display(), first.reason);
                let text = format!("{text}, {} not read", report.failed.len());
                self.show_error(&text, &std::io::Error::other(reason));
            }
            None => self.show_status(text),
        }
    }

    /// Open the photo again if it was open before its file was moved.
    pub(crate) fn reopen_found(&mut self, ctx: &egui::Context, found: &[ImageId]) {
        let open = self.session.as_ref().map(|session| session.image_ref().id);
        let Some(id) = open.filter(|id| found.contains(id)) else {
            return;
        };
        if !self.may_close_session() {
            return;
        }
        let image = self.catalog.as_ref().map(|catalog| catalog.get_image(id));
        self.close_removed_photo(&[id]);
        if self.module == Module::Develop
            && let Some(Ok((image, _))) = image
        {
            self.open(ctx, image.path, Some(id));
        }
    }

    /// Render the progress in the status bar.
    pub(crate) fn ui_search_progress(&self, ui: &mut egui::Ui) {
        let Some(progress) = &self.missing_files.search else {
            return;
        };
        if progress.is_cancelled() {
            ui.label("Stopping…");
        } else if ui.small_button("Stop search").clicked() {
            progress.cancel();
        }
        let (done, total) = progress.files();
        let bar = egui::ProgressBar::new(done as f32 / total.max(1) as f32)
            .desired_width(160.0)
            .text(format!("{done} of {total}"));
        ui.add(bar);
        ui.ctx().request_repaint_after(Duration::from_millis(200));
    }
}

fn found_text(report: &FileSearchReport) -> String {
    let start = if report.is_cancelled {
        "Search stopped"
    } else {
        "Search finished"
    };
    let mut text = format!("{start}: {} found again", photo_count(report.found_files));
    if report.found_companions > 0 {
        text += &format!(", {} JPEG of RAW photos", report.found_companions);
    }
    if report.still_missing > 0 {
        text += &format!(", {} still missing", report.still_missing);
    }
    text
}

fn choose_file(old: &Path) -> Option<PathBuf> {
    let name = old.file_name().unwrap_or_default().display();
    let mut dialog = rfd::FileDialog::new().set_title(format!("Find {name}"));
    if let Some(folder) = old.ancestors().skip(1).find(|folder| folder.is_dir()) {
        dialog = dialog.set_directory(folder);
    }
    dialog.pick_file()
}

fn choose_folder() -> Option<PathBuf> {
    let title = "Search a folder for missing files";
    rfd::FileDialog::new().set_title(title).pick_folder()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_found_text() {
        let mut report = FileSearchReport {
            found_files: 1,
            ..Default::default()
        };
        assert_eq!(found_text(&report), "Search finished: 1 photo found again");
        report.found_companions = 2;
        report.still_missing = 3;
        let expected =
            "Search finished: 1 photo found again, 2 JPEG of RAW photos, 3 still missing";
        assert_eq!(found_text(&report), expected);
    }
}
