//! Searching for similar photos in the Library. [`crate::library::similar_review`] is where the user decides
//! about them.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use eframe::egui;
use lumenark_catalog::Catalog;
use lumenark_core::ImageRef;
use lumenark_services::{
    FoundSimilar, ImportProgress, PerceptualHashReport, ServiceError, calculate_perceptual_hashes,
    find_similar_photos,
};

use crate::app::{LumenarkApp, Module};
use crate::library::similar_review::SimilarReview;
use crate::library::view::photo_count;
use crate::tasks::{TaskError, TaskResult};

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

fn search(
    catalog: PathBuf,
    photos: Vec<ImageRef>,
    shows_kept: bool,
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
    Ok(SimilarSearch {
        found,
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
        let work = move || search(path, photos, shows_kept, &progress);
        self.tasks.run(ctx, work, TaskResult::SimilarFound);
        self.show_status("Looking for similar photos…");
    }

    pub(crate) fn finish_finding_similar(&mut self, result: Result<SimilarSearch, TaskError>) {
        self.similar.search = None;
        let found = match result {
            Ok(found) => found,
            Err(e) => return self.show_error("Failed to find similar photos", e.as_ref()),
        };
        self.show_status(found_text(&found));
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
        if let Some(found) = &self.similar.found {
            let count = found.found.as_ref().map_or(0, |found| found.groups.len());
            let text = format!("Similar photos: {}…", group_count(count));
            if ui.small_button(text).clicked() {
                self.similar.review = self.similar.found.take().and_then(SimilarReview::new);
                self.set_module(Module::Library);
            }
        }
        let is_free = self.module == Module::Library && !self.import.is_choosing();
        if self.similar.kept > 0 && is_free {
            let text = format!("Show {} kept before…", photo_count(self.similar.kept));
            let hint = "Decide again about similar photos that you wanted to keep";
            if ui.small_button(text).on_hover_text(hint).clicked() {
                self.find_similar(ui.ctx(), true);
            }
        }
        let Some(progress) = &self.similar.search else {
            return;
        };
        if progress.is_cancelled() {
            ui.label("Stopping…");
        } else {
            let hint = "Photos that were compared already are not read again the next time";
            let button = ui.small_button("Stop").on_hover_text(hint);
            if button.clicked() {
                progress.cancel();
            }
        }
        let (done, total) = progress.files();
        let bar = egui::ProgressBar::new(done as f32 / total.max(1) as f32)
            .desired_width(160.0)
            .text(format!("{done} of {total}"));
        ui.add(bar).on_hover_text("Looking for similar photos");
        ui.ctx().request_repaint_after(Duration::from_millis(200));
    }
}

fn group_count(count: usize) -> String {
    format!("{count} group{}", if count == 1 { "" } else { "s" })
}

fn found_text(found: &SimilarSearch) -> String {
    let Some(similar) = &found.found else {
        return "Search for similar photos stopped. The next one continues there".into();
    };
    let mut text = match similar.groups.len() {
        0 if similar.kept > 0 => {
            format!("No new similar photos among {}", photo_count(found.count))
        }
        0 => format!("No similar photos among {}", photo_count(found.count)),
        count => format!(
            "{} of similar photos among {}",
            group_count(count),
            photo_count(found.count)
        ),
    };
    if similar.kept > 0 {
        text += &format!(", {} kept before", similar.kept);
    }
    let left_out = found.hashes.missing + found.hashes.failed.len();
    if left_out > 0 {
        text += &format!(", {left_out} could not be compared");
    }
    text
}

#[cfg(test)]
mod tests {
    use lumenark_services::{FailedFile, SimilarGroup};

    use super::*;

    #[test]
    fn test_found_text() {
        let mut found = SimilarSearch {
            found: Some(FoundSimilar::default()),
            hashes: PerceptualHashReport::default(),
            count: 12,
        };
        assert_eq!(found_text(&found), "No similar photos among 12 photos");
        let kept = FoundSimilar {
            groups: Vec::new(),
            kept: 4,
        };
        found.found = Some(kept);
        let expected = "No new similar photos among 12 photos, 4 kept before";
        assert_eq!(found_text(&found), expected);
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
        assert_eq!(found_text(&found), expected);
        found.found = None;
        assert!(found_text(&found).contains("stopped"));
    }
}
