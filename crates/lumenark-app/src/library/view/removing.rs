//! Removing photos from the library, and moving their files to the trash.

use std::collections::HashSet;

use eframe::egui;
use lumenark_core::ImageId;
use lumenark_services::{SystemTrash, TrashFailure, TrashReport};

use crate::app::LumenarkApp;
use crate::library::sidebar::{ui_confirm, ui_confirm_with};
use crate::library::view::{PhotoSelection, photo_count};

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
        let title = format!("Remove {} from the library?", photo_count(count));
        let mut text = "Their edits, ratings, and keywords are deleted. You can undo this until \
                        you close Lumenark. The files stay on disk. To hide photos only here, \
                        remove them from the folder instead."
            .to_string();
        if let Some(note) = self.note_for_others(&self.library.photos_to_remove) {
            text += note;
        }
        let Some(is_confirmed) = ui_confirm(ctx, &title, &text, "Remove from the library") else {
            return;
        };
        let ids = std::mem::take(&mut self.library.photos_to_remove);
        if !is_confirmed {
            return;
        }
        // They can come back.
        if let Err(e) = self.save_edits() {
            return self.show_error("Failed to save the edits", &e);
        }
        let result = self.change_library(|library, catalog| library.remove_photos(catalog, &ids));
        if result.is_some() {
            self.forget_removed_photos(&ids);
            self.show_status(format!("Removed {} from the library", photo_count(count)));
        }
    }

    /// Ask before moving photo files to the operating system trash.
    pub(super) fn ui_trash_photos(&mut self, ctx: &egui::Context) {
        let count = self.library.photos_to_trash.len();
        if count == 0 {
            return;
        }
        let title = format!("Move {} to the trash?", photo_count(count));
        let note = self.note_for_others(&self.library.photos_to_trash);
        let text = format!("{}{}", trash_confirmation_text(), note.unwrap_or_default());
        let answer = ui_confirm_with(ctx, &title, &text, "Move to trash", |ui| {
            ui.colored_label(
                ui.visuals().warn_fg_color,
                "⚠ Files leave their current folders. This is separate from catalog-only removal",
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
            return self.show_error("Files were not moved because saving the edits failed", &e);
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
            || self.similar.is_running()
            || self.merge.is_running()
            || self.library.thumbnails.is_running();
        let is_busy = self.import.is_running()
            || self.watch.is_running()
            || self.export_state.is_running()
            || self.sidecars.is_running()
            || photo_work;
        if is_busy {
            self.show_error(
                "Files were not moved",
                &std::io::Error::other(
                    "Wait for imports, watched folders, exports, sidecar writing, and photo loads to finish, then try again",
                ),
            );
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
        let summary = trash_status_text(removed.len(), failed, moved_files);
        let refresh_error = self.library.trash_refresh_error.clone();
        if failed > 0 || refresh_error.is_some() {
            let reason = refresh_error
                .or_else(|| {
                    self.library
                        .trash_failures
                        .first()
                        .map(|failure| failure.reason.clone())
                })
                .unwrap_or_else(|| "See the report".to_string());
            self.show_error(&summary, &std::io::Error::other(reason));
        } else {
            self.show_status(summary);
        }
    }

    /// Show every failed unit and any files that were already moved.
    pub(super) fn ui_trash_report(&mut self, ctx: &egui::Context) {
        if self.library.trash_failures.is_empty() && self.library.trash_refresh_error.is_none() {
            return;
        }
        let failures = std::mem::take(&mut self.library.trash_failures);
        let refresh_error = self.library.trash_refresh_error.take();
        let mut close = false;
        let modal = egui::Modal::new(egui::Id::unique("trash failure report")).show(ctx, |ui| {
            ui.set_width(560.0);
            ui.heading("⚠ Trash action needs attention");
            ui.label(
                "Failed photos remain in the library. Already-moved files are in the OS trash \
                 and cannot be rolled back by Lumenark",
            );
            if let Some(error) = &refresh_error {
                ui.colored_label(ui.visuals().error_fg_color, error);
            }
            egui::ScrollArea::vertical()
                .max_height(360.0)
                .show(ui, |ui| {
                    for failure in &failures {
                        ui.group(|ui| {
                            ui.label(trash_failure_text(failure));
                        });
                    }
                });
            if ui.button("Close").clicked() {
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
        self.library.photos.retain(|id| !ids.contains(id));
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

pub(super) fn trash_confirmation_text() -> &'static str {
    "The original photos, existing XMP sidecars (both naming conventions), and RAW+JPEG \
     companions with their sidecars will be moved to the OS trash/recycle bin, not permanently \
     erased. After all files of a photo move successfully, its catalog entries, edits, ratings, \
     and keywords are removed. Shared originals with unselected virtual copies are skipped. \
     If imports, watched folders, exports, sidecar writing, or photo loads are active, Lumenark \
     asks you to wait and retry. Lumenark cannot undo this action and clears library undo/redo \
     history. If a file fails, \
     earlier files may already be in the trash; the report lists them. Recover through the OS \
     and reimport"
}

pub(super) fn trash_status_text(removed: usize, failed: usize, moved_files: usize) -> String {
    let success = match removed {
        0 => "No photos removed from the library".to_string(),
        count => format!("Moved {} to the trash", photo_count(count)),
    };
    if failed == 0 {
        format!("{success} ({moved_files} files)")
    } else {
        format!("{success}; {} failed", photo_count(failed))
    }
}

pub(super) fn trash_failure_text(failure: &TrashFailure) -> String {
    let mut text = format!("{}\n{}", failure.path.display(), failure.reason);
    if !failure.moved.is_empty() {
        text.push_str("\nAlready moved to trash:");
        for path in &failure.moved {
            text.push_str(&format!("\n• {}", path.display()));
        }
    }
    text
}
