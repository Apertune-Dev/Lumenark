//! Combining RAW and JPEG photos in the library, and separating them again.

use eframe::egui;
use lumenark_core::ImageId;
use lumenark_services::{Pair, PairChoice, combine_pairs, find_pairs, separate_pairs};

use crate::app::LumenarkApp;
use crate::library::sidebar::ui_confirm_with;
use crate::library::view::{LibraryView, PhotoAction, photo_count};

/// Pairs where both photos have different metadata or edits.
pub(crate) struct PairQuestion {
    pairs: Vec<Pair>,
    choice: PairChoice,
}

impl LibraryView {
    /// Render the buttons that make sense for the photos `ids`.
    pub(crate) fn ui_pair_actions(
        &self,
        ui: &mut egui::Ui,
        ids: &[ImageId],
        action: &mut Option<PhotoAction>,
    ) {
        let mut images = ids.iter().filter_map(|id| self.library.image(*id));
        if ids.len() > 1 {
            let hint = "Selected RAW and JPEG or HEIC photos with the same name become one photo, if they \
                        are in the same folder or were taken at the same time. The files stay \
                        where they are";
            let button = ui.button("Combine RAW and JPEG");
            if button.on_hover_text(hint).clicked() {
                *action = Some(PhotoAction::CombinePairs);
            }
        }
        if images.any(|image| image.companion.is_some()) {
            let hint = "The JPEG becomes a photo of its own, with the same metadata but without \
                        edits";
            let button = ui.button("Separate RAW and JPEG");
            if button.on_hover_text(hint).clicked() {
                *action = Some(PhotoAction::SeparatePairs);
            }
        }
    }
}

impl LumenarkApp {
    /// Combine what is clear, and ask about the rest.
    pub(crate) fn combine_pairs(&mut self, ctx: &egui::Context, ids: &[ImageId]) {
        // The catalog must have the latest texts and edits.
        self.finish_descriptions(&[]);
        if !self.may_close_session() {
            return;
        }
        let Some(catalog) = &self.catalog else { return };
        let found = match find_pairs(catalog, ids) {
            Ok(found) => found,
            Err(e) => return self.show_error("Failed to find RAW and JPEG pairs", &e),
        };
        let (unclear, clear): (Vec<_>, Vec<_>) =
            found.pairs.into_iter().partition(|pair| pair.has_conflict);
        if clear.is_empty() && unclear.is_empty() {
            self.show_status(if found.with_copies > 0 {
                "Not combined, because the JPEG has virtual copies. Remove them first"
            } else {
                "No RAW and JPEG photos with the same name are selected"
            });
            return;
        }
        if !clear.is_empty() {
            self.finish_combining(ctx, &clear, PairChoice::Raw);
        }
        if !unclear.is_empty() {
            self.library.pair_question = Some(PairQuestion {
                pairs: unclear,
                choice: PairChoice::Raw,
            });
        }
    }

    fn finish_combining(&mut self, ctx: &egui::Context, pairs: &[Pair], choice: PairChoice) {
        let Some(catalog) = &self.catalog else { return };
        let result = combine_pairs(catalog, pairs, choice);
        // Some may be combined even after an error.
        let is_removed = |id: &ImageId| {
            let image = catalog.get_image(*id);
            image.is_err()
        };
        let removed: Vec<_> = pairs.iter().map(|pair| pair.jpeg).collect();
        let removed: Vec<_> = removed.into_iter().filter(is_removed).collect();
        self.close_removed_photo(&removed);
        self.library.thumbnails.remove(&removed);
        for pair in pairs {
            self.library.thumbnails.invalidate(pair.raw);
        }
        self.refresh_catalog_info();
        self.show_changed_edits(ctx);
        match result {
            Ok(()) => self.show_status(format!(
                "RAW and JPEG combined: {}",
                photo_count(pairs.len())
            )),
            Err(e) => self.show_error("Failed to combine RAW and JPEG", &e),
        }
    }

    /// Ask which photo wins if both have different metadata or edits.
    pub(crate) fn ui_pair_question(&mut self, ctx: &egui::Context) {
        let Some(question) = &mut self.library.pair_question else {
            return;
        };
        let count = photo_count(question.pairs.len());
        let title = format!("Combine RAW and JPEG of {count}?");
        let text = "The RAW and the JPEG photo have different ratings, labels, flags, or texts, or \
                    the JPEG has edits. Which ones do you want to keep? Keywords and folders of \
                    both are kept.";
        let answer = ui_confirm_with(ctx, &title, text, "Combine", |ui| {
            ui.add_space(4.0);
            for (choice, name, hint) in [
                (
                    PairChoice::Raw,
                    "Those of the RAW photo",
                    "Edits of the JPEG photo are deleted. This cannot be undone.",
                ),
                (
                    PairChoice::Jpeg,
                    "Those of the JPEG photo",
                    "If it has edits, they replace those of the RAW photo, which stay in the \
                     history. They can look different on a RAW photo.",
                ),
            ] {
                ui.radio_value(&mut question.choice, choice, name);
                ui.indent(name, |ui| ui.weak(hint));
            }
        });
        let Some(is_confirmed) = answer else { return };
        if let Some(question) = self.library.pair_question.take()
            && is_confirmed
        {
            self.finish_combining(ctx, &question.pairs, question.choice);
        }
    }

    pub(crate) fn separate_pairs(&mut self, ids: &[ImageId]) {
        self.finish_descriptions(&[]);
        let Some(catalog) = &self.catalog else { return };
        let result = separate_pairs(catalog, ids);
        self.refresh_catalog_info();
        let report = match result {
            Ok(report) => report,
            Err(e) => return self.show_error("Failed to separate RAW and JPEG", &e),
        };
        let text = format!("RAW and JPEG separated: {}", photo_count(report.separated));
        match report.failed.first() {
            Some(first) => {
                let name = first.path.file_name().unwrap_or_default().display();
                let reason = std::io::Error::other(format!("{name}: {}", first.reason));
                self.show_error(&format!("{text}, {} failed", report.failed.len()), &reason);
            }
            None => self.show_status(text),
        }
    }
}
