//! Removing photos from the library, and moving their files to the trash.

use std::collections::HashSet;

use eframe::egui;
use lumenark_core::ImageId;
use lumenark_services::{SystemTrash, TrashFailure, TrashProblem, TrashReport};

use crate::app::{LumenarkApp, TrashProblemArgs, trash_problem_args};
use crate::library::sidebar::{ui_confirm_localized, ui_confirm_with_localized};
use crate::library::view::PhotoSelection;
use crate::localization::{Localizer, MessageArgs, MessageId, StatusMessage, TECHNICAL_DETAILS};

/// Keep removed IDs hidden when a stale in-memory model rebuilds the grid.
pub(super) fn retain_pending_removals(visible: &mut Vec<ImageId>, pending: &HashSet<ImageId>) {
    if !pending.is_empty() {
        visible.retain(|id| !pending.contains(id));
    }
}

/// Remove deleted catalog rows even when the post-delete library reload failed
/// and the in-memory model could not be refreshed.
pub(super) fn remove_from_grid(
    visible: &mut Vec<ImageId>,
    selection: &mut PhotoSelection,
    removed: &[ImageId],
) {
    let removed: HashSet<_> = removed.iter().collect();
    visible.retain(|id| !removed.contains(id));
    selection.retain(visible);
}

impl LumenarkApp {
    /// Ask before removing photos from the library.
    pub(super) fn ui_remove_photos(&mut self, ctx: &egui::Context) {
        let count = self.library.photos_to_remove.len();
        if count == 0 {
            return;
        }
        let localization = self.localization.clone();
        let args = MessageArgs::new().with("count", count);
        let title = localization.format(MessageId::LibraryRemoveQuestion, &args);
        let note_kind = self.note_kind_for_others(&self.library.photos_to_remove);
        let text = {
            let args = MessageArgs::new().with("note-kind", note_kind);
            localization.format(MessageId::LibraryRemoveText, &args)
        };
        let accept = localization.text(MessageId::LibraryRemoveConfirm);
        let Some(is_confirmed) = ui_confirm_localized(ctx, &localization, &title, &text, &accept)
        else {
            return;
        };
        let ids = std::mem::take(&mut self.library.photos_to_remove);
        if !is_confirmed {
            return;
        }
        // They can come back.
        if let Err(e) = self.save_edits() {
            return self.show_service_error(MessageId::ErrorSaveEdits, &e);
        }
        let result = self.change_library(|library, catalog| library.remove_photos(catalog, &ids));
        if result.is_some() {
            self.forget_removed_photos(&ids);
            let args = MessageArgs::new().with("count", count);
            self.show_message(MessageId::StatusRemovedFromLibrary, &args);
        }
    }

    /// Ask before moving photo files to the operating system trash.
    pub(super) fn ui_trash_photos(&mut self, ctx: &egui::Context) {
        let count = self.library.photos_to_trash.len();
        if count == 0 {
            return;
        }
        let localization = self.localization.clone();
        let args = MessageArgs::new().with("count", count);
        let title = localization.format(MessageId::LibraryTrashQuestion, &args);
        let note_kind = self.note_kind_for_others(&self.library.photos_to_trash);
        let text = {
            let args = MessageArgs::new().with("note-kind", note_kind);
            localization.format(MessageId::LibraryTrashText, &args)
        };
        let accept = localization.text(MessageId::ActionMoveToTrash);
        let answer = ui_confirm_with_localized(ctx, &localization, &title, &text, &accept, |ui| {
            ui.colored_label(
                ui.visuals().warn_fg_color,
                localization.text(MessageId::LibraryTrashWarning),
            );
        });
        let Some(is_confirmed) = answer else {
            return;
        };
        let ids = std::mem::take(&mut self.library.photos_to_trash);
        if !is_confirmed {
            return;
        }
        if !self.may_trash_files() {
            return;
        }
        if let Err(e) = self.save_edits() {
            return self.show_service_error(MessageId::ErrorTrashSaveEdits, &e);
        }
        let result = self.change_library(|library, catalog| {
            library.move_photos_to_trash(catalog, &ids, &SystemTrash)
        });
        if let Some(report) = result {
            self.finish_trash(report);
        }
    }

    /// Whether nothing else uses files of photos. Tells the user if something does.
    pub(crate) fn may_trash_files(&mut self) -> bool {
        let photo_work = self.is_loading
            || self.next_photos.is_running()
            || self.compare_loading
            || self.second_window.latest.is_loading()
            || self.similar.is_running()
            || self.merge.is_running()
            || self.library.thumbnails.is_running();
        let is_busy = self.import.is_running()
            || self.watch.is_running()
            || self.export_state.is_running()
            || self.sidecars.is_running()
            || photo_work;
        if is_busy {
            tracing::error!("Files were not moved because another operation is running");
            let status = StatusMessage::localized(
                &self.localization,
                MessageId::ErrorFilesNotMovedBusy,
                &MessageArgs::new(),
                true,
            );
            self.show_status_message(status);
        }
        !is_busy
    }

    /// Apply the app-side cleanup and present the result of a trash action.
    pub(crate) fn finish_trash(&mut self, mut report: TrashReport) {
        let removed = std::mem::take(&mut report.removed);
        let moved_files = report.moved_files;
        let failed = report.failed.len();
        self.library.trash_failures = report.failed;
        self.library.trash_refresh_error = report.refresh_error.take();
        if moved_files > 0 {
            self.missing_files.check();
        }
        if !removed.is_empty() {
            self.invalidate_pending_loads();
            self.forget_removed_photos(&removed);
        }
        let refresh_error = self.library.trash_refresh_error.clone();
        if failed > 0 || refresh_error.is_some() {
            let problem = refresh_error.or_else(|| {
                self.library
                    .trash_failures
                    .first()
                    .map(|failure| failure.reason.clone())
            });
            let args = trash_args(removed.len(), failed, moved_files, problem.as_ref());
            let error =
                std::io::Error::other(problem.as_ref().map(|p| p.to_string()).unwrap_or_default());
            self.show_message_error_with_args(MessageId::StatusTrash, &args.as_args(), &error);
        } else {
            let args = trash_args(removed.len(), failed, moved_files, None);
            self.show_message(MessageId::StatusTrash, &args.as_args());
        }
    }

    /// Show every failed unit and any files that were already moved.
    pub(super) fn ui_trash_report(&mut self, ctx: &egui::Context) {
        if self.library.trash_failures.is_empty() && self.library.trash_refresh_error.is_none() {
            return;
        }
        let failures = std::mem::take(&mut self.library.trash_failures);
        let refresh_error = self.library.trash_refresh_error.take();
        let localization = self.localization.clone();
        let mut close = false;
        let modal = egui::Modal::new(egui::Id::unique("trash failure report")).show(ctx, |ui| {
            ui.set_width(560.0);
            ui.heading(localization.text(MessageId::LibraryTrashReportTitle));
            ui.label(localization.text(MessageId::LibraryTrashReportText));
            if let Some(problem) = &refresh_error {
                let problem_args = trash_problem_args(problem);
                let args = MessageArgs::new()
                    .with("problem-kind", problem_args.key)
                    .with("problem-path", problem_args.path.as_str())
                    .with("problem-other", problem_args.other.as_str())
                    .with("problem-catalog-id", problem_args.catalog_id.as_str())
                    .with(TECHNICAL_DETAILS, problem_args.details.as_str());
                let text = localization.format(MessageId::TrashProblemText, &args);
                ui.colored_label(ui.visuals().error_fg_color, text);
            }
            egui::ScrollArea::vertical()
                .max_height(360.0)
                .show(ui, |ui| {
                    for failure in &failures {
                        ui.group(|ui| {
                            ui.label(trash_failure_text(failure, &localization));
                        });
                    }
                });
            if ui
                .button(localization.text(MessageId::ActionClose))
                .clicked()
            {
                close = true;
            }
        });
        if close || modal.should_close() {
            return;
        }
        self.library.trash_failures = failures;
        self.library.trash_refresh_error = refresh_error;
    }

    /// Close photos that are not in the library any more.
    pub(crate) fn forget_removed_photos(&mut self, ids: &[ImageId]) {
        if self.library.trash_refresh_error.is_some() {
            self.library
                .removed_pending_reload
                .extend(ids.iter().copied());
        }
        remove_from_grid(&mut self.library.visible, &mut self.library.selection, ids);
        let removed: HashSet<_> = ids.iter().collect();
        self.library.photos.retain(|id| !removed.contains(id));
        self.close_removed_photo(ids);
        if self.compare_photo_id.is_some_and(|id| ids.contains(&id)) {
            self.compare_active = false;
            self.compare_session = None;
            self.compare_photo_id = None;
            self.compare_loading = false;
        }
        self.loupe_active &= self.session.is_some();
        self.library.thumbnails.remove(ids);
        self.refresh_catalog_info();
    }
}

/// The arguments of the trash status. `problem` is the refresh error or the
/// first failure descriptor, if any.
pub(super) fn trash_args(
    removed: usize,
    failed: usize,
    files: usize,
    problem: Option<&TrashProblem>,
) -> crate::localization::OwnedMessageArgs {
    let kind = |count: usize| if count == 0 { "zero" } else { "nonzero" };
    let empty = TrashProblemArgs {
        key: "",
        path: String::new(),
        other: String::new(),
        catalog_id: String::new(),
        details: String::new(),
    };
    let owned;
    let problem_args = match problem {
        Some(problem) => {
            owned = trash_problem_args(problem);
            &owned
        }
        None => &empty,
    };
    MessageArgs::new()
        .with("removed-kind", kind(removed))
        .with("removed", removed)
        .with("failed-kind", kind(failed))
        .with("failed", failed)
        .with("files", files)
        .with(
            "details-kind",
            if problem.is_some() { "nonzero" } else { "zero" },
        )
        .with("problem-kind", problem_args.key)
        .with("problem-path", problem_args.path.as_str())
        .with("problem-other", problem_args.other.as_str())
        .with("problem-catalog-id", problem_args.catalog_id.as_str())
        .with(TECHNICAL_DETAILS, problem_args.details.as_str())
        .to_owned()
}

/// One complete trash-failure row. Paths and the original reason are raw values;
/// the row and its already-moved section come from the active catalog.
pub(super) fn trash_failure_text(failure: &TrashFailure, localization: &Localizer) -> String {
    let path = failure.path.display().to_string();
    let moved = failure
        .moved
        .iter()
        .map(|path| format!("\n• {}", path.display()))
        .collect::<String>();
    let problem_args = trash_problem_args(&failure.reason);
    let args = MessageArgs::new()
        .with("path", path.as_str())
        .with("problem-kind", problem_args.key)
        .with("problem-path", problem_args.path.as_str())
        .with("problem-other", problem_args.other.as_str())
        .with("problem-catalog-id", problem_args.catalog_id.as_str())
        .with(TECHNICAL_DETAILS, problem_args.details.as_str())
        .with(
            "moved-kind",
            if failure.moved.is_empty() {
                "zero"
            } else {
                "nonzero"
            },
        )
        .with("moved", moved.as_str());
    localization.format(MessageId::LibraryTrashFailure, &args)
}
