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
use crate::library::view::{LibraryView, PhotoAction};
use crate::localization::{Localizer, MessageArgs, MessageId};
use crate::tasks::{TaskError, TaskResult};
use crate::toggle::ToggleUi as _;

/// What several photos can become.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MergeKind {
    Hdr,
    Panorama,
}

impl MergeKind {
    /// The stable app-side key for the merge-kind select messages.
    const fn key(self) -> &'static str {
        match self {
            Self::Hdr => "hdr",
            Self::Panorama => "panorama",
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
fn problem(kind: MergeKind, photos: &[ImageRef], localization: &Localizer) -> Option<String> {
    let camera = |photo: &ImageRef| {
        let camera = photo.camera.as_ref();
        camera.and_then(|camera| camera.model.clone())
    };
    if photos.iter().any(|photo| !photo.format.is_raw()) {
        Some(localization.text(MessageId::LibraryMergeProblemRawOnly))
    } else if photos.len() > kind.most() {
        let args = MessageArgs::new().with("max", kind.most());
        Some(localization.format(MessageId::LibraryMergeProblemTooMany, &args))
    } else if photos
        .iter()
        .any(|photo| camera(photo) != camera(&photos[0]))
    {
        Some(localization.text(MessageId::LibraryMergeProblemCameras))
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
        localization: &Localizer,
        action: &mut Option<PhotoAction>,
    ) {
        if ids.len() < 2 {
            return;
        }
        let hint = localization.text(MessageId::LibraryMergeToHdrHint);
        if ui
            .button(localization.text(MessageId::LibraryMergeToHdr))
            .on_hover_text(hint)
            .clicked()
        {
            *action = Some(PhotoAction::Merge(MergeKind::Hdr));
        }
        let hint = localization.text(MessageId::LibraryMergeToPanoramaHint);
        if ui
            .button(localization.text(MessageId::LibraryMergeToPanorama))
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
            return self.show_message(MessageId::StatusMergeWait, &MessageArgs::new());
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
            return self.show_message(MessageId::StatusMergeSelectTwo, &MessageArgs::new());
        }
        self.merge.asks = Some((kind, photos));
    }

    pub(crate) fn ui_merge_dialog(&mut self, ctx: &egui::Context) {
        let Some((kind, photos)) = &self.merge.asks else {
            return;
        };
        let kind = *kind;
        let localization = self.localization.clone();
        let (mut is_confirmed, mut is_done) = (false, false);
        let modal = egui::Modal::new(egui::Id::unique("merge photos")).show(ctx, |ui| {
            ui.set_width(400.0);
            let args = MessageArgs::new()
                .with("count", photos.len())
                .with("kind", kind.key());
            ui.heading(localization.format(MessageId::LibraryMergeTitle, &args));
            match kind {
                MergeKind::Hdr => ui_hdr_options(ui, &mut self.merge.hdr, &localization),
                MergeKind::Panorama => {
                    ui_panorama_options(ui, &mut self.merge.panorama, &localization)
                }
            }
            ui.add_space(8.0);
            ui.weak(localization.text(MessageId::LibraryMergeSavedAs));
            let problem = problem(kind, photos, &localization);
            if let Some(problem) = &problem {
                ui.colored_label(ui.visuals().error_fg_color, problem);
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let button = ui.add_enabled(
                    problem.is_none(),
                    egui::Button::new(localization.text(MessageId::ActionMerge)),
                );
                is_confirmed = button.clicked();
                is_done = is_confirmed
                    || ui
                        .button(localization.text(MessageId::DialogCancel))
                        .clicked();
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
        self.show_message(MessageId::StatusMerging, &MessageArgs::new());
    }

    pub(crate) fn finish_merging(&mut self, result: Result<MergedPhoto, TaskError>) {
        let progress = self.merge.running.take();
        let merged = match result {
            Ok(merged) => merged,
            Err(_) if progress.is_some_and(|progress| progress.is_cancelled()) => {
                return self.show_message(MessageId::StatusMergingStopped, &MessageArgs::new());
            }
            Err(e) => return self.show_task_error(MessageId::ErrorMerge, e.as_ref()),
        };
        self.refresh_catalog_info();
        self.reload_library();
        // Not if the user looks at something else now.
        if self.module == Module::Library && self.library.visible.contains(&merged.id) {
            self.library.select_photo(merged.id);
        }
        let name = merged
            .path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let args = merged_args(&name, merged.not_aligned.len());
        self.show_message(MessageId::StatusMerged, &args);
    }

    /// Render the progress in the status bar.
    pub(crate) fn ui_merge_status(&mut self, ui: &mut egui::Ui) {
        let Some(progress) = &self.merge.running else {
            return;
        };
        let localization = self.localization.clone();
        if progress.is_cancelled() {
            ui.label(localization.text(MessageId::LibraryStopping));
        } else if ui
            .small_button(localization.text(MessageId::ActionStop))
            .clicked()
        {
            progress.cancel();
        }
        let bar = egui::ProgressBar::new(progress.done())
            .desired_width(160.0)
            .text(localization.text(MessageId::LibraryMergeProgress));
        ui.add(bar);
        ui.ctx().request_repaint_after(Duration::from_millis(200));
    }
}

fn ui_hdr_options(ui: &mut egui::Ui, options: &mut HdrOptions, localization: &Localizer) {
    ui.label(localization.text(MessageId::LibraryHdrDescription));
    ui.add_space(8.0);
    ui.toggle(
        &mut options.align,
        localization.text(MessageId::LibraryHdrAlign),
    )
    .on_hover_text(localization.text(MessageId::LibraryHdrAlignHint));
    ui.toggle(
        &mut options.remove_movement,
        localization.text(MessageId::LibraryHdrRemoveMovement),
    )
    .on_hover_text(localization.text(MessageId::LibraryHdrRemoveMovementHint));
}

fn ui_panorama_options(ui: &mut egui::Ui, options: &mut PanoramaOptions, localization: &Localizer) {
    ui.label(localization.text(MessageId::LibraryPanoramaDescription));
    ui.add_space(8.0);
    let name = |projection: Projection| {
        let args = MessageArgs::new().with("projection", projection_key(projection));
        localization.format(MessageId::LibraryProjectionName, &args)
    };
    let hint = |projection: Projection| {
        let args = MessageArgs::new().with("projection", projection_key(projection));
        localization.format(MessageId::LibraryProjectionHint, &args)
    };
    ui.horizontal(|ui| {
        ui.label(localization.text(MessageId::LibraryProjection));
        egui::ComboBox::from_id_salt("projection")
            .selected_text(name(options.projection))
            .show_ui(ui, |ui| {
                for projection in Projection::ALL {
                    ui.selectable_value(&mut options.projection, projection, name(projection))
                        .on_hover_text(hint(projection));
                }
            });
    });
    ui.weak(hint(options.projection));
    ui.toggle(
        &mut options.crop,
        localization.text(MessageId::LibraryPanoramaCrop),
    )
    .on_hover_text(localization.text(MessageId::LibraryPanoramaCropHint));
}

/// The stable app-side key for the projection select messages.
const fn projection_key(projection: Projection) -> &'static str {
    match projection {
        Projection::Automatic => "automatic",
        Projection::Perspective => "perspective",
        Projection::Cylinder => "cylinder",
        Projection::Sphere => "sphere",
    }
}

/// The arguments of the merged-photo status. `name` is the raw file name.
fn merged_args<'a>(name: &'a str, not_aligned: usize) -> MessageArgs<'a> {
    MessageArgs::new()
        .with("name", name)
        .with(
            "not-aligned-kind",
            if not_aligned == 0 { "zero" } else { "nonzero" },
        )
        .with("not-aligned", not_aligned)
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
        let localization = Localizer::bootstrap();
        let raw = |camera| photo("a.dng", ImageFormat::Dng, camera);
        let problem = |photos: &[ImageRef]| problem(MergeKind::Hdr, photos, &localization);
        assert_eq!(problem(&[raw("A"), raw("A")]), None);
        assert!(problem(&[raw("A"), raw("B")]).unwrap().contains("cameras"));
        let jpeg = photo("a.jpg", ImageFormat::Jpeg, "A");
        assert!(problem(&[raw("A"), jpeg]).unwrap().contains("RAW"));
        let many = vec![raw("A"); 10];
        assert!(problem(&many).unwrap().contains("at most 9"));
        // A panorama can have more.
        assert_eq!(
            super::problem(MergeKind::Panorama, &many, &localization),
            None
        );
    }

    #[test]
    fn test_tells_what_was_not_aligned() {
        let localization = Localizer::bootstrap();
        let mut merged = MergedPhoto {
            id: ImageId::new(),
            path: "/photos/a-HDR.dng".into(),
            not_aligned: Vec::new(),
        };
        let text = |merged: &MergedPhoto| {
            let name = merged
                .path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            let args = merged_args(&name, merged.not_aligned.len());
            localization.format(MessageId::StatusMerged, &args)
        };
        assert_eq!(text(&merged), "Merged to a-HDR.dng");
        merged.not_aligned.push("/photos/b.dng".into());
        let expected = "Merged to a-HDR.dng. 1 photo could not be aligned";
        assert_eq!(text(&merged), expected);
        merged.not_aligned.push("/photos/c.dng".into());
        let expected = "Merged to a-HDR.dng. 2 photos could not be aligned";
        assert_eq!(text(&merged), expected);
    }
}
