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
use crate::labeled_progress::labeled_progress;
use crate::library::view::{LibraryView, PhotoAction};
use crate::localization::{Localizer, MessageArgs, MessageId, TECHNICAL_DETAILS};
use crate::tasks::{TaskError, TaskResult};

pub(crate) struct MissingFiles {
    /// Whether the files must be checked again.
    is_outdated: bool,
    is_checking: bool,
    search: Option<Arc<ImportProgress>>,
    /// Folders of projects that may have been moved, before and after. Searched when nothing else
    /// is running.
    moved: Vec<[PathBuf; 2]>,
    /// Whether the result only matters if files were missing.
    is_quiet: bool,
}

impl Default for MissingFiles {
    fn default() -> Self {
        Self {
            is_outdated: true,
            is_checking: false,
            search: None,
            moved: Vec::new(),
            is_quiet: false,
        }
    }
}

impl MissingFiles {
    /// Check all files again soon.
    pub fn check(&mut self) {
        self.is_outdated = true;
    }

    /// Find the photos of a folder that may have been moved, soon.
    pub fn follow_folder(&mut self, from: PathBuf, to: PathBuf) {
        self.moved.push([from, to]);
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
        localization: &Localizer,
        action: &mut Option<PhotoAction>,
    ) {
        if !ids.iter().any(|id| self.is_missing(*id)) {
            return;
        }
        if ids.len() == 1 {
            let hint = localization.text(MessageId::LibraryFindMissingFileHint);
            let button = ui
                .button(localization.text(MessageId::LibraryFindMissingFile))
                .on_hover_text(hint);
            if button.clicked() {
                *action = Some(PhotoAction::FindFile);
            }
        }
        if ui_search_button(ui, localization) {
            *action = Some(PhotoAction::SearchFolder);
        }
    }

    /// Render a line about photos without a file, if there are any. Returns whether the user wants
    /// to search for them.
    pub(crate) fn ui_missing_filter(
        &mut self,
        ui: &mut egui::Ui,
        localization: &Localizer,
    ) -> bool {
        if self.missing.is_empty() {
            return false;
        }
        let mut is_searching = false;
        ui.horizontal_wrapped(|ui| {
            let args = MessageArgs::new().with("count", self.missing_count);
            let text = localization.format(MessageId::LibraryMissingFiles, &args);
            let hint = localization.text(MessageId::LibraryMissingFilesHint);
            ui.colored_label(ui.visuals().error_fg_color, text)
                .on_hover_text(hint);
            let button = ui.selectable_label(
                self.shows_only_missing,
                localization.text(MessageId::LibraryShowOnlyThese),
            );
            if button.clicked() {
                self.shows_only_missing = !self.shows_only_missing;
                self.refresh();
            }
            is_searching = ui_search_button(ui, localization);
        });
        is_searching
    }
}

fn ui_search_button(ui: &mut egui::Ui, localization: &Localizer) -> bool {
    let hint = localization.text(MessageId::LibrarySearchFolderHint);
    let button = ui.button(localization.text(MessageId::LibrarySearchFolderButton));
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
        if self.missing_files.is_running()
            || self.import.is_running()
            || self.backup_window.uses_catalog()
        {
            return;
        }
        if let Some([from, to]) = self.missing_files.moved.pop() {
            return self.search_files(ctx, FileSearch::Moved { from, to });
        }
        let Some(catalog) = &self.catalog else { return };
        if !self.missing_files.is_outdated {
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
            Err(e) => return self.show_task_error(MessageId::ErrorCheckFiles, e.as_ref()),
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
        let localization = self.localization.clone();
        if let Some(path) = choose_file(&image.path, &localization) {
            self.search_files(ctx, FileSearch::File { photo, path });
        }
    }

    /// Ask for a folder with missing files.
    pub(crate) fn search_folder(&mut self, ctx: &egui::Context) {
        let localization = self.localization.clone();
        if let Some(folder) = choose_folder(&localization) {
            self.search_files(ctx, FileSearch::Folder(folder));
        }
    }

    fn search_files(&mut self, ctx: &egui::Context, search: FileSearch) {
        if self.missing_files.search.is_some() || self.import.is_running() {
            self.show_message(MessageId::StatusWaitSearchImport, &MessageArgs::new());
            return;
        }
        let Some(catalog) = &self.catalog else { return };
        let progress = Arc::new(ImportProgress::default());
        self.missing_files.search = Some(Arc::clone(&progress));
        let is_quiet = matches!(search, FileSearch::Moved { .. });
        self.missing_files.is_quiet = is_quiet;
        let path = catalog.path().to_path_buf();
        let work = move || {
            let catalog = Catalog::open(&path)?;
            catalog.set_patient()?;
            find_missing_files(&catalog, &search, &progress)
        };
        self.tasks.run(ctx, work, TaskResult::FilesFound);
        if !is_quiet {
            self.show_message(MessageId::StatusLookingForMissing, &MessageArgs::new());
        }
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
            Err(e) => return self.show_task_error(MessageId::ErrorNoFileFound, e.as_ref()),
        };
        for id in &report.found {
            self.library.missing.remove(id);
            self.library.thumbnails.invalidate(*id);
        }
        self.reopen_found(ctx, &report.found);
        if self.missing_files.is_quiet && report == FileSearchReport::default() {
            return;
        }
        match report.failed.first() {
            Some(first) => {
                let reason = format!("{}: {}", first.path.display(), first.reason);
                let args = found_args(&report, Some(&reason));
                let error = std::io::Error::other(reason.clone());
                self.show_message_error_with_args(MessageId::StatusSearchResult, &args, &error);
            }
            None => {
                let args = found_args(&report, None);
                self.show_message(MessageId::StatusSearchResult, &args);
            }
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
        let localization = self.localization.clone();
        if progress.is_cancelled() {
            ui.label(localization.text(MessageId::LibraryStopping));
        } else if ui
            .small_button(localization.text(MessageId::LibraryStopSearch))
            .clicked()
        {
            progress.cancel();
        }
        let (done, total) = progress.files();
        let args = MessageArgs::new().with("done", done).with("total", total);
        let share = done as f32 / total.max(1) as f32;
        let text = localization.format(MessageId::LibraryProgressOf, &args);
        labeled_progress(ui, share, 160.0, text);
        ui.ctx().request_repaint_after(Duration::from_millis(200));
    }
}

/// The arguments of the search-result status. `details` is the raw reason of
/// the first file that could not be read, if any.
fn found_args<'a>(report: &FileSearchReport, details: Option<&'a str>) -> MessageArgs<'a> {
    let kind = |count: usize| if count == 0 { "zero" } else { "nonzero" };
    MessageArgs::new()
        .with(
            "state",
            if report.is_cancelled {
                "stopped"
            } else {
                "finished"
            },
        )
        .with("found", report.found_files)
        .with("companions-kind", kind(report.found_companions))
        .with("companions", report.found_companions)
        .with("missing-kind", kind(report.still_missing))
        .with("missing", report.still_missing)
        .with("failed-kind", kind(report.failed.len()))
        .with("failed", report.failed.len())
        .with(
            "details-kind",
            if details.is_some() { "nonzero" } else { "zero" },
        )
        .with(TECHNICAL_DETAILS, details.unwrap_or(""))
}

fn choose_file(old: &Path, localization: &Localizer) -> Option<PathBuf> {
    let name = format!("{}", old.file_name().unwrap_or_default().display());
    let args = MessageArgs::new().with("name", name.as_str());
    let title = localization.format(MessageId::LibraryFindFileDialogTitle, &args);
    let mut dialog = rfd::FileDialog::new().set_title(title);
    if let Some(folder) = old.ancestors().skip(1).find(|folder| folder.is_dir()) {
        dialog = dialog.set_directory(folder);
    }
    dialog.pick_file()
}

fn choose_folder(localization: &Localizer) -> Option<PathBuf> {
    let title = localization.text(MessageId::LibrarySearchFolderDialogTitle);
    rfd::FileDialog::new().set_title(title).pick_folder()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_found_text() {
        let localization = Localizer::bootstrap();
        let text = |report: &FileSearchReport, details: Option<&str>| {
            let args = found_args(report, details);
            localization.format(MessageId::StatusSearchResult, &args)
        };
        let mut report = FileSearchReport {
            found_files: 1,
            ..Default::default()
        };
        assert_eq!(text(&report, None), "Search finished: 1 photo found again");
        report.found_companions = 2;
        report.still_missing = 3;
        let expected =
            "Search finished: 1 photo found again, 2 JPEG of RAW photos, 3 still missing";
        assert_eq!(text(&report, None), expected);
        report.is_cancelled = true;
        assert!(text(&report, None).starts_with("Search stopped: 1 photo found again"));
        report.failed.push(lumenark_services::FailedFile {
            path: "/photos/a.dng".into(),
            reason: "disk failure".into(),
        });
        let expected = "Search stopped: 1 photo found again, 2 JPEG of RAW photos, 3 still \
                        missing, 1 not read: /photos/a.dng: disk failure";
        assert_eq!(text(&report, Some("/photos/a.dng: disk failure")), expected);
    }
}
