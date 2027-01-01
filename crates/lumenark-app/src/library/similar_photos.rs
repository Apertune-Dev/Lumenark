//! Searching for similar photos in the Library. [`crate::library::similar_review`] is where the user decides
//! about them.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use eframe::egui;
use lumenark_catalog::Catalog;
use lumenark_core::ImageRef;
use lumenark_services::{
    FoundSimilar, ImportProgress, PerceptualHashReport, PhotoHint, ServiceError,
    calculate_perceptual_hashes, find_similar_photos, photo_hints,
};

use crate::app::{LumenarkApp, Module};
use crate::labeled_progress::labeled_progress;
use crate::library::similar_review::SimilarReview;
use crate::localization::{MessageArgs, MessageId};
use crate::tasks::{TaskError, TaskResult};

/// The review opens without waiting for the hints for larger groups.
const MAX_MEASURED: usize = 24;
/// The same if faces are compared, too. That takes one or two seconds for each photo.
const MAX_MEASURED_WITH_FACES: usize = 8;

/// State of finding similar photos.
#[derive(Default)]
pub(crate) struct SimilarPhotos {
    search: Option<Arc<ImportProgress>>,
    /// Groups that the user did not look at yet, because the search ended while they did something
    /// else.
    found: Option<SimilarSearch>,
    /// Photos that the last search left out, because the user kept them. Only if it found nothing else.
    kept: usize,
    /// Open while the user decides.
    pub review: Option<SimilarReview>,
}

/// The result of a search.
pub(crate) struct SimilarSearch {
    /// `None` if the user stopped it.
    pub found: Option<FoundSimilar>,
    /// What happened to photos that were not compared before.
    pub hashes: PerceptualHashReport,
    /// What may help to decide about each photo of the first group. The others are measured during the
    /// review. `None` if that would take too long.
    pub first_hints: Option<Vec<PhotoHint>>,
    /// Whether these hints are about faces, too.
    pub finds_faces: bool,
    /// How many photos were searched.
    pub count: usize,
}

impl SimilarPhotos {
    /// Whether a task uses the catalog and the files.
    pub fn is_running(&self) -> bool {
        self.search.is_some()
    }

    /// Prepare for the end of the app. What was calculated stays.
    pub fn cancel(&self) {
        if let Some(progress) = &self.search {
            progress.cancel();
        }
    }

    /// Forget all photos, because the catalog is replaced.
    pub fn close(&mut self) {
        (self.found, self.review, self.kept) = (None, None, 0);
    }
}

/// Whether the review waits until a group with this many photos is measured.
fn is_measured_first(count: usize, finds_faces: bool) -> bool {
    let most = if finds_faces {
        MAX_MEASURED_WITH_FACES
    } else {
        MAX_MEASURED
    };
    count <= most
}

fn search(
    catalog: PathBuf,
    photos: Vec<ImageRef>,
    shows_kept: bool,
    finds_faces: bool,
    progress: &ImportProgress,
) -> Result<SimilarSearch, ServiceError> {
    let catalog = Catalog::open(&catalog)?;
    catalog.set_patient()?;
    let hashes = calculate_perceptual_hashes(&catalog, &photos, progress)?;
    let found = if hashes.is_cancelled {
        None
    } else {
        find_similar_photos(&catalog, &photos, shows_kept, progress)?
    };
    let first = found.as_ref().and_then(|found| found.groups.first());
    let first = first.filter(|group| is_measured_first(group.photos.len(), finds_faces));
    let first_hints = first.and_then(|group| {
        let ids = group.photos.iter().map(|photo| photo.id);
        let group = ids.filter_map(|id| photos.iter().find(|photo| photo.id == id));
        photo_hints(&group.cloned().collect::<Vec<_>>(), finds_faces, progress)
    });
    Ok(SimilarSearch {
        found,
        first_hints,
        finds_faces,
        hashes,
        count: photos.len(),
    })
}

impl LumenarkApp {
    /// Look for similar photos among those that the grid shows. `shows_kept` includes those that the
    /// user wanted to keep.
    pub(crate) fn find_similar(&mut self, ctx: &egui::Context, shows_kept: bool) {
        if self.similar.is_running() {
            return;
        }
        let Some(catalog) = &self.catalog else { return };
        let library = &self.library.library;
        let ids = self.library.visible.iter();
        let photos: Vec<_> = ids.filter_map(|id| library.image(*id)).cloned().collect();
        let progress = Arc::new(ImportProgress::default());
        self.similar.search = Some(Arc::clone(&progress));
        (self.similar.found, self.similar.kept) = (None, 0);
        let path = catalog.path().to_path_buf();
        let finds_faces = self.settings.import.finds_faces;
        let work = move || search(path, photos, shows_kept, finds_faces, &progress);
        self.tasks.run(ctx, work, TaskResult::SimilarFound);
        self.show_message(MessageId::StatusLookingForSimilar, &MessageArgs::new());
    }

    pub(crate) fn finish_finding_similar(&mut self, result: Result<SimilarSearch, TaskError>) {
        self.similar.search = None;
        let found = match result {
            Ok(found) => found,
            Err(e) => return self.show_task_error(MessageId::ErrorFindSimilar, e.as_ref()),
        };
        let args = found_args(&found);
        self.show_message(MessageId::StatusSimilarFound, &args);
        let Some(groups) = found.found.as_ref() else {
            return;
        };
        if groups.groups.is_empty() {
            self.similar.kept = groups.kept;
            return;
        }
        let is_free = self.module == Module::Library
            && !self.import.is_choosing()
            && !self.is_focused()
            && !self.loupe_active
            && !self.compare_active
            && !self.tether.is_live();
        if is_free {
            self.similar.review = SimilarReview::new(found);
        } else {
            self.similar.found = Some(found);
        }
    }

    /// Render the progress in the status bar, or what was found.
    pub(crate) fn ui_similar_status(&mut self, ui: &mut egui::Ui) {
        let localization = self.localization.clone();
        if let Some(found) = &self.similar.found {
            let count = found.found.as_ref().map_or(0, |found| found.groups.len());
            let args = MessageArgs::new().with("count", count);
            let text = localization.format(MessageId::LibrarySimilarPhotosButton, &args);
            if ui.small_button(text).clicked() {
                self.similar.review = self.similar.found.take().and_then(SimilarReview::new);
                self.set_module(Module::Library);
            }
        }
        let is_free = self.module == Module::Library && !self.import.is_choosing();
        if self.similar.kept > 0 && is_free {
            let args = MessageArgs::new().with("count", self.similar.kept);
            let text = localization.format(MessageId::LibraryShowKeptButton, &args);
            let hint = localization.text(MessageId::LibraryShowKeptHint);
            if ui.small_button(text).on_hover_text(hint).clicked() {
                self.find_similar(ui.ctx(), true);
            }
        }
        let Some(progress) = &self.similar.search else {
            return;
        };
        if progress.is_cancelled() {
            ui.label(localization.text(MessageId::LibraryStopping));
        } else {
            let hint = localization.text(MessageId::LibrarySimilarStopHint);
            let button = ui
                .small_button(localization.text(MessageId::ActionStop))
                .on_hover_text(hint);
            if button.clicked() {
                progress.cancel();
            }
        }
        let (done, total) = progress.files();
        let args = MessageArgs::new().with("done", done).with("total", total);
        let share = done as f32 / total.max(1) as f32;
        let text = localization.format(MessageId::LibraryProgressOf, &args);
        labeled_progress(ui, share, 160.0, text)
            .on_hover_text(localization.text(MessageId::LibrarySimilarProgressHint));
        ui.ctx().request_repaint_after(Duration::from_millis(200));
    }
}

/// The arguments of the similar-search status.
fn found_args(found: &SimilarSearch) -> MessageArgs<'static> {
    let kind = |count: usize| if count == 0 { "zero" } else { "nonzero" };
    let Some(similar) = &found.found else {
        // A stopped search reports no kept or left-out photos.
        return MessageArgs::new()
            .with("state", "stopped")
            .with("count", found.count)
            .with("groups", 0usize)
            .with("kept-kind", "zero")
            .with("kept", 0usize)
            .with("left-out-kind", "zero")
            .with("left-out", 0usize);
    };
    let groups = similar.groups.len();
    let state = match groups {
        0 if similar.kept > 0 => "no-new",
        0 => "none",
        _ => "found",
    };
    let left_out = found.hashes.missing + found.hashes.failed.len();
    MessageArgs::new()
        .with("state", state)
        .with("count", found.count)
        .with("groups", groups)
        .with("kept-kind", kind(similar.kept))
        .with("kept", similar.kept)
        .with("left-out-kind", kind(left_out))
        .with("left-out", left_out)
}

#[cfg(test)]
mod tests {
    use lumenark_services::{FailedFile, SimilarGroup};

    use super::*;

    #[test]
    fn test_large_groups_are_not_waited_for() {
        assert!(is_measured_first(24, false) && !is_measured_first(25, false));
        // Faces take longer.
        assert!(is_measured_first(8, true) && !is_measured_first(24, true));
    }

    #[test]
    fn test_found_text() {
        let localization = crate::localization::Localizer::bootstrap();
        let text = |found: &SimilarSearch| {
            let args = found_args(found);
            localization.format(MessageId::StatusSimilarFound, &args)
        };
        let mut found = SimilarSearch {
            found: Some(FoundSimilar::default()),
            hashes: PerceptualHashReport::default(),
            first_hints: None,
            finds_faces: true,
            count: 12,
        };
        assert_eq!(text(&found), "No similar photos among 12 photos");
        let kept = FoundSimilar {
            groups: Vec::new(),
            kept: 4,
        };
        found.found = Some(kept);
        let expected = "No new similar photos among 12 photos, 4 kept before";
        assert_eq!(text(&found), expected);
        found.found = Some(FoundSimilar {
            groups: vec![SimilarGroup { photos: Vec::new() }],
            kept: 0,
        });
        found.hashes.missing = 2;
        found.hashes.failed.push(FailedFile {
            path: "a.jpg".into(),
            reason: "damaged".into(),
        });
        let expected = "1 group of similar photos among 12 photos, 3 could not be compared";
        assert_eq!(text(&found), expected);
        found.found = None;
        let expected = "Search for similar photos stopped. The next one continues there";
        assert_eq!(text(&found), expected);
    }
}
