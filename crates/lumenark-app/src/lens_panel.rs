//! Settings for correcting the lens.

use eframe::egui;
use lumenark_core::{Defringe, LensCorrection, LensProfile, ManualLens};
use lumenark_services::ImageSession;

use crate::adjustments_panel::{percentage, slider, strength};
use crate::app::LumenarkApp;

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
    results: Vec<&'static str>,
}

/// What the user wants to change.
enum Change {
    Settings(LensCorrection),
    /// Lens, focal length, and aperture.
    Profile(Option<String>, Option<f32>, Option<f32>),
    /// What the photo itself contains.
    Embedded,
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
    fn ui(&mut self, ui: &mut egui::Ui, session: &ImageSession) -> Option<Change> {
        let lens = &session.graph().lens;
        let mut settings = lens.clone();
        ui.checkbox(&mut settings.is_enabled, "Correct the lens")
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
            let checkbox = ui
                .checkbox(&mut is_used, "Use lens profile")
                .on_hover_text("From the Lensfun project, or stored in the photo by the camera");
            if checkbox.changed() {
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
        });

        // Both are only alternatives if the lens is in the database.
        if let (Some(profile), Some(lens), Some(_)) = (profile, detected, embedded) {
            ui.horizontal_wrapped(|ui| {
                let hint = "Measured by volunteers";
                let database = ui.selectable_label(!profile.is_embedded, "Lensfun");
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
            change = Some(Change::Profile(Some(lens.into()), focal_length, aperture));
        }
        change
    }

    /// Show the lenses that contain the query. Returns the one that the user chose.
    fn ui_list(&mut self, ui: &mut egui::Ui, session: &ImageSession) -> Option<&'static str> {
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
                    let button = egui::Button::selectable(false, *lens).truncate();
                    if ui.add(button).on_hover_text(*lens).clicked() {
                        chosen = Some(*lens);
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

    /// Forget what belongs to the previous photo.
    pub fn reset(&mut self) {
        *self = Self::default();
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
    let checkbox = egui::Checkbox::new(&mut settings.corrects_fringes, "Remove color fringes");
    ui.add_enabled(profile.fringes.is_some(), checkbox)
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
            Some(Change::Settings(lens)) => {
                session.set_lens(lens);
                true
            }
            Some(Change::Embedded) => session.use_embedded_lens(),
            Some(Change::Profile(lens, focal_length, aperture)) => {
                session.set_lens_profile(lens.as_deref(), focal_length, aperture)
            }
        };
        if is_known {
            self.mark_edits_dirty();
        } else {
            self.show_status("This lens is not in the database any more");
        }
    }
}
