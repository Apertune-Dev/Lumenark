//! Making one photo from several that are selected in the Library.

use std::sync::Arc;
use std::time::Duration;

use eframe::egui;
use lumenark_core::{ImageId, ImageRef};
use lumenark_image::{HdrOptions, MAX_EXPOSURES};
use lumenark_services::{MergeProgress, MergedPhoto, merge_photos_to_hdr};

use crate::app::{LumenarkApp, Module};
use crate::library::view::{LibraryView, PhotoAction, photo_count};
use crate::tasks::{TaskError, TaskResult};
use crate::toggle::ToggleUi as _;

/// State of merging photos.
#[derive(Default)]
pub(crate) struct PhotoMerge {
    /// The photos that the user wants to merge, while the dialog is open.
    asks: Option<Vec<ImageRef>>,
    /// What the user chose the last time.
    options: HdrOptions,
    running: Option<Arc<MergeProgress>>,
}

impl PhotoMerge {
    /// Whether a task uses the catalog and the files.
    pub fn is_running(&self) -> bool {
        self.running.is_some()
    }

    /// Prepare for the end of the app. No file stays behind.
    pub fn cancel(&self) {
        if let Some(progress) = &self.running {
            progress.cancel();
        }
    }

    /// Forget all photos, because the catalog is replaced.
    pub fn close(&mut self) {
        self.asks = None;
    }
}

/// Why these photos cannot be merged, as far as the library knows.
fn problem(photos: &[ImageRef]) -> Option<&'static str> {
    let camera = |photo: &ImageRef| {
        let camera = photo.camera.as_ref();
        camera.and_then(|camera| camera.model.clone())
    };
    if photos.iter().any(|photo| !photo.format.is_raw()) {
        Some("Only RAW photos can be merged")
    } else if photos.len() > MAX_EXPOSURES {
        Some("Select at most 9 photos")
    } else if photos
        .iter()
        .any(|photo| camera(photo) != camera(&photos[0]))
    {
        Some("The photos are from different cameras")
    } else {
        None
    }
}

impl LibraryView {
    /// Render the button for merging the photos `ids`, if there are several.
    pub(crate) fn ui_merge_action(
        &self,
        ui: &mut egui::Ui,
        ids: &[ImageId],
        action: &mut Option<PhotoAction>,
    ) {
        if ids.len() < 2 {
            return;
        }
        let hint = "Makes one photo from RAW photos of the same scene with different exposures. It has details in \
                    bright and dark parts, and can be edited like a RAW photo";
        if ui.button("Merge to HDR…").on_hover_text(hint).clicked() {
            *action = Some(PhotoAction::MergeHdr);
        }
    }
}

impl LumenarkApp {
    pub(crate) fn ask_to_merge(&mut self, ids: &[ImageId]) {
        if self.merge.is_running() {
            return self.show_status("Wait until the other photos are merged");
        }
        let library = &self.library.library;
        let mut photos: Vec<ImageRef> = ids
            .iter()
            .filter_map(|id| library.image(*id))
            .cloned()
            .collect();
        // Virtual copies have the same exposure.
        photos.sort_by(|a, b| a.path.cmp(&b.path));
        photos.dedup_by(|a, b| a.path == b.path);
        if photos.len() < 2 {
            return self.show_status("Select at least two photos with different exposures");
        }
        self.merge.asks = Some(photos);
    }

    pub(crate) fn ui_merge_dialog(&mut self, ctx: &egui::Context) {
        let Some(photos) = &self.merge.asks else {
            return;
        };
        let options = &mut self.merge.options;
        let (mut is_confirmed, mut is_done) = (false, false);
        let modal = egui::Modal::new(egui::Id::unique("merge photos")).show(ctx, |ui| {
            ui.set_width(400.0);
            ui.heading(format!("Merge {} to HDR", photo_count(photos.len())));
            ui.label(
                "The new photo looks like the one with the middle exposure, but keeps details in bright and dark \
                 parts. In Develop, lower Exposure and raise Shadows to show them.",
            );
            ui.add_space(8.0);
            ui.toggle(&mut options.align, "Align photos")
                .on_hover_text("For photos that were taken without a tripod");
            ui.toggle(&mut options.remove_movement, "Remove movement")
                .on_hover_text(
                    "Uses only one photo where something moved, for example people or leaves",
                );
            ui.add_space(8.0);
            ui.weak("It is saved as a DNG file next to the photos. They stay as they are.");
            let problem = problem(photos);
            if let Some(problem) = problem {
                ui.colored_label(ui.visuals().error_fg_color, problem);
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let button = ui.add_enabled(problem.is_none(), egui::Button::new("Merge"));
                is_confirmed = button.clicked();
                is_done = is_confirmed || ui.button("Cancel").clicked();
            });
        });
        if (is_done || modal.should_close())
            && let Some(photos) = self.merge.asks.take()
            && is_confirmed
        {
            self.start_merging(ctx, photos);
        }
    }

    fn start_merging(&mut self, ctx: &egui::Context, photos: Vec<ImageRef>) {
        let Some(catalog) = &self.catalog else { return };
        let path = catalog.path().to_path_buf();
        let progress = Arc::new(MergeProgress::default());
        self.merge.running = Some(Arc::clone(&progress));
        let options = self.merge.options;
        let work = move || merge_photos_to_hdr(&path, &photos, options, &progress);
        self.tasks.run(ctx, work, TaskResult::Merged);
        self.show_status("Merging photos…");
    }

    pub(crate) fn finish_merging(&mut self, result: Result<MergedPhoto, TaskError>) {
        let progress = self.merge.running.take();
        let merged = match result {
            Ok(merged) => merged,
            Err(_) if progress.is_some_and(|progress| progress.is_cancelled()) => {
                return self.show_status("Merging was stopped");
            }
            Err(e) => return self.show_error("Failed to merge the photos", e.as_ref()),
        };
        self.refresh_catalog_info();
        self.reload_library();
        // Not if the user looks at something else now.
        if self.module == Module::Library && self.library.visible.contains(&merged.id) {
            self.library.select_photo(merged.id);
        }
        self.show_status(merged_text(&merged));
    }

    /// Render the progress in the status bar.
    pub(crate) fn ui_merge_status(&mut self, ui: &mut egui::Ui) {
        let Some(progress) = &self.merge.running else {
            return;
        };
        if progress.is_cancelled() {
            ui.label("Stopping…");
        } else if ui.small_button("Stop").clicked() {
            progress.cancel();
        }
        let bar = egui::ProgressBar::new(progress.done())
            .desired_width(160.0)
            .text("Merging photos");
        ui.add(bar);
        ui.ctx().request_repaint_after(Duration::from_millis(200));
    }
}

fn merged_text(merged: &MergedPhoto) -> String {
    let name = merged.path.file_name().unwrap_or_default();
    let mut text = format!("Merged to {}", name.to_string_lossy());
    if !merged.not_aligned.is_empty() {
        text += &format!(
            ". {} could not be aligned",
            photo_count(merged.not_aligned.len())
        );
    }
    text
}

#[cfg(test)]
mod tests {
    use lumenark_core::{CameraInfo, ImageFormat};

    use super::*;

    fn photo(name: &str, format: ImageFormat, camera: &str) -> ImageRef {
        let mut photo = ImageRef::new(name.into(), 6, 4, format, String::new());
        photo.camera = Some(CameraInfo {
            model: Some(camera.into()),
            ..CameraInfo::default()
        });
        photo
    }

    #[test]
    fn test_problems_that_the_library_knows() {
        let raw = |camera| photo("a.dng", ImageFormat::Dng, camera);
        assert_eq!(problem(&[raw("A"), raw("A")]), None);
        assert!(problem(&[raw("A"), raw("B")]).unwrap().contains("cameras"));
        let jpeg = photo("a.jpg", ImageFormat::Jpeg, "A");
        assert!(problem(&[raw("A"), jpeg]).unwrap().contains("RAW"));
        assert!(problem(&vec![raw("A"); 10]).unwrap().contains("at most"));
    }

    #[test]
    fn test_tells_what_was_not_aligned() {
        let mut merged = MergedPhoto {
            id: ImageId::new(),
            path: "/photos/a-HDR.dng".into(),
            not_aligned: Vec::new(),
        };
        assert_eq!(merged_text(&merged), "Merged to a-HDR.dng");
        merged.not_aligned.push("/photos/b.dng".into());
        let expected = "Merged to a-HDR.dng. 1 photo could not be aligned";
        assert_eq!(merged_text(&merged), expected);
    }
}
