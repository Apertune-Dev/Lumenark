//! Opening photos, and closing them.

use std::path::PathBuf;

use eframe::egui;
use lumenark_core::{ImageFormat, ImageId};
use lumenark_services::{
    ImageSession, ImportReport, LoadedPhoto, log_opened_photo, log_photo_to_open, open_loaded,
    photo_path,
};
use tracing::error;

use crate::app::{LumenarkApp, Module};
use crate::localization::{LoadedPhotoStatus, Localizer, MessageArgs, MessageId, StatusMessage};
use crate::problem_reports::photo_text;
use crate::tasks::{TaskError, TaskResult};

/// A photo that the user wants to open.
pub(crate) struct OpenRequest {
    pub path: PathBuf,
    pub variant: Option<ImageId>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OpeningReportKind {
    Develop,
    Combined,
    Comments,
}

impl OpeningReportKind {
    fn key(self) -> &'static str {
        match self {
            Self::Develop => "develop",
            Self::Combined => "combined",
            Self::Comments => "comments",
        }
    }
}

fn opening_report_kind(develop: bool, comments: bool) -> Option<OpeningReportKind> {
    match (develop, comments) {
        (true, true) => Some(OpeningReportKind::Combined),
        (true, false) => Some(OpeningReportKind::Develop),
        (false, true) => Some(OpeningReportKind::Comments),
        (false, false) => None,
    }
}

fn opening_report_status(
    localization: &Localizer,
    kind: OpeningReportKind,
    filename: &str,
) -> StatusMessage {
    let args = MessageArgs::new()
        .with("report-kind", kind.key())
        .with("filename", filename);
    StatusMessage::localized(localization, MessageId::OpeningReportTitle, &args, false)
}

impl LumenarkApp {
    /// Ask for an image file and open it, for when there is no library.
    pub(crate) fn open_with_dialog(&mut self, ctx: &egui::Context) {
        // Some systems tell upper and lower case apart. Cameras use upper case.
        let lower = ImageFormat::SUPPORTED_EXTENSIONS.map(String::from);
        let upper = lower.clone().map(|extension| extension.to_uppercase());
        let extensions = [lower, upper].concat();
        let file = rfd::FileDialog::new()
            .add_filter(
                self.localization.text(MessageId::FileFilterPhotos),
                &extensions,
            )
            .pick_file();

        if let Some(path) = file {
            self.open(ctx, path, None);
        }
    }

    /// Load an image in the background and show it when it is ready. Until then,
    /// and if it fails, the current image stays open. `variant` chooses one of its
    /// virtual copies.
    pub(crate) fn open(&mut self, ctx: &egui::Context, path: PathBuf, variant: Option<ImageId>) {
        self.second_window.stop_following();
        self.load(ctx, path, variant);
    }

    /// Like [`open`](Self::open). If only the second window shows the photo, the Library stays
    /// open.
    pub(crate) fn load(&mut self, ctx: &egui::Context, path: PathBuf, variant: Option<ImageId>) {
        self.waiting = None;
        let path = match &self.catalog {
            Some(catalog) if variant.is_none() => match photo_path(catalog, path) {
                Ok(path) => path,
                Err(e) => return self.show_service_error(MessageId::ErrorOpenPhoto, &e),
            },
            _ => path,
        };
        if let Some(open) = self.session.as_ref().map(ImageSession::image_ref)
            && open.path == path
            && variant == Some(open.id)
        {
            // Forget another photo that is still loading.
            self.opening = None;
            self.is_outdated_load = self.is_loading;
            if !self.loupe_active && !self.compare_active {
                self.set_module(Module::Develop);
            }
            return;
        }
        self.opening = variant;
        if self.is_loading {
            if variant.is_some() && variant == self.requested_variant {
                self.is_outdated_load = false;
                return;
            }
            self.waiting = Some(OpenRequest { path, variant });
            return;
        }
        log_photo_to_open(&path.extension().unwrap_or_default().to_string_lossy());
        self.is_loading = true;
        self.is_outdated_load = false;
        self.requested_variant = variant;
        self.next_photos.start_waiting(ctx);
        let path_text = path.display().to_string();
        let args = MessageArgs::new().with("path", path_text.as_str());
        self.show_message(MessageId::StatusOpeningPhoto, &args);

        self.start_loading(ctx, path);
    }

    /// Forget a photo that is still loading.
    pub(crate) fn cancel_opening(&mut self) {
        self.waiting = None;
        self.opening = None;
        self.requested_variant = None;
        self.is_outdated_load = self.is_loading;
        self.second_window.stop_following();
    }

    /// Invalidate queued load results after their catalog entries were removed.
    pub(crate) fn invalidate_pending_loads(&mut self) {
        self.cancel_opening();
        self.is_outdated_load = true;
        self.next_photos.cancel();
    }

    /// Load a photo into the compare view's right side (the candidate).
    ///
    /// Unlike [`open`](Self::open), this does not touch the main session
    /// and never switches modules.
    pub(crate) fn compare_open(&mut self, ctx: &egui::Context, id: ImageId) {
        let Some(image) = self.library.library.image(id) else {
            return;
        };
        if self.library.shared.is_awaited(id) {
            return self.show_needs_original();
        }
        let path = image.path.clone();
        self.compare_photo_id = Some(id);
        self.compare_session = None;
        self.compare_loading = true;
        self.compare_preview.invalidate();

        let work = self.loading_work(path);
        let to_result = move |result| TaskResult::CompareLoaded { id, result };
        self.tasks.run(ctx, work, to_result);
    }

    /// Show a photo that was loaded, or load the one that the user chose meanwhile.
    pub(super) fn finish_loading(
        &mut self,
        ctx: &egui::Context,
        result: Result<Box<LoadedPhoto>, TaskError>,
    ) {
        self.is_loading = false;
        // The other photo was read, and may not be shown after all.
        let open = self.session.as_ref().map(photo_text);
        log_opened_photo(open.as_deref().unwrap_or("none"));
        if let Some(OpenRequest { path, variant }) = self.waiting.take() {
            self.load(ctx, path, variant);
            return;
        }
        if std::mem::take(&mut self.is_outdated_load) {
            self.show_message(MessageId::StatusReady, &MessageArgs::new());
            return;
        }
        self.opening = None;
        let photo = match result {
            Ok(photo) => photo,
            Err(e) => return self.show_message_error(MessageId::ErrorOpenImage, e.as_ref()),
        };
        self.keep_for_later(&photo);
        // Saves edits first, in case it is the same photo.
        if !self.may_close_session() {
            self.show_message(MessageId::StatusReady, &MessageArgs::new());
            return;
        }
        let foreign_fields: Vec<String> = self
            .catalog
            .as_ref()
            .map(|catalog| photo.foreign_edits(catalog))
            .unwrap_or_default()
            .iter()
            .map(|name| (*name).to_string())
            .collect();
        let comment_issues = self
            .catalog
            .as_ref()
            .map(|catalog| photo.comment_issues(catalog).to_vec())
            .unwrap_or_default();
        match open_loaded(self.catalog.as_ref(), *photo, self.requested_variant) {
            Ok(session) => {
                let info = session.image_ref();
                let mut import_report = ImportReport {
                    comment_issues,
                    ..Default::default()
                };
                let mut has_develop_report = false;
                if let Some(report) = session.develop_report() {
                    let applied = report.applicable && report.has_mapped_fields();
                    import_report.develop.push(report.summary(info.id, applied));
                    has_develop_report = true;
                }
                let report_kind = opening_report_kind(
                    has_develop_report,
                    !import_report.comment_issues.is_empty(),
                );
                if let Some(kind) = report_kind {
                    let summary = opening_report_status(&self.localization, kind, &info.filename);
                    self.import.show_report(summary, import_report);
                }
                let loaded = LoadedPhotoStatus::new(
                    info.filename.clone(),
                    info.width,
                    info.height,
                    foreign_fields,
                );
                let status = StatusMessage::loaded_photo(&self.localization, loaded);
                self.show_status_message(status);
                self.show_session(session);
                self.apply_project_develop_preset();
                if self.shows_in_develop(self.requested_variant) {
                    self.set_module(Module::Develop);
                }
            }
            Err(e) => self.show_service_error(MessageId::ErrorOpenImage, &e),
        }
    }

    /// Apply the current project's default develop preset to a photo that has
    /// no edits yet. Does nothing outside a project, without a configured
    /// preset, when the preset name is unknown, or when the photo already
    /// has edits — existing edits always win.
    fn apply_project_develop_preset(&mut self) {
        if self.is_open_photo_locked() {
            return;
        }
        let Some(preset_name) = self
            .current_project_settings()
            .and_then(|s| s.default_develop_preset)
        else {
            return;
        };
        let Some(preset) = self.preset_store.find(&preset_name).cloned() else {
            return;
        };
        let Some(session) = &mut self.session else {
            return;
        };
        let graph = session.graph();
        if !graph.edited_categories().is_empty() || graph.look.is_some() {
            return;
        }
        preset.apply_to_graph(session.graph_mut());
        session.finish_step();
        self.mark_edits_dirty();
        let args = MessageArgs::new().with("preset-name", preset_name.as_str());
        self.show_message(MessageId::StatusProjectPresetApplied, &args);
    }

    /// Show a photo loaded for the compare view's right side.
    pub(super) fn finish_compare_loading(
        &mut self,
        _ctx: &egui::Context,
        id: ImageId,
        result: Result<Box<LoadedPhoto>, TaskError>,
    ) {
        // Ignore results for a photo that is no longer the candidate.
        if self.compare_photo_id != Some(id) {
            return;
        }
        self.compare_loading = false;
        let photo = match result {
            Ok(photo) => photo,
            Err(e) => {
                return self.show_message_error(MessageId::ErrorOpenComparePhoto, e.as_ref());
            }
        };
        match open_loaded(self.catalog.as_ref(), *photo, Some(id)) {
            Ok(session) => {
                // The reference can already be zoomed in.
                self.compare_canvas.set_view(self.canvas.view());
                self.compare_session = Some(session);
            }
            Err(e) => self.show_service_error(MessageId::ErrorOpenComparePhoto, &e),
        }
    }

    /// Replace the open image.
    fn show_session(&mut self, session: ImageSession) {
        log_opened_photo(&photo_text(&session));
        self.canvas.reset_view();
        if !self.follows_latest_capture() {
            self.second_window.canvas.reset_view();
        }
        self.histogram.reset();
        self.layer_thumbnails.clear();
        self.session = Some(session);
        self.show_other_edits();
    }

    /// Close the open photo if it was removed from the library. Its edits are gone.
    pub(crate) fn close_removed_photo(&mut self, removed: &[ImageId]) {
        self.export_state.remove(removed);
        let is_removed = |s: &ImageSession| removed.contains(&s.image_ref().id);
        if self.session.as_ref().is_some_and(is_removed) {
            self.session = None;
            self.unsaved_edits = false;
            self.histogram.reset();
            self.show_other_edits();
        }
    }

    /// Close all photos without saving, before the catalog is replaced.
    pub(crate) fn close_everything(&mut self) {
        self.export_state.clear();
        self.session = None;
        self.unsaved_edits = false;
        self.cancel_opening();
        self.next_photos.clear();
        self.second_window.latest.clear();
        self.compare_session = None;
        self.compare_photo_id = None;
        self.compare_loading = false;
        self.compare_active = false;
        self.loupe_active = false;
        self.variants.clear();
        self.similar.close();
        self.merge.close();
        self.histogram.reset();
        self.show_other_edits();
        self.set_module(Module::Library);
    }

    /// Save edits before other ones are shown. If that fails, ask the user whether
    /// to lose them. Returns `false` if they must stay open.
    pub(crate) fn may_close_session(&mut self) -> bool {
        let Err(e) = self.save_edits() else {
            return true;
        };
        error!(error = %e, "Failed to save edits");
        let details = e.to_string();
        let args =
            MessageArgs::new().with(crate::localization::TECHNICAL_DETAILS, details.as_str());
        let description = self
            .localization
            .format(MessageId::DialogEditsSaveConfirm, &args);
        let answer = rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Warning)
            .set_title(self.localization.text(MessageId::MainWindowTitle))
            .set_description(description)
            .set_buttons(rfd::MessageButtons::YesNo)
            .show();
        let may_close = answer == rfd::MessageDialogResult::Yes;
        self.unsaved_edits = !may_close;
        may_close
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opening_report_titles_cover_every_report_combination() {
        let localization = Localizer::bootstrap();
        let cases = [
            (false, false, None, None),
            (
                true,
                false,
                Some(OpeningReportKind::Develop),
                Some("Develop compatibility for photo.jpg"),
            ),
            (
                false,
                true,
                Some(OpeningReportKind::Comments),
                Some("Comment import problems for photo.jpg"),
            ),
            (
                true,
                true,
                Some(OpeningReportKind::Combined),
                Some("Import reports for photo.jpg"),
            ),
        ];
        for (develop, comments, expected_kind, expected_text) in cases {
            let kind = opening_report_kind(develop, comments);
            assert_eq!(kind, expected_kind);
            if let (Some(kind), Some(expected)) = (kind, expected_text) {
                assert_eq!(
                    opening_report_status(&localization, kind, "photo.jpg").text(),
                    expected
                );
            }
        }
    }

    #[test]
    fn save_confirmation_preserves_the_two_newlines() {
        let localization = Localizer::bootstrap();
        let args = MessageArgs::new().with(crate::localization::TECHNICAL_DETAILS, "disk failure");
        assert_eq!(
            localization.format(MessageId::DialogEditsSaveConfirm, &args),
            "Your latest edits could not be saved: disk failure\n\nContinue and lose them?"
        );
    }
}
