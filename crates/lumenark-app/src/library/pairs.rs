//! Combining RAW and JPEG photos in the library, and separating them again.

use eframe::egui;
use lumenark_core::ImageId;
use lumenark_services::{
    Pair, PairChoice, SeparateReport, combine_pairs, find_pairs, separate_pairs,
};

use crate::app::LumenarkApp;
use crate::library::sidebar::ui_confirm_with_localized;
use crate::library::view::{LibraryView, PhotoAction};
use crate::localization::{Localizer, MessageArgs, MessageId, TECHNICAL_DETAILS};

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
        localization: &Localizer,
        action: &mut Option<PhotoAction>,
    ) {
        let mut images = ids.iter().filter_map(|id| self.library.image(*id));
        if ids.len() > 1 {
            let hint = localization.text(MessageId::LibraryCombinePairsHint);
            let button = ui.button(localization.text(MessageId::LibraryCombinePairs));
            if button.on_hover_text(hint).clicked() {
                *action = Some(PhotoAction::CombinePairs);
            }
        }
        if images.any(|image| image.companion.is_some()) {
            let hint = localization.text(MessageId::LibrarySeparatePairsHint);
            let button = ui.button(localization.text(MessageId::LibrarySeparatePairs));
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
            Err(e) => return self.show_service_error(MessageId::ErrorFindPairs, &e),
        };
        let (unclear, clear): (Vec<_>, Vec<_>) =
            found.pairs.into_iter().partition(|pair| pair.has_conflict);
        if clear.is_empty() && unclear.is_empty() {
            let id = if found.with_copies > 0 {
                MessageId::StatusPairsNotCombinedCopies
            } else {
                MessageId::StatusPairsNoneSelected
            };
            self.show_message(id, &MessageArgs::new());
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
            Ok(()) => {
                let args = MessageArgs::new().with("count", pairs.len());
                self.show_message(MessageId::StatusPairsCombined, &args);
            }
            Err(e) => self.show_service_error(MessageId::ErrorCombinePairs, &e),
        }
    }

    /// Ask which photo wins if both have different metadata or edits.
    pub(crate) fn ui_pair_question(&mut self, ctx: &egui::Context) {
        let localization = self.localization.clone();
        let Some(question) = &mut self.library.pair_question else {
            return;
        };
        let args = MessageArgs::new().with("count", question.pairs.len());
        let title = localization.format(MessageId::LibraryPairQuestionTitle, &args);
        let text = localization.text(MessageId::LibraryPairQuestionText);
        let accept = localization.text(MessageId::ActionCombine);
        let answer = ui_confirm_with_localized(ctx, &localization, &title, &text, &accept, |ui| {
            ui.add_space(4.0);
            for (choice, key, name, hint) in [
                (
                    PairChoice::Raw,
                    "pair-choice-raw",
                    MessageId::LibraryPairRawChoice,
                    MessageId::LibraryPairRawHint,
                ),
                (
                    PairChoice::Jpeg,
                    "pair-choice-jpeg",
                    MessageId::LibraryPairJpegChoice,
                    MessageId::LibraryPairJpegHint,
                ),
            ] {
                ui.radio_value(&mut question.choice, choice, localization.text(name));
                // A stable key, not the localized name, identifies the indent.
                ui.indent(key, |ui| ui.weak(localization.text(hint)));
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
            Err(e) => return self.show_service_error(MessageId::ErrorSeparatePairs, &e),
        };
        match report.failed.first() {
            Some(first) => {
                let name = first.path.file_name().unwrap_or_default().display();
                let details = format!("{name}: {}", first.reason);
                let args = separated_args(&report, Some(&details));
                let error = std::io::Error::other(details.clone());
                self.show_message_error_with_args(MessageId::StatusPairsSeparated, &args, &error);
            }
            None => {
                let args = separated_args(&report, None);
                self.show_message(MessageId::StatusPairsSeparated, &args);
            }
        }
    }
}

/// The arguments of the separated-pairs status. `details` is the raw reason of
/// the first file that could not be read, if any.
fn separated_args<'a>(report: &SeparateReport, details: Option<&'a str>) -> MessageArgs<'a> {
    let failed = report.failed.len();
    MessageArgs::new()
        .with("count", report.separated)
        .with("failed-kind", if failed == 0 { "zero" } else { "nonzero" })
        .with("failed", failed)
        .with(
            "details-kind",
            if details.is_some() { "nonzero" } else { "zero" },
        )
        .with(TECHNICAL_DETAILS, details.unwrap_or(""))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_separated_text() {
        let localization = Localizer::bootstrap();
        let text = |report: &SeparateReport, details: Option<&str>| {
            let args = separated_args(report, details);
            localization.format(MessageId::StatusPairsSeparated, &args)
        };
        let mut report = SeparateReport {
            separated: 1,
            ..Default::default()
        };
        assert_eq!(text(&report, None), "RAW and JPEG separated: 1 photo");
        report.separated = 3;
        assert_eq!(text(&report, None), "RAW and JPEG separated: 3 photos");
        report.failed.push(lumenark_services::FailedFile {
            path: "/photos/a.dng".into(),
            reason: "disk failure".into(),
        });
        let expected = "RAW and JPEG separated: 3 photos, 1 failed: a.dng: disk failure";
        assert_eq!(text(&report, Some("a.dng: disk failure")), expected);
    }
}
