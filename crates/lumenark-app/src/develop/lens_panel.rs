//! Settings for correcting the lens.

use std::path::PathBuf;

use eframe::egui;
use lumenark_core::{Defringe, LensCorrection, LensProfile, ManualLens};
use lumenark_services::{
    CheckedLensProfiles, ImageSession, LensChoice, LensProfileImportReport, LensProfileLibrary,
};

use crate::app::LumenarkApp;
use crate::develop::adjustments_panel::{percentage, slider, strength};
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
fn title_with_reset(ui: &mut egui::Ui, text: &str) -> bool {
    ui.horizontal(|ui| {
        ui.strong(text);
        let layout = egui::Layout::right_to_left(egui::Align::Center);
        ui.with_layout(layout, |ui| ui.small_button("Reset").clicked())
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

    fn ui(&mut self, ui: &mut egui::Ui, session: &ImageSession) -> Option<Change> {
        let lens = &session.graph().lens;
        let mut settings = lens.clone();
        ui.toggle(&mut settings.is_enabled, "Correct the lens")
            .on_hover_text("Turn off to compare. The settings are kept.");
        ui.add_space(4.0);

        let mut change = None;
        ui.add_enabled_ui(lens.is_enabled, |ui| {
            ui.strong("Profile");
            change = self.ui_profile(ui, session);
            if let Some(profile) = &lens.profile {
                profile_amounts(ui, profile, &mut settings);
            }
            ui.add_space(8.0);
            if title_with_reset(ui, "Manual") {
                settings.manual = ManualLens::default();
            }
            let manual = &mut settings.manual;
            percentage(ui, "Distortion", &mut manual.distortion);
            percentage(ui, "Corners", &mut manual.corners);
            percentage(ui, "Red / Cyan", &mut manual.red_cyan);
            percentage(ui, "Blue / Yellow", &mut manual.blue_yellow);
            ui.add_space(8.0);
            if title_with_reset(ui, "Fringes at bright edges") {
                settings.defringe = Defringe::default();
            }
            let defringe = &mut settings.defringe;
            strength(ui, "Purple", &mut defringe.purple, 0.0);
            strength(ui, "Green", &mut defringe.green, 0.0);
            ui.weak("Zoom to 100% to judge it.");
        });
        ui.add_space(4.0);
        ui.weak("Applies to the whole photo, before all layers.");
        change.or_else(|| (settings != *lens).then_some(Change::Settings(settings)))
    }

    /// Choose the lens.
    fn ui_profile(&mut self, ui: &mut egui::Ui, session: &ImageSession) -> Option<Change> {
        let profile = session.graph().lens.profile.as_ref();
        let detected = session.detected_lens();
        let embedded = session.embedded_lens();
        let mut change = None;

        let mut is_used = profile.is_some();
        ui.horizontal_wrapped(|ui| {
            let toggle = ui
                .toggle(&mut is_used, "Use lens profile")
                .on_hover_text("From Lensfun, an imported XML profile, or the photo itself");
            if toggle.changed() {
                match detected {
                    _ if !is_used => change = Some(Change::Profile(None, None, None)),
                    Some(lens) => change = Some(Change::Profile(Some(lens.into()), None, None)),
                    None if embedded.is_some() => change = Some(Change::Embedded),
                    None => self.is_choosing = true,
                }
            }
            if ui
                .selectable_label(self.is_choosing, "Choose lens…")
                .clicked()
            {
                self.is_choosing = !self.is_choosing;
            }
            if ui
                .button("Import…")
                .on_hover_text("Import Lensfun XML or XML.GZ lens profiles")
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
                let hint = "From Lensfun, or from a profile that you imported";
                let database = ui.selectable_label(!profile.is_embedded, "Database");
                if database.on_hover_text(hint).clicked() && profile.is_embedded {
                    change = Some(Change::Profile(Some(lens.into()), None, None));
                }
                let hint = "Stored in the photo by the camera";
                let photo = ui.selectable_label(profile.is_embedded, "From the photo");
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
                ui.weak("Stored in the photo by the camera");
            }
            (Some(profile), _) => {
                ui.label(&profile.lens);
                if let Some(values) = shot_values(ui, profile) {
                    let [focal_length, aperture] = values;
                    change = Some(Change::Profile(
                        Some(profile.lens.clone()),
                        focal_length,
                        aperture,
                    ));
                }
            }
            (None, Some(lens)) => {
                ui.weak(format!("Found: {lens}"));
            }
            (None, None) if embedded.is_some() => {
                ui.weak("The photo contains a profile.");
            }
            (None, None) => {
                let stored = session.shot().lens.as_deref();
                ui.weak(match stored {
                    Some(lens) => format!("Not found for sure: {lens}"),
                    None => "The photo does not contain the name of the lens.".to_string(),
                });
            }
        }
        if profile.is_none() && !session.image_ref().format.is_raw() {
            ui.weak("Many cameras correct finished photos already. Check straight lines first.");
        }
        if self.is_choosing
            && let Some(lens) = self.ui_list(ui, session)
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
    fn ui_list(&mut self, ui: &mut egui::Ui, session: &ImageSession) -> Option<String> {
        ui.add(
            egui::TextEdit::singleline(&mut self.query)
                .hint_text("Search, for example: 24-70 2.8")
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
                    let label = if lens.imported {
                        format!("{} (imported)", lens.name)
                    } else {
                        lens.name.clone()
                    };
                    let button = egui::Button::selectable(false, label).truncate();
                    if ui.add(button).on_hover_text(lens.name.as_str()).clicked() {
                        chosen = Some(lens.name.clone());
                    }
                }
            });
        ui.weak(match count {
            0 => "No lens found".to_string(),
            1..=MAX_RESULTS => format!("{count} found"),
            _ => format!("{MAX_RESULTS} of {count} shown"),
        });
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
fn shot_values(ui: &mut egui::Ui, profile: &LensProfile) -> Option<[Option<f32>; 2]> {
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
            let is_changed = ui.add(focal).on_hover_text("Focal length").changed();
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
            let help = "Aperture. Needed to correct dark corners";
            ui.add(opening).on_hover_text(help).changed() | is_changed
        })
        .inner;
    let limited = aperture.clamp(*APERTURE_RANGE.start(), *APERTURE_RANGE.end());
    is_changed.then_some([Some(focal_length), (aperture > 0.0).then_some(limited)])
}

/// How much of the profile to use. Kinds that were not measured are greyed out.
fn profile_amounts(ui: &mut egui::Ui, profile: &LensProfile, settings: &mut LensCorrection) {
    let missing = if profile.is_embedded {
        "The photo does not contain this, or not in a known form"
    } else {
        "Not measured for this lens"
    };
    let mut amount = |name, value: &mut f32, is_known: bool| {
        let range = LensCorrection::AMOUNT_RANGE;
        ui.add_enabled_ui(is_known, |ui| {
            slider(ui, name, value, (range, 100.0), 1.0, |v| {
                format!("{v:.0} %")
            });
        })
        .response
        .on_disabled_hover_text(missing);
    };
    amount(
        "Distortion",
        &mut settings.distortion_amount,
        profile.distortion.is_some(),
    );
    amount(
        "Corners",
        &mut settings.vignetting_amount,
        profile.vignetting.is_some(),
    );
    let toggle = Toggle::new(&mut settings.corrects_fringes, "Remove color fringes");
    ui.add_enabled(profile.fringes.is_some(), toggle)
        .on_disabled_hover_text(missing);
}

impl LumenarkApp {
    /// Render the settings for the lens.
    pub(crate) fn ui_lens(&mut self, ui: &mut egui::Ui) {
        let Some(session) = &mut self.session else {
            return;
        };
        let is_known = match self.lens_panel.ui(ui, session) {
            None => return,
            Some(Change::Settings(lens)) => match session.set_lens(lens) {
                Ok(()) => true,
                Err(e) => {
                    self.show_error("This lens correction cannot be used", &e);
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
            self.show_status("This lens profile cannot be used for this photo");
        }
    }

    /// Check chosen files away from the UI thread.
    fn import_lens_profiles(&mut self, ctx: &egui::Context) {
        for path in choose_files() {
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
            Err(e) => return self.show_error("Failed to import lens profiles", &*e),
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
                self.show_status(import_status(&report));
            }
            Err(e) => self.show_error("Failed to import lens profiles", &e),
        }
    }
}

fn choose_files() -> Vec<PathBuf> {
    rfd::FileDialog::new()
        .add_filter("Lensfun XML profiles", &["xml", "gz"])
        .pick_files()
        .unwrap_or_default()
}

fn import_status(report: &LensProfileImportReport) -> String {
    if report.already_present {
        return "This lens profile file is already imported".to_string();
    }
    let noun = if report.added == 1 {
        "entry"
    } else {
        "entries"
    };
    let mut message = format!("Imported {} lens profile {noun}", report.added);
    if !report.renamed.is_empty() {
        let mut names: Vec<String> = report
            .renamed
            .iter()
            .take(3)
            .map(|(old, new)| format!("“{old}” → “{new}”"))
            .collect();
        if report.renamed.len() > names.len() {
            names.push(format!("and {} more", report.renamed.len() - names.len()));
        }
        message.push_str(&format!("; renamed {}", names.join(", ")));
    }
    message
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn import_status_reports_duplicates_and_renames() {
        assert_eq!(
            import_status(&LensProfileImportReport {
                already_present: true,
                ..LensProfileImportReport::default()
            }),
            "This lens profile file is already imported"
        );
        let status = import_status(&LensProfileImportReport {
            added: 2,
            renamed: vec![("Lens".into(), "Lens 2".into())],
            already_present: false,
        });
        assert!(status.contains("2 lens profile entries"));
        assert!(status.contains("“Lens” → “Lens 2”"));
    }
}
