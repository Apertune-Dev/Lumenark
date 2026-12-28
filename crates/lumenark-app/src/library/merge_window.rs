//! Making one photo from several that are selected in the Library.

use std::sync::Arc;
use std::time::Duration;

use eframe::egui;
use lumenark_core::{ImageId, ImageRef};
use lumenark_image::{HdrOptions, MAX_EXPOSURES, MAX_PANORAMA_PHOTOS, PanoramaOptions, Projection};
use lumenark_services::{
    MergeProgress, MergedPhoto, merge_photos_to_hdr, merge_photos_to_panorama,
};

use crate::app::{LumenarkApp, Module};
use crate::library::view::{LibraryView, PhotoAction, photo_count};
use crate::tasks::{TaskError, TaskResult};
use crate::toggle::ToggleUi as _;

/// What several photos can become.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MergeKind {
    Hdr,
    Panorama,
}

impl MergeKind {
    const fn name(self) -> &'static str {
        match self {
            Self::Hdr => "HDR",
            Self::Panorama => "a panorama",
        }
    }

    /// How many photos it can have.
    const fn most(self) -> usize {
        match self {
            Self::Hdr => MAX_EXPOSURES,
            Self::Panorama => MAX_PANORAMA_PHOTOS,
        }
    }
}

/// State of merging photos.
#[derive(Default)]
pub(crate) struct PhotoMerge {
    /// The photos that the user wants to merge, while the dialog is open.
    asks: Option<(MergeKind, Vec<ImageRef>)>,
    /// What the user chose the last time.
    hdr: HdrOptions,
    panorama: PanoramaOptions,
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
fn problem(kind: MergeKind, photos: &[ImageRef]) -> Option<String> {
    let camera = |photo: &ImageRef| {
        let camera = photo.camera.as_ref();
        camera.and_then(|camera| camera.model.clone())
    };
    if photos.iter().any(|photo| !photo.format.is_raw()) {
        Some("Only RAW photos can be merged".into())
    } else if photos.len() > kind.most() {
        Some(format!("Select at most {} photos", kind.most()))
    } else if photos
        .iter()
        .any(|photo| camera(photo) != camera(&photos[0]))
    {
        Some("The photos are from different cameras".into())
    } else {
        None
    }
}

impl LibraryView {
    /// Render the buttons for merging the photos `ids`, if there are several.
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
            *action = Some(PhotoAction::Merge(MergeKind::Hdr));
        }
        let hint =
            "Makes one wide photo from RAW photos that overlap. It can be edited like a RAW photo";
        if ui
            .button("Merge to Panorama…")
            .on_hover_text(hint)
            .clicked()
        {
            *action = Some(PhotoAction::Merge(MergeKind::Panorama));
        }
    }
}

impl LumenarkApp {
    pub(crate) fn ask_to_merge(&mut self, kind: MergeKind, ids: &[ImageId]) {
        if self.merge.is_running() {
            return self.show_status("Wait until the other photos are merged");
        }
        let library = &self.library.library;
        let mut photos: Vec<ImageRef> = ids
            .iter()
            .filter_map(|id| library.image(*id))
            .cloned()
            .collect();
        // Virtual copies show the same.
        photos.sort_by(|a, b| a.path.cmp(&b.path));
        photos.dedup_by(|a, b| a.path == b.path);
        if photos.len() < 2 {
            return self.show_status("Select at least two different photos");
        }
        self.merge.asks = Some((kind, photos));
    }

    pub(crate) fn ui_merge_dialog(&mut self, ctx: &egui::Context) {
        let Some((kind, photos)) = &self.merge.asks else {
            return;
        };
        let kind = *kind;
        let (mut is_confirmed, mut is_done) = (false, false);
        let modal = egui::Modal::new(egui::Id::unique("merge photos")).show(ctx, |ui| {
            ui.set_width(400.0);
            ui.heading(format!(
                "Merge {} to {}",
                photo_count(photos.len()),
                kind.name()
            ));
            match kind {
                MergeKind::Hdr => ui_hdr_options(ui, &mut self.merge.hdr),
                MergeKind::Panorama => ui_panorama_options(ui, &mut self.merge.panorama),
            }
            ui.add_space(8.0);
            ui.weak("It is saved as a DNG file next to the photos. They stay as they are.");
            let problem = problem(kind, photos);
            if let Some(problem) = &problem {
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
            && let Some((kind, photos)) = self.merge.asks.take()
            && is_confirmed
        {
            self.start_merging(ctx, kind, photos);
        }
    }

    fn start_merging(&mut self, ctx: &egui::Context, kind: MergeKind, photos: Vec<ImageRef>) {
        let Some(catalog) = &self.catalog else { return };
        let path = catalog.path().to_path_buf();
        let progress = Arc::new(MergeProgress::default());
        self.merge.running = Some(Arc::clone(&progress));
        let (hdr, panorama) = (self.merge.hdr, self.merge.panorama);
        let work = move || match kind {
            MergeKind::Hdr => merge_photos_to_hdr(&path, &photos, hdr, &progress),
            MergeKind::Panorama => merge_photos_to_panorama(&path, &photos, panorama, &progress),
        };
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

fn ui_hdr_options(ui: &mut egui::Ui, options: &mut HdrOptions) {
    ui.label(
        "The new photo looks like the one with the middle exposure, but keeps details in bright and dark \
         parts. In Develop, lower Exposure and raise Shadows to show them.",
    );
    ui.add_space(8.0);
    ui.toggle(&mut options.align, "Align photos")
        .on_hover_text("For photos that were taken without a tripod");
    ui.toggle(&mut options.remove_movement, "Remove movement")
        .on_hover_text("Uses only one photo where something moved, for example people or leaves");
}

fn ui_panorama_options(ui: &mut egui::Ui, options: &mut PanoramaOptions) {
    ui.label(
        "The photos must overlap, best by a third, and be taken from the same place. Their order does not matter.",
    );
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.label("Projection");
        egui::ComboBox::from_id_salt("projection")
            .selected_text(options.projection.name())
            .show_ui(ui, |ui| {
                for projection in Projection::ALL {
                    ui.selectable_value(&mut options.projection, projection, projection.name())
                        .on_hover_text(projection_hint(projection));
                }
            });
    });
    ui.weak(projection_hint(options.projection));
    ui.toggle(&mut options.crop, "Crop empty edges")
        .on_hover_text(
            "The edges of a panorama are not straight. Without this, the parts around it are black",
        );
}

const fn projection_hint(projection: Projection) -> &'static str {
    match projection {
        Projection::Automatic => "Chooses the projection by how much the photos show",
        Projection::Perspective => "All straight lines stay straight. For narrow views",
        Projection::Cylinder => "Upright lines stay straight. For wide views",
        Projection::Sphere => "For views that are wide and high, up to all around",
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
        let problem = |photos: &[ImageRef]| problem(MergeKind::Hdr, photos);
        assert_eq!(problem(&[raw("A"), raw("A")]), None);
        assert!(problem(&[raw("A"), raw("B")]).unwrap().contains("cameras"));
        let jpeg = photo("a.jpg", ImageFormat::Jpeg, "A");
        assert!(problem(&[raw("A"), jpeg]).unwrap().contains("RAW"));
        let many = vec![raw("A"); 10];
        assert!(problem(&many).unwrap().contains("at most 9"));
        // A panorama can have more.
        assert_eq!(super::problem(MergeKind::Panorama, &many), None);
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
