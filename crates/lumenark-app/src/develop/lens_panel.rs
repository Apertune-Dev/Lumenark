//! Settings for correcting the lens.

use std::path::PathBuf;

use eframe::egui;
use lumenark_core::{Defringe, LensCorrection, LensProfile, ManualLens};
use lumenark_services::{
    CheckedLensProfiles, ImageSession, LensChoice, LensProfileImportReport, LensProfileLibrary,
};

use crate::app::LumenarkApp;
use crate::develop::adjustments_panel::{
    percentage_localized, slider_localized, strength_localized,
};
use crate::localization::{Localizer, MessageArgs, MessageId, OwnedMessageArgs};
use crate::tasks::{TaskError, TaskResult};
use crate::toggle::{Toggle, ToggleUi};

/// Longest list of lenses to show.
const MAX_RESULTS: usize = 200;
const APERTURE_RANGE: std::ops::RangeInclusive<f32> = 0.7..=64.0;
const FOCAL_RANGE: std::ops::RangeInclusive<f32> = 1.0..=2000.0;

/// State of the panel that is not part of the edits.
#[derive(Default)]
pub struct LensPanel {
    /// Whether the list of lenses is open.
    is_choosing: bool,
    query: String,
    /// The query that `results` belong to.
    searched: Option<String>,
    results: Vec<LensChoice>,
    /// Persistent user-imported profiles.
    library: LensProfileLibrary,
    /// Files being checked in background tasks.
    importing: usize,
}

/// What the user wants to change.
enum Change {
    Settings(LensCorrection),
    /// Lens, focal length, and aperture.
    Profile(Option<String>, Option<f32>, Option<f32>),
    /// What the photo itself contains.
    Embedded,
    Import,
}

/// Render the title of a group. Returns whether the user wants to reset it.
fn title_with_reset(ui: &mut egui::Ui, localization: &Localizer, text: &str) -> bool {
    ui.horizontal(|ui| {
        ui.strong(text);
        let layout = egui::Layout::right_to_left(egui::Align::Center);
        ui.with_layout(layout, |ui| {
            ui.small_button(localization.text(MessageId::DevelopLensReset))
                .clicked()
        })
        .inner
    })
    .inner
}

impl LensPanel {
    /// Load the persistent imported-profile library.
    pub fn load(folder: PathBuf) -> Self {
        Self {
            library: LensProfileLibrary::load(folder),
            ..Self::default()
        }
    }

    /// Read imported profiles again after a backup restore.
    pub(crate) fn reload(&mut self, folder: PathBuf) {
        self.library.reload(folder);
        self.reset();
    }

    fn ui(
        &mut self,
        ui: &mut egui::Ui,
        session: &ImageSession,
        localization: &Localizer,
    ) -> Option<Change> {
        let lens = &session.graph().lens;
        let mut settings = lens.clone();
        ui.toggle(
            &mut settings.is_enabled,
            localization.text(MessageId::DevelopLensCorrect),
        )
        .on_hover_text(localization.text(MessageId::DevelopLensCorrectHint));
        ui.add_space(4.0);

        let mut change = None;
        ui.add_enabled_ui(lens.is_enabled, |ui| {
            ui.strong(localization.text(MessageId::DevelopLensProfileTitle));
            change = self.ui_profile(ui, session, localization);
            if let Some(profile) = &lens.profile {
                profile_amounts(ui, profile, &mut settings, localization);
            }
            ui.add_space(8.0);
            if title_with_reset(
                ui,
                localization,
                &localization.text(MessageId::DevelopLensManualTitle),
            ) {
                settings.manual = ManualLens::default();
            }
            let manual = &mut settings.manual;
            percentage_localized(
                ui,
                localization,
                MessageId::DevelopLensDistortion,
                &MessageArgs::new(),
                &mut manual.distortion,
            );
            percentage_localized(
                ui,
                localization,
                MessageId::DevelopLensCorners,
                &MessageArgs::new(),
                &mut manual.corners,
            );
            percentage_localized(
                ui,
                localization,
                MessageId::DevelopLensRedCyan,
                &MessageArgs::new(),
                &mut manual.red_cyan,
            );
            percentage_localized(
                ui,
                localization,
                MessageId::DevelopLensBlueYellow,
                &MessageArgs::new(),
                &mut manual.blue_yellow,
            );
            ui.add_space(8.0);
            if title_with_reset(
                ui,
                localization,
                &localization.text(MessageId::DevelopLensFringesTitle),
            ) {
                settings.defringe = Defringe::default();
            }
            let defringe = &mut settings.defringe;
            strength_localized(
                ui,
                localization,
                MessageId::DevelopLensPurple,
                &MessageArgs::new(),
                &mut defringe.purple,
                0.0,
            );
            strength_localized(
                ui,
                localization,
                MessageId::DevelopLensGreen,
                &MessageArgs::new(),
                &mut defringe.green,
                0.0,
            );
            ui.weak(localization.text(MessageId::DevelopLensZoomHint));
        });
        ui.add_space(4.0);
        ui.weak(localization.text(MessageId::DevelopLensAppliesHint));
        change.or_else(|| (settings != *lens).then_some(Change::Settings(settings)))
    }

    /// Choose the lens.
    fn ui_profile(
        &mut self,
        ui: &mut egui::Ui,
        session: &ImageSession,
        localization: &Localizer,
    ) -> Option<Change> {
        let profile = session.graph().lens.profile.as_ref();
        let detected = session.detected_lens();
        let embedded = session.embedded_lens();
        let mut change = None;

        let mut is_used = profile.is_some();
        let toggle = ui
            .toggle(
                &mut is_used,
                localization.text(MessageId::DevelopLensUseProfile),
            )
            .on_hover_text(localization.text(MessageId::DevelopLensUseProfileHint));
        if toggle.changed() {
            match detected {
                _ if !is_used => change = Some(Change::Profile(None, None, None)),
                Some(lens) => change = Some(Change::Profile(Some(lens.into()), None, None)),
                None if embedded.is_some() => change = Some(Change::Embedded),
                None => self.is_choosing = true,
            }
        }
        ui.horizontal_wrapped(|ui| {
            if ui
                .selectable_label(
                    self.is_choosing,
                    localization.text(MessageId::DevelopLensChoose),
                )
                .clicked()
            {
                self.is_choosing = !self.is_choosing;
            }
            if ui
                .button(localization.text(MessageId::DevelopActionImport))
                .on_hover_text(localization.text(MessageId::DevelopLensImportHint))
                .clicked()
            {
                change = Some(Change::Import);
            }
            if self.importing > 0 {
                ui.spinner();
            }
        });

        // Both are only alternatives if the lens is in the database.
        if let (Some(profile), Some(lens), Some(_)) = (profile, detected, embedded) {
            ui.horizontal_wrapped(|ui| {
                let hint = localization.text(MessageId::DevelopLensSourceDatabaseHint);
                let database = ui.selectable_label(
                    !profile.is_embedded,
                    localization.text(MessageId::DevelopLensSourceDatabase),
                );
                if database.on_hover_text(hint).clicked() && profile.is_embedded {
                    change = Some(Change::Profile(Some(lens.into()), None, None));
                }
                let hint = localization.text(MessageId::DevelopLensSourceEmbeddedHint);
                let photo = ui.selectable_label(
                    profile.is_embedded,
                    localization.text(MessageId::DevelopLensSourceEmbedded),
                );
                if photo.on_hover_text(hint).clicked() && !profile.is_embedded {
                    change = Some(Change::Embedded);
                }
            });
        }
        match (profile, detected) {
            (Some(profile), _) if profile.is_embedded => {
                if !profile.lens.is_empty() {
                    ui.label(&profile.lens);
                }
                ui.weak(localization.text(MessageId::DevelopLensSourceEmbeddedHint));
            }
            (Some(profile), _) => {
                ui.label(&profile.lens);
                if let Some(values) = shot_values(ui, profile, localization) {
                    let [focal_length, aperture] = values;
                    change = Some(Change::Profile(
                        Some(profile.lens.clone()),
                        focal_length,
                        aperture,
                    ));
                }
            }
            (None, Some(lens)) => {
                // The raw detected lens name stays verbatim.
                let args = MessageArgs::new().with("name", lens);
                ui.weak(localization.format(MessageId::DevelopLensFound, &args));
            }
            (None, None) if embedded.is_some() => {
                ui.weak(localization.text(MessageId::DevelopLensPhotoContainsProfile));
            }
            (None, None) => {
                let stored = session.shot().lens.as_deref();
                // The raw stored lens name stays verbatim.
                let args = MessageArgs::new()
                    .with(
                        "stored-kind",
                        if stored.is_some() { "known" } else { "unknown" },
                    )
                    .with("lens", stored.unwrap_or(""));
                ui.weak(localization.format(MessageId::DevelopLensNotFound, &args));
            }
        }
        if profile.is_none() && !session.image_ref().format.is_raw() {
            ui.weak(localization.text(MessageId::DevelopLensFinishedPhotoHint));
        }
        if self.is_choosing
            && let Some(lens) = self.ui_list(ui, session, localization)
        {
            self.is_choosing = false;
            // Keep values that the user entered.
            let profile = profile.filter(|profile| !profile.is_embedded);
            let focal_length = profile.map(|p| p.focal_length);
            let aperture = profile.and_then(|p| p.aperture);
            change = Some(Change::Profile(Some(lens), focal_length, aperture));
        }
        change
    }

    /// Show the lenses that contain the query. Returns the one that the user chose.
    fn ui_list(
        &mut self,
        ui: &mut egui::Ui,
        session: &ImageSession,
        localization: &Localizer,
    ) -> Option<String> {
        ui.add(
            egui::TextEdit::singleline(&mut self.query)
                .hint_text(localization.text(MessageId::DevelopLensSearchHint))
                .desired_width(f32::INFINITY),
        );
        if self.searched.as_ref() != Some(&self.query) {
            self.results = session.search_lenses(&self.query);
            self.searched = Some(self.query.clone());
        }
        let count = self.results.len();
        let mut chosen = None;
        egui::ScrollArea::vertical()
            .id_salt("lenses")
            .max_height(200.0)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                for lens in self.results.iter().take(MAX_RESULTS) {
                    // The raw lens name stays verbatim in both branches.
                    let args = MessageArgs::new()
                        .with("source", if lens.imported { "imported" } else { "lensfun" })
                        .with("name", lens.name.as_str());
                    let label = localization.format(MessageId::DevelopLensChoiceName, &args);
                    let button = egui::Button::selectable(false, label).truncate();
                    if ui.add(button).on_hover_text(lens.name.as_str()).clicked() {
                        chosen = Some(lens.name.clone());
                    }
                }
            });
        let (found_kind, shown) = match count {
            0 => ("none", 0),
            1..=MAX_RESULTS => ("some", 0),
            _ => ("capped", MAX_RESULTS),
        };
        let args = MessageArgs::new()
            .with("found-kind", found_kind)
            .with("count", count)
            .with("shown", shown);
        ui.weak(localization.format(MessageId::DevelopLensSearchCount, &args));
        chosen
    }

    /// Forget what belongs to the previous photo, but keep the library and running imports.
    pub fn reset(&mut self) {
        self.is_choosing = false;
        self.query.clear();
        self.searched = None;
        self.results.clear();
    }
}

/// Focal length and aperture, which the camera may not have stored. Returns both if the
/// user changed one.
fn shot_values(
    ui: &mut egui::Ui,
    profile: &LensProfile,
    localization: &Localizer,
) -> Option<[Option<f32>; 2]> {
    let mut focal_length = profile.focal_length;
    // The brightness is not corrected without an aperture.
    let mut aperture = profile.aperture.unwrap_or(0.0);
    let is_changed = ui
        .horizontal(|ui| {
            let focal = egui::DragValue::new(&mut focal_length)
                .range(FOCAL_RANGE)
                .speed(0.5)
                .max_decimals(1)
                .suffix(" mm");
            let is_changed = ui
                .add(focal)
                .on_hover_text(localization.text(MessageId::DevelopLensFocalLengthHint))
                .changed();
            let opening = egui::DragValue::new(&mut aperture)
                .speed(0.05)
                .max_decimals(1)
                .custom_formatter(|value, _| {
                    if value > 0.0 {
                        format!("f/{value:.1}")
                    } else {
                        "f/?".to_string()
                    }
                });
            let help = localization.text(MessageId::DevelopLensApertureHint);
            ui.add(opening).on_hover_text(help).changed() | is_changed
        })
        .inner;
    let limited = aperture.clamp(*APERTURE_RANGE.start(), *APERTURE_RANGE.end());
    is_changed.then_some([Some(focal_length), (aperture > 0.0).then_some(limited)])
}

/// How much of the profile to use. Kinds that were not measured are greyed out.
fn profile_amounts(
    ui: &mut egui::Ui,
    profile: &LensProfile,
    settings: &mut LensCorrection,
    localization: &Localizer,
) {
    let args = MessageArgs::new().with(
        "profile-kind",
        if profile.is_embedded {
            "embedded"
        } else {
            "database"
        },
    );
    let missing = localization.format(MessageId::DevelopLensAmountMissingHint, &args);
    let mut amount = |id: MessageId, value: &mut f32, is_known: bool| {
        let range = LensCorrection::AMOUNT_RANGE;
        ui.add_enabled_ui(is_known, |ui| {
            slider_localized(
                ui,
                localization,
                id,
                &MessageArgs::new(),
                value,
                (range, 100.0),
                1.0,
                |v| format!("{v:.0} %"),
            );
        })
        .response
        .on_disabled_hover_text(&missing);
    };
    amount(
        MessageId::DevelopLensDistortion,
        &mut settings.distortion_amount,
        profile.distortion.is_some(),
    );
    amount(
        MessageId::DevelopLensCorners,
        &mut settings.vignetting_amount,
        profile.vignetting.is_some(),
    );
    let toggle = Toggle::new(
        &mut settings.corrects_fringes,
        localization.text(MessageId::DevelopLensRemoveFringes),
    )
    .row();
    ui.add_enabled(profile.fringes.is_some(), toggle)
        .on_disabled_hover_text(missing);
}

impl LumenarkApp {
    /// Render the settings for the lens.
    pub(crate) fn ui_lens(&mut self, ui: &mut egui::Ui) {
        let Some(session) = &mut self.session else {
            return;
        };
        let localization = self.localization.clone();
        let is_known = match self.lens_panel.ui(ui, session, &localization) {
            None => return,
            Some(Change::Settings(lens)) => match session.set_lens(lens) {
                Ok(()) => true,
                Err(e) => {
                    self.show_service_error(MessageId::DevelopErrorLensCorrection, &e);
                    return;
                }
            },
            Some(Change::Embedded) => session.use_embedded_lens(),
            Some(Change::Profile(lens, focal_length, aperture)) => {
                session.set_lens_profile(lens.as_deref(), focal_length, aperture)
            }
            Some(Change::Import) => {
                self.import_lens_profiles(ui.ctx());
                return;
            }
        };
        if is_known {
            self.mark_edits_dirty();
        } else {
            self.show_message(
                MessageId::DevelopStatusLensProfileUnusable,
                &MessageArgs::new(),
            );
        }
    }

    /// Check chosen files away from the UI thread.
    fn import_lens_profiles(&mut self, ctx: &egui::Context) {
        for path in choose_files(&self.localization) {
            self.lens_panel.importing += 1;
            let work = move || CheckedLensProfiles::read(path);
            self.tasks.run(ctx, work, |result| {
                TaskResult::LensProfilesChecked(result.map(Box::new))
            });
        }
    }

    /// Publish a file after its background validation has finished.
    pub(crate) fn finish_lens_profile_check(
        &mut self,
        result: Result<Box<CheckedLensProfiles>, TaskError>,
    ) {
        self.lens_panel.importing = self.lens_panel.importing.saturating_sub(1);
        let checked = match result {
            Ok(checked) => checked,
            Err(e) => {
                return self.show_task_error(MessageId::DevelopErrorLensProfilesImport, e.as_ref());
            }
        };
        match self.lens_panel.library.add(*checked) {
            Ok(report) => {
                self.lens_panel.searched = None;
                self.lens_panel.results.clear();
                if let Some(session) = &mut self.session {
                    session.refresh_lens_detection();
                }
                if let Some(session) = &mut self.compare_session {
                    session.refresh_lens_detection();
                }
                if let Some(session) = self.second_window.latest.session_mut() {
                    session.refresh_lens_detection();
                }
                let (id, args) = lens_import_message(&report);
                self.show_message(id, &args.as_args());
            }
            Err(e) => self.show_service_error(MessageId::DevelopErrorLensProfilesImport, &e),
        }
    }
}

fn choose_files(localization: &Localizer) -> Vec<PathBuf> {
    rfd::FileDialog::new()
        .add_filter(
            localization.text(MessageId::DevelopLensFileFilter),
            &["xml", "gz"],
        )
        .pick_files()
        .unwrap_or_default()
}

/// The complete import status of a lens-profile report, with owned arguments
/// so the status renders again after a language change. `renamed-shape` is a
/// stable select key of how many raw old/new name pairs the message shows (at
/// most three, then the numeric count of the rest), so no renamed list is
/// flattened into an English string. Raw names stay verbatim.
fn lens_import_message(report: &LensProfileImportReport) -> (MessageId, OwnedMessageArgs) {
    if report.already_present {
        return (
            MessageId::DevelopStatusLensProfileAlreadyImported,
            OwnedMessageArgs::default(),
        );
    }
    let shown = report.renamed.len().min(3);
    let renamed_shape = match shown {
        0 => "none",
        1 => "one",
        2 => "two",
        3 if report.renamed.len() > shown => "more",
        _ => "three",
    };
    let pair = |index: usize| report.renamed.get(index);
    let args = MessageArgs::new()
        .with("added", report.added)
        .with("renamed-shape", renamed_shape)
        .with("old-1", pair(0).map_or("", |(old, _)| old.as_str()))
        .with("new-1", pair(0).map_or("", |(_, new)| new.as_str()))
        .with("old-2", pair(1).map_or("", |(old, _)| old.as_str()))
        .with("new-2", pair(1).map_or("", |(_, new)| new.as_str()))
        .with("old-3", pair(2).map_or("", |(old, _)| old.as_str()))
        .with("new-3", pair(2).map_or("", |(_, new)| new.as_str()))
        .with("more", report.renamed.len() - shown)
        .to_owned();
    (MessageId::DevelopStatusLensProfilesImported, args)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::develop::edit_presets::tests_support::synthetic_localizer;
    use crate::localization::{StatusMessage, TECHNICAL_DETAILS};

    fn make_report(
        added: usize,
        renamed: &[(&str, &str)],
        already_present: bool,
    ) -> LensProfileImportReport {
        LensProfileImportReport {
            added,
            renamed: renamed
                .iter()
                .map(|(old, new)| (old.to_string(), new.to_string()))
                .collect(),
            already_present,
        }
    }

    fn import_text(report: &LensProfileImportReport) -> String {
        let localization = Localizer::bootstrap();
        let (id, args) = lens_import_message(report);
        localization.format(id, &args.as_args())
    }

    #[test]
    fn exact_english_for_every_import_report_shape() {
        assert_eq!(
            import_text(&make_report(0, &[], true)),
            "This lens profile file is already imported"
        );
        assert_eq!(
            import_text(&make_report(1, &[], false)),
            "Imported 1 lens profile entry"
        );
        assert_eq!(
            import_text(&make_report(2, &[], false)),
            "Imported 2 lens profile entries"
        );
        assert_eq!(
            import_text(&make_report(0, &[], false)),
            "Imported 0 lens profile entries"
        );
        assert_eq!(
            import_text(&make_report(2, &[("Lens", "Lens 2")], false)),
            "Imported 2 lens profile entries; renamed “Lens” → “Lens 2”"
        );
        assert_eq!(
            import_text(&make_report(1, &[("A", "B"), ("C", "D")], false)),
            "Imported 1 lens profile entry; renamed “A” → “B”, “C” → “D”"
        );
        assert_eq!(
            import_text(&make_report(
                3,
                &[("A", "B"), ("C", "D"), ("E", "F")],
                false
            )),
            "Imported 3 lens profile entries; renamed “A” → “B”, “C” → “D”, “E” → “F”"
        );
        assert_eq!(
            import_text(&make_report(
                4,
                &[("A", "B"), ("C", "D"), ("E", "F"), ("G", "H")],
                false
            )),
            "Imported 4 lens profile entries; renamed “A” → “B”, “C” → “D”, “E” → “F”, and 1 more"
        );
        assert_eq!(
            import_text(&make_report(
                5,
                &[("A", "B"), ("C", "D"), ("E", "F"), ("G", "H"), ("I", "J")],
                false
            )),
            "Imported 5 lens profile entries; renamed “A” → “B”, “C” → “D”, “E” → “F”, and 2 more"
        );
    }

    #[test]
    fn the_import_report_rerenders_reordered_with_raw_names_verbatim() {
        let synthetic = synthetic_localizer();
        let report = make_report(2, &[("Lens", "Lens 2"), ("Alt", "Alt 2")], false);
        let (id, args) = lens_import_message(&report);
        // The synthetic fixture reorders the arguments; the raw names stay.
        assert_eq!(
            synthetic.format(id, &args.as_args()),
            "L2|two|Lens>Lens 2|Alt>Alt 2|>|M0"
        );
        // The already-imported shape has no arguments and falls back to English.
        let (id, args) = lens_import_message(&make_report(0, &[], true));
        assert_eq!(
            synthetic.format(id, &args.as_args()),
            "This lens profile file is already imported"
        );
    }

    #[test]
    fn the_import_status_keeps_its_source_for_a_language_change() {
        let english = Localizer::bootstrap();
        let synthetic = synthetic_localizer();
        let report = make_report(1, &[("Lens", "Lens 2")], false);
        let (id, args) = lens_import_message(&report);
        let mut status = StatusMessage::localized(&english, id, &args.as_args(), false);
        assert_eq!(
            status.text(),
            "Imported 1 lens profile entry; renamed “Lens” → “Lens 2”"
        );
        status.reload(&synthetic);
        assert_eq!(status.text(), "L1|one|Lens>Lens 2|>|>|M0");
        // The raw names stay verbatim in both catalogs.
        assert!(status.text().contains("Lens 2"));
    }

    #[test]
    fn exact_english_for_the_search_count_shapes() {
        let localization = Localizer::bootstrap();
        let count = |found_kind: &str, count: usize, shown: usize| {
            let args = MessageArgs::new()
                .with("found-kind", found_kind)
                .with("count", count)
                .with("shown", shown);
            localization.format(MessageId::DevelopLensSearchCount, &args)
        };
        assert_eq!(count("none", 0, 0), "No lens found");
        assert_eq!(count("some", 1, 0), "1 found");
        assert_eq!(count("some", 200, 0), "200 found");
        assert_eq!(count("capped", 350, MAX_RESULTS), "200 of 350 shown");
    }

    #[test]
    fn exact_english_for_the_lens_choice_names() {
        let localization = Localizer::bootstrap();
        let name = |source: &str, name: &str| {
            let args = MessageArgs::new().with("source", source).with("name", name);
            localization.format(MessageId::DevelopLensChoiceName, &args)
        };
        assert_eq!(name("lensfun", "24-70 2.8"), "24-70 2.8");
        assert_eq!(name("imported", "My Lens"), "My Lens (imported)");
    }

    #[test]
    fn exact_english_for_the_not_found_shapes() {
        let localization = Localizer::bootstrap();
        let text = |stored: Option<&str>| {
            let args = MessageArgs::new()
                .with(
                    "stored-kind",
                    if stored.is_some() { "known" } else { "unknown" },
                )
                .with("lens", stored.unwrap_or(""));
            localization.format(MessageId::DevelopLensNotFound, &args)
        };
        assert_eq!(text(Some("Old Lens")), "Not found for sure: Old Lens");
        assert_eq!(
            text(None),
            "The photo does not contain the name of the lens."
        );
        let args = MessageArgs::new().with("name", "New Lens");
        assert_eq!(
            localization.format(MessageId::DevelopLensFound, &args),
            "Found: New Lens"
        );
    }

    #[test]
    fn exact_english_for_the_amount_missing_hints() {
        let localization = Localizer::bootstrap();
        let hint = |profile_kind: &str| {
            let args = MessageArgs::new().with("profile-kind", profile_kind);
            localization.format(MessageId::DevelopLensAmountMissingHint, &args)
        };
        assert_eq!(
            hint("embedded"),
            "The photo does not contain this, or not in a known form"
        );
        assert_eq!(hint("database"), "Not measured for this lens");
    }

    #[test]
    fn exact_english_for_the_continued_literal_texts() {
        let localization = Localizer::bootstrap();
        assert_eq!(
            localization.text(MessageId::DevelopLensCorrect),
            "Correct the lens"
        );
        assert_eq!(
            localization.text(MessageId::DevelopLensCorrectHint),
            "Turn off to compare. The settings are kept."
        );
        assert_eq!(
            localization.text(MessageId::DevelopLensProfileTitle),
            "Profile"
        );
        assert_eq!(
            localization.text(MessageId::DevelopLensManualTitle),
            "Manual"
        );
        assert_eq!(localization.text(MessageId::DevelopLensReset), "Reset");
        assert_eq!(
            localization.text(MessageId::DevelopLensFringesTitle),
            "Fringes at bright edges"
        );
        assert_eq!(
            localization.text(MessageId::DevelopLensZoomHint),
            "Zoom to 100% to judge it."
        );
        assert_eq!(
            localization.text(MessageId::DevelopLensAppliesHint),
            "Applies to the whole photo, before all layers."
        );
        assert_eq!(
            localization.text(MessageId::DevelopLensDistortion),
            "Distortion"
        );
        assert_eq!(localization.text(MessageId::DevelopLensCorners), "Corners");
        assert_eq!(
            localization.text(MessageId::DevelopLensRedCyan),
            "Red / Cyan"
        );
        assert_eq!(
            localization.text(MessageId::DevelopLensBlueYellow),
            "Blue / Yellow"
        );
        assert_eq!(localization.text(MessageId::DevelopLensPurple), "Purple");
        assert_eq!(localization.text(MessageId::DevelopLensGreen), "Green");
        assert_eq!(
            localization.text(MessageId::DevelopLensUseProfile),
            "Use lens profile"
        );
        assert_eq!(
            localization.text(MessageId::DevelopLensUseProfileHint),
            "From Lensfun, an imported XML profile, or the photo itself"
        );
        assert_eq!(
            localization.text(MessageId::DevelopLensChoose),
            "Choose lens…"
        );
        assert_eq!(
            localization.text(MessageId::DevelopLensImportHint),
            "Import Lensfun XML or XML.GZ lens profiles"
        );
        assert_eq!(
            localization.text(MessageId::DevelopLensSourceDatabase),
            "Database"
        );
        assert_eq!(
            localization.text(MessageId::DevelopLensSourceDatabaseHint),
            "From Lensfun, or from a profile that you imported"
        );
        assert_eq!(
            localization.text(MessageId::DevelopLensSourceEmbedded),
            "From the photo"
        );
        assert_eq!(
            localization.text(MessageId::DevelopLensSourceEmbeddedHint),
            "Stored in the photo by the camera"
        );
        assert_eq!(
            localization.text(MessageId::DevelopLensPhotoContainsProfile),
            "The photo contains a profile."
        );
        assert_eq!(
            localization.text(MessageId::DevelopLensFinishedPhotoHint),
            "Many cameras correct finished photos already. Check straight lines first."
        );
        assert_eq!(
            localization.text(MessageId::DevelopLensSearchHint),
            "Search, for example: 24-70 2.8"
        );
        assert_eq!(
            localization.text(MessageId::DevelopLensFocalLengthHint),
            "Focal length"
        );
        assert_eq!(
            localization.text(MessageId::DevelopLensApertureHint),
            "Aperture. Needed to correct dark corners"
        );
        assert_eq!(
            localization.text(MessageId::DevelopLensRemoveFringes),
            "Remove color fringes"
        );
        assert_eq!(
            localization.text(MessageId::DevelopStatusLensProfileUnusable),
            "This lens profile cannot be used for this photo"
        );
        assert_eq!(
            localization.text(MessageId::DevelopLensFileFilter),
            "Lensfun XML profiles"
        );
        let args = MessageArgs::new().with(TECHNICAL_DETAILS, "disk failure");
        assert_eq!(
            localization.format(MessageId::DevelopErrorLensCorrection, &args),
            "This lens correction cannot be used: disk failure"
        );
        assert_eq!(
            localization.format(MessageId::DevelopErrorLensProfilesImport, &args),
            "Failed to import lens profiles: disk failure"
        );
    }

    #[test]
    fn the_select_texts_rerender_in_the_synthetic_catalog() {
        let synthetic = synthetic_localizer();
        let args = MessageArgs::new()
            .with("found-kind", "capped")
            .with("count", 350_usize)
            .with("shown", MAX_RESULTS);
        assert_eq!(
            synthetic.format(MessageId::DevelopLensSearchCount, &args),
            "F=200/350"
        );
        let args = MessageArgs::new()
            .with("source", "imported")
            .with("name", "My Lens");
        assert_eq!(
            synthetic.format(MessageId::DevelopLensChoiceName, &args),
            "I:My Lens"
        );
        let args = MessageArgs::new()
            .with("stored-kind", "known")
            .with("lens", "Old Lens");
        assert_eq!(
            synthetic.format(MessageId::DevelopLensNotFound, &args),
            "NF:Old Lens"
        );
        // Missing messages fall back to the exact English source.
        assert_eq!(
            synthetic.text(MessageId::DevelopLensZoomHint),
            "Zoom to 100% to judge it."
        );
    }
}
