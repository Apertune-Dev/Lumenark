//! Finding dust, blemishes of skin, red eyes, and stray hairs, and using the repairs of a photo in others.

use eframe::egui;
use lumenark_core::ImageId;
use lumenark_services::{
    CopiedRepairs, FoundRepairs, RepairCopyJob, RepairCopyReport, RepairSearch, add_found_repairs,
    finish_repair_copy,
};

use crate::app::LumenarkApp;
use crate::develop::adjustments_panel::slider_localized;
use crate::localization::{MessageArgs, MessageId};
use crate::tasks::{TaskError, TaskResult};

const DEFAULT_SENSITIVITY: f32 = 50.0;

/// Something to find in the open photo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Search {
    Dust,
    Blemishes,
    RedEyes,
    StrayHairs,
    /// The places of repairs from another photo.
    Copied,
}

/// What the user copied, and how to look for dust.
pub struct RepairSharing {
    copied: Option<CopiedRepairs>,
    /// In percent.
    sensitivity: f32,
    /// For blemishes of skin, in percent.
    blemish_sensitivity: f32,
    /// For single hairs, in percent.
    hair_sensitivity: f32,
    /// The search in the open photo that is running.
    search: Option<Search>,
}

impl Default for RepairSharing {
    fn default() -> Self {
        Self {
            copied: None,
            sensitivity: DEFAULT_SENSITIVITY,
            blemish_sensitivity: DEFAULT_SENSITIVITY,
            hair_sensitivity: DEFAULT_SENSITIVITY,
            search: None,
        }
    }
}

impl RepairSharing {
    /// Whether there is something to paste.
    pub fn has_copied(&self) -> bool {
        self.copied.is_some()
    }
}

/// The complete status message of a finished search in the open photo. All
/// arguments are raw numbers, so a cached status renders again in another
/// catalog; the previous English assembled the text from fragments.
fn search_result_message(
    search: Option<Search>,
    count: usize,
    without_source: usize,
) -> (MessageId, MessageArgs<'static>) {
    let has_outside = without_source > 0;
    match (count == 0, search == Some(Search::RedEyes), has_outside) {
        (true, true, false) => (MessageId::DevelopStatusNoRedEyesFound, MessageArgs::new()),
        (true, true, true) => (
            MessageId::DevelopStatusNoRedEyesFoundWithOutside,
            MessageArgs::new().with("outside", without_source),
        ),
        (true, false, false) => (
            MessageId::DevelopStatusNothingNewToRepair,
            MessageArgs::new(),
        ),
        (true, false, true) => (
            MessageId::DevelopStatusNothingNewToRepairWithOutside,
            MessageArgs::new().with("outside", without_source),
        ),
        (false, _, false) => (
            MessageId::DevelopStatusRepairsAdded,
            MessageArgs::new().with("count", count),
        ),
        (false, _, true) => (
            MessageId::DevelopStatusRepairsAddedWithOutside,
            MessageArgs::new()
                .with("count", count)
                .with("outside", without_source),
        ),
    }
}

/// The complete status message of a finished copy to library photos. All
/// arguments are raw numbers of photos or repairs.
fn copy_result_message(
    changed: usize,
    without_source: usize,
    failed: usize,
) -> (MessageId, MessageArgs<'static>) {
    match (without_source > 0, failed > 0) {
        (false, false) => (
            MessageId::DevelopStatusRepairsPasted,
            MessageArgs::new().with("changed", changed),
        ),
        (true, false) => (
            MessageId::DevelopStatusRepairsPastedWithOutside,
            MessageArgs::new()
                .with("changed", changed)
                .with("outside", without_source),
        ),
        (false, true) => (
            MessageId::DevelopStatusRepairsPastedWithFailed,
            MessageArgs::new()
                .with("changed", changed)
                .with("failed", failed),
        ),
        (true, true) => (
            MessageId::DevelopStatusRepairsPastedWithOutsideAndFailed,
            MessageArgs::new()
                .with("changed", changed)
                .with("outside", without_source)
                .with("failed", failed),
        ),
    }
}

impl LumenarkApp {
    /// Render the controls to find dust.
    pub(crate) fn ui_dust(&mut self, ui: &mut egui::Ui) {
        let localization = self.localization.clone();
        ui.strong(localization.text(MessageId::DevelopRepairSearchDust));
        ui.add_space(4.0);
        let sharing = &mut self.repair_sharing;
        slider_localized(
            ui,
            &localization,
            MessageId::DevelopRepairSearchSensitivity,
            &MessageArgs::new(),
            &mut sharing.sensitivity,
            (0.0..=100.0, DEFAULT_SENSITIVITY),
            1.0,
            |value| format!("{value:.0}"),
        );
        if self.ui_search_button(
            ui,
            Search::Dust,
            MessageId::DevelopRepairSearchFindDust,
            MessageId::DevelopRepairSearchDustHint,
        ) {
            self.find_dust(ui.ctx());
        }
    }

    /// Render the controls to find blemishes of skin.
    fn ui_blemishes(&mut self, ui: &mut egui::Ui) {
        let localization = self.localization.clone();
        ui.strong(localization.text(MessageId::DevelopRepairSearchSkin));
        ui.add_space(4.0);
        let sharing = &mut self.repair_sharing;
        slider_localized(
            ui,
            &localization,
            MessageId::DevelopRepairSearchSensitivity,
            &MessageArgs::new(),
            &mut sharing.blemish_sensitivity,
            (0.0..=100.0, DEFAULT_SENSITIVITY),
            1.0,
            |value| format!("{value:.0}"),
        );
        if self.ui_search_button(
            ui,
            Search::Blemishes,
            MessageId::DevelopRepairSearchFindBlemishes,
            MessageId::DevelopRepairSearchBlemishesHint,
        ) {
            self.find_blemishes(ui.ctx());
        }
    }

    /// Render the controls to find single hairs around heads.
    fn ui_stray_hairs(&mut self, ui: &mut egui::Ui) {
        let localization = self.localization.clone();
        ui.strong(localization.text(MessageId::DevelopRepairSearchHair));
        ui.add_space(4.0);
        slider_localized(
            ui,
            &localization,
            MessageId::DevelopRepairSearchSensitivity,
            &MessageArgs::new(),
            &mut self.repair_sharing.hair_sensitivity,
            (0.0..=100.0, DEFAULT_SENSITIVITY),
            1.0,
            |value| format!("{value:.0}"),
        );
        if self.ui_search_button(
            ui,
            Search::StrayHairs,
            MessageId::DevelopRepairSearchFindStrayHairs,
            MessageId::DevelopRepairSearchStrayHairsHint,
        ) {
            self.find_stray_hairs(ui.ctx());
        }
    }

    /// A button that starts a search. Returns whether it was clicked.
    fn ui_search_button(
        &self,
        ui: &mut egui::Ui,
        search: Search,
        name: MessageId,
        help: MessageId,
    ) -> bool {
        let localization = &self.localization;
        let running = self.repair_sharing.search;
        ui.horizontal(|ui| {
            let button = ui.add_enabled(
                running.is_none(),
                egui::Button::new(localization.text(name)),
            );
            if running == Some(search) {
                ui.spinner();
            }
            button.on_hover_text(localization.text(help)).clicked()
        })
        .inner
    }

    /// Render the controls below the settings of the repair tool.
    pub(crate) fn ui_repair_search(&mut self, ui: &mut egui::Ui) {
        let localization = self.localization.clone();
        self.ui_dust(ui);
        ui.add_space(8.0);
        ui.push_id("blemishes", |ui| self.ui_blemishes(ui));
        ui.add_space(8.0);
        ui.strong(localization.text(MessageId::DevelopRepairSearchEyes));
        ui.add_space(4.0);
        if self.ui_search_button(
            ui,
            Search::RedEyes,
            MessageId::DevelopRepairSearchFindRedEyes,
            MessageId::DevelopRepairSearchRedEyesHint,
        ) {
            self.find_red_eyes(ui.ctx());
        }
        ui.add_space(8.0);
        ui.push_id("stray hairs", |ui| self.ui_stray_hairs(ui));
        ui.add_space(8.0);
        ui.strong(localization.text(MessageId::DevelopRepairSearchAll));
        ui.add_space(4.0);
        let has_repairs = self
            .session
            .as_ref()
            .is_some_and(|session| !session.graph().repairs.is_empty());
        ui.horizontal(|ui| {
            let copy = ui
                .add_enabled(
                    has_repairs,
                    egui::Button::new(localization.text(MessageId::DevelopRepairSearchCopy)),
                )
                .on_hover_text(localization.text(MessageId::DevelopRepairSearchCopyHint));
            if copy.clicked() {
                self.copy_repairs();
            }
            let can_paste =
                self.repair_sharing.has_copied() && self.repair_sharing.search.is_none();
            let paste = ui
                .add_enabled(
                    can_paste,
                    egui::Button::new(localization.text(MessageId::DevelopRepairSearchPaste)),
                )
                .on_hover_text(localization.text(MessageId::DevelopRepairSearchPasteHint));
            if paste.clicked() {
                self.paste_repairs(ui.ctx());
            }
        });
    }

    fn find_dust(&mut self, ctx: &egui::Context) {
        let Some(session) = &self.session else { return };
        let search = session.dust_search(self.repair_sharing.sensitivity / 100.0);
        self.show_message(MessageId::DevelopStatusLookingForDust, &MessageArgs::new());
        self.search_repairs(ctx, Search::Dust, search);
    }

    /// Repair blemishes on faces, and show the repairs.
    pub(crate) fn find_blemishes(&mut self, ctx: &egui::Context) {
        let sharing = &self.repair_sharing;
        let Some(session) = self.session.as_ref().filter(|_| sharing.search.is_none()) else {
            return;
        };
        let search = session.blemish_search(sharing.blemish_sensitivity / 100.0);
        self.show_message(
            MessageId::DevelopStatusLookingForBlemishes,
            &MessageArgs::new(),
        );
        self.search_repairs(ctx, Search::Blemishes, search);
    }

    /// Correct red eyes on faces, and show the repairs.
    pub(crate) fn find_red_eyes(&mut self, ctx: &egui::Context) {
        let sharing = &self.repair_sharing;
        let Some(session) = self.session.as_ref().filter(|_| sharing.search.is_none()) else {
            return;
        };
        let search = session.red_eye_search();
        self.show_message(
            MessageId::DevelopStatusLookingForRedEyes,
            &MessageArgs::new(),
        );
        self.search_repairs(ctx, Search::RedEyes, search);
    }

    /// Repair single hairs around heads, and show the repairs.
    pub(crate) fn find_stray_hairs(&mut self, ctx: &egui::Context) {
        let sharing = &self.repair_sharing;
        let Some(session) = self.session.as_ref().filter(|_| sharing.search.is_none()) else {
            return;
        };
        let search = session.stray_hair_search(sharing.hair_sensitivity / 100.0);
        self.show_message(
            MessageId::DevelopStatusLookingForStrayHairs,
            &MessageArgs::new(),
        );
        self.search_repairs(ctx, Search::StrayHairs, search);
    }

    fn copy_repairs(&mut self) {
        let Some(copied) = self.session.as_ref().and_then(CopiedRepairs::from_session) else {
            self.show_message(MessageId::DevelopStatusNoRepairsToCopy, &MessageArgs::new());
            return;
        };
        let args = MessageArgs::new().with("count", copied.count());
        self.show_message(MessageId::DevelopStatusRepairsCopied, &args);
        self.repair_sharing.copied = Some(copied);
        self.library.can_paste_repairs = true;
    }

    fn paste_repairs(&mut self, ctx: &egui::Context) {
        let copied = self.repair_sharing.copied.as_ref();
        let Some((session, copied)) = self.session.as_ref().zip(copied) else {
            return;
        };
        let search = session.copied_repair_search(copied);
        self.show_message(MessageId::DevelopStatusPastingRepairs, &MessageArgs::new());
        self.search_repairs(ctx, Search::Copied, search);
    }

    /// Search in the open photo on another thread.
    fn search_repairs(&mut self, ctx: &egui::Context, kind: Search, search: RepairSearch) {
        let Some(session) = &self.session else { return };
        let id = session.image_ref().id;
        self.repair_sharing.search = Some(kind);
        self.tasks.run(
            ctx,
            move || search.run(),
            move |result| TaskResult::Repairs { id, result },
        );
    }

    /// Use the repairs that were found, unless the user opened another photo.
    pub(crate) fn finish_repair_search(
        &mut self,
        id: ImageId,
        result: Result<FoundRepairs, TaskError>,
    ) {
        let search = self.repair_sharing.search.take();
        let is_open = |session: &lumenark_services::ImageSession| session.image_ref().id == id;
        let Some(session) = self.session.as_mut().filter(|session| is_open(session)) else {
            return;
        };
        let found = match result {
            Ok(found) => found,
            Err(e) => {
                return self.show_task_error(MessageId::DevelopErrorRepairsFind, e.as_ref());
            }
        };
        let without_source = found.without_source;
        // Changes until now are a step of their own.
        session.finish_step();
        let count = add_found_repairs(session, found);
        if count > 0 {
            self.mark_edits_dirty();
            self.repair_tool.select(None);
        }
        let (id, args) = search_result_message(search, count, without_source);
        self.show_message(id, &args);
    }

    /// Use the copied repairs for photos of the library, on another thread.
    pub(crate) fn paste_repairs_to(&mut self, ctx: &egui::Context, ids: &[ImageId]) {
        let copied = self.repair_sharing.copied.clone();
        let Some((catalog, copied)) = self.catalog.as_ref().zip(copied) else {
            return;
        };
        match RepairCopyJob::new(catalog, copied, ids) {
            Ok(job) => {
                let args = MessageArgs::new().with("count", ids.len());
                self.show_message(MessageId::DevelopStatusRepairingPhotos, &args);
                self.tasks
                    .run(ctx, move || Ok(job.run()), TaskResult::RepairsCopied);
            }
            Err(e) => self.show_service_error(MessageId::DevelopErrorRepairsPaste, &e),
        }
    }

    /// Save the repairs for all photos.
    pub(crate) fn finish_repair_copies(&mut self, result: Result<RepairCopyReport, TaskError>) {
        let report = match result {
            Ok(report) => report,
            Err(e) => {
                return self.show_task_error(MessageId::DevelopErrorRepairsPaste, e.as_ref());
            }
        };
        let mut failed = report.failed;
        let mut without_source = 0;
        let mut changed = 0;
        for copy in report.copies {
            let id = copy.id;
            without_source += copy.found.without_source;
            let open = self.session.as_mut().filter(|s| s.image_ref().id == id);
            if let Some(session) = open {
                session.finish_step();
                if add_found_repairs(session, copy.found) > 0 {
                    self.mark_edits_dirty();
                    changed += 1;
                }
                continue;
            }
            let Some(catalog) = &self.catalog else { return };
            match finish_repair_copy(catalog, copy) {
                Ok(0) => {}
                Ok(_) => {
                    self.library.thumbnails.invalidate(id);
                    changed += 1;
                }
                Err(e) => {
                    // For example because the photo was removed meanwhile.
                    tracing::warn!(error = %e, "Cannot save copied repairs");
                    failed += 1;
                }
            }
        }
        let (id, args) = copy_result_message(changed, without_source, failed);
        self.show_message(id, &args);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::localization::{Localizer, StatusMessage};

    #[test]
    fn exact_english_for_the_search_texts() {
        let localization = Localizer::bootstrap();
        for (id, expected) in [
            (MessageId::DevelopRepairSearchDust, "Dust"),
            (MessageId::DevelopRepairSearchSensitivity, "Sensitivity"),
            (
                MessageId::DevelopRepairSearchDustHint,
                "Repair small dark spots on smooth areas, for example in the sky",
            ),
            (MessageId::DevelopRepairSearchFindDust, "Find dust"),
            (MessageId::DevelopRepairSearchSkin, "Skin"),
            (
                MessageId::DevelopRepairSearchBlemishesHint,
                "Repair pimples and small spots on faces. Dark moles stay. Click on a circle to change or delete a repair",
            ),
            (
                MessageId::DevelopRepairSearchFindBlemishes,
                "Find blemishes",
            ),
            (MessageId::DevelopRepairSearchEyes, "Eyes"),
            (
                MessageId::DevelopRepairSearchRedEyesHint,
                "Make pupils dark that are red from a flash. To correct one by hand, choose Red eye above and click on it",
            ),
            (MessageId::DevelopRepairSearchFindRedEyes, "Find red eyes"),
            (MessageId::DevelopRepairSearchAll, "All repairs"),
            (MessageId::DevelopRepairSearchCopy, "Copy"),
            (
                MessageId::DevelopRepairSearchCopyHint,
                "For other photos with the same dust. To paste into several photos, select them in the Library and right-click one of them",
            ),
            (MessageId::DevelopRepairSearchPaste, "Paste"),
            (
                MessageId::DevelopRepairSearchPasteHint,
                "Repair the same places of the camera sensor in this photo",
            ),
            (MessageId::DevelopStatusLookingForDust, "Looking for dust…"),
            (
                MessageId::DevelopStatusLookingForBlemishes,
                "Looking for blemishes…",
            ),
            (
                MessageId::DevelopStatusLookingForRedEyes,
                "Looking for red eyes…",
            ),
            (MessageId::DevelopRepairSearchHair, "Hair"),
            (
                MessageId::DevelopRepairSearchStrayHairsHint,
                "Repair single hairs in front of the background around heads. Click on a line to change or delete a repair",
            ),
            (
                MessageId::DevelopRepairSearchFindStrayHairs,
                "Find stray hairs",
            ),
            (
                MessageId::DevelopStatusLookingForStrayHairs,
                "Looking for stray hairs…",
            ),
            (MessageId::DevelopStatusPastingRepairs, "Pasting repairs…"),
            (
                MessageId::DevelopStatusNoRepairsToCopy,
                "Nothing to copy. Red eyes are at another place in other photos",
            ),
        ] {
            assert_eq!(localization.text(id), expected, "{id:?}");
        }
    }

    #[test]
    fn search_result_messages_cover_every_combination() {
        let localization = Localizer::bootstrap();
        let format = |search: Option<Search>, count: usize, without_source: usize| {
            let (id, args) = search_result_message(search, count, without_source);
            localization.format(id, &args)
        };
        // Byte-identical to the previous fragment-assembled English.
        assert_eq!(format(Some(Search::RedEyes), 0, 0), "No red eyes found");
        assert_eq!(
            format(Some(Search::RedEyes), 0, 2),
            "No red eyes found. 2 did not fit into this photo"
        );
        assert_eq!(format(Some(Search::Dust), 0, 0), "Nothing new to repair");
        assert_eq!(
            format(Some(Search::Dust), 0, 1),
            "Nothing new to repair. 1 did not fit into this photo"
        );
        assert_eq!(format(Some(Search::Dust), 1, 0), "Added 1 repair");
        assert_eq!(format(Some(Search::Dust), 3, 0), "Added 3 repairs");
        assert_eq!(
            format(Some(Search::Dust), 1, 2),
            "Added 1 repair. 2 did not fit into this photo"
        );
        assert_eq!(
            format(Some(Search::Dust), 3, 2),
            "Added 3 repairs. 2 did not fit into this photo"
        );
        // Any search with additions reports them, also red eyes and copies.
        assert_eq!(format(Some(Search::RedEyes), 2, 0), "Added 2 repairs");
        assert_eq!(format(Some(Search::Copied), 2, 0), "Added 2 repairs");
        assert_eq!(format(None, 2, 0), "Added 2 repairs");
    }

    #[test]
    fn copy_result_messages_cover_every_combination() {
        let localization = Localizer::bootstrap();
        let format = |changed: usize, without_source: usize, failed: usize| {
            let (id, args) = copy_result_message(changed, without_source, failed);
            localization.format(id, &args)
        };
        // Byte-identical to the previous fragment-assembled English.
        assert_eq!(format(1, 0, 0), "Repaired 1 photo");
        assert_eq!(format(3, 0, 0), "Repaired 3 photos");
        assert_eq!(format(0, 0, 0), "Repaired 0 photos");
        assert_eq!(format(2, 1, 0), "Repaired 2 photos. 1 repair did not fit");
        assert_eq!(format(2, 3, 0), "Repaired 2 photos. 3 repairs did not fit");
        assert_eq!(format(2, 0, 1), "Repaired 2 photos. 1 photo failed");
        assert_eq!(format(2, 0, 3), "Repaired 2 photos. 3 photos failed");
        assert_eq!(
            format(1, 1, 1),
            "Repaired 1 photo. 1 repair did not fit. 1 photo failed"
        );
        assert_eq!(
            format(3, 2, 4),
            "Repaired 3 photos. 2 repairs did not fit. 4 photos failed"
        );
    }

    #[test]
    fn copied_and_repairing_statuses_use_complete_plurals() {
        let localization = Localizer::bootstrap();
        for (count, expected) in [(1_usize, "Copied 1 repair"), (3_usize, "Copied 3 repairs")] {
            let args = MessageArgs::new().with("count", count);
            assert_eq!(
                localization.format(MessageId::DevelopStatusRepairsCopied, &args),
                expected,
                "{count}"
            );
        }
        for (count, expected) in [
            (1_usize, "Repairing 1 photo…"),
            (3_usize, "Repairing 3 photos…"),
        ] {
            let args = MessageArgs::new().with("count", count);
            assert_eq!(
                localization.format(MessageId::DevelopStatusRepairingPhotos, &args),
                expected,
                "{count}"
            );
        }
    }

    #[test]
    fn exact_english_for_the_search_errors() {
        let localization = Localizer::bootstrap();
        let args = MessageArgs::new().with(crate::localization::TECHNICAL_DETAILS, "disk failure");
        assert_eq!(
            localization.format(MessageId::DevelopErrorRepairsFind, &args),
            "Failed to find repairs: disk failure"
        );
        assert_eq!(
            localization.format(MessageId::DevelopErrorRepairsPaste, &args),
            "Failed to paste repairs: disk failure"
        );
    }

    #[test]
    fn structured_task_errors_map_and_keep_their_fallback() {
        use crate::app::task_error_message;
        use lumenark_services::ServiceError;

        // A structured service error inside a task error maps like a direct
        // one. NoFaces is now mapped to its shared message, byte-identical to
        // the previous raw Display output.
        let error: TaskError = Box::new(ServiceError::NoFaces);
        let (id, args) = task_error_message(MessageId::DevelopErrorRepairsFind, error.as_ref());
        assert_eq!(id, MessageId::ErrorNoFaces);
        let localization = Localizer::bootstrap();
        assert_eq!(
            localization.format(id, &args.as_args()),
            "No faces were found in the photo. They have to be big enough and visible"
        );
        // A deferred variant keeps the wrapper with raw details.
        let error: TaskError = Box::new(ServiceError::Template(
            lumenark_core::CoreError::InvalidComment("bad comment".into()),
        ));
        let (id, args) = task_error_message(MessageId::DevelopErrorRepairsFind, error.as_ref());
        assert_eq!(id, MessageId::DevelopErrorRepairsFind);
        assert_eq!(
            localization.format(id, &args.as_args()),
            format!("Failed to find repairs: {}", error)
        );
        // A mapped variant keeps its shared mapping.
        let error: TaskError = Box::new(ServiceError::PhotoMissing);
        let (id, _) = task_error_message(MessageId::DevelopErrorRepairsFind, error.as_ref());
        assert_eq!(id, MessageId::ErrorPhotoMissing);
        // An unstructured diagnostic stays raw technical details.
        let error: TaskError = Box::new(std::io::Error::other("os diagnostic"));
        let (id, args) = task_error_message(MessageId::DevelopErrorRepairsPaste, error.as_ref());
        assert_eq!(id, MessageId::DevelopErrorRepairsPaste);
        assert_eq!(
            localization.format(id, &args.as_args()),
            "Failed to paste repairs: os diagnostic"
        );
    }

    #[test]
    fn the_search_status_rerenders_from_its_source() {
        let localization = Localizer::bootstrap();
        let (id, args) = search_result_message(Some(Search::Dust), 3, 2);
        let mut status = StatusMessage::localized(&localization, id, &args, false);
        assert_eq!(
            status.text(),
            "Added 3 repairs. 2 did not fit into this photo"
        );
        status.reload(&localization);
        assert_eq!(
            status.text(),
            "Added 3 repairs. 2 did not fit into this photo"
        );

        let (id, args) = copy_result_message(2, 1, 1);
        let mut status = StatusMessage::localized(&localization, id, &args, false);
        assert_eq!(
            status.text(),
            "Repaired 2 photos. 1 repair did not fit. 1 photo failed"
        );
        status.reload(&localization);
        assert_eq!(
            status.text(),
            "Repaired 2 photos. 1 repair did not fit. 1 photo failed"
        );
    }
}
