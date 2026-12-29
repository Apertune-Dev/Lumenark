//! The settings page for pens of drawing tablets, with a field to try them.

use eframe::egui::{self, Color32, Event, PointerButton, Pos2, Sense, Slider, vec2};
use lumenark_pen::{PenButton, PenDevice};
use lumenark_services::{PenSettings, PressureUse};

use crate::app::LumenarkApp;
use crate::localization::{Localizer, MessageArgs, MessageId};
use crate::pen;
use crate::settings::window::{next_title, title};
use crate::toggle::ToggleUi;

const TRY_HEIGHT: f32 = 120.0;
/// Radius of the brush in the field to try the pen.
const TRY_RADIUS: f32 = 12.0;
/// Older dots disappear.
const MOST_DOTS: usize = 3000;

/// What was drawn to try the pen. It is not a part of any photo.
#[derive(Clone, Default)]
pub(crate) struct PenTrial {
    dots: Vec<Dot>,
    /// The smoothed end of the current line, with the factors for size and strength.
    end: Option<(Pos2, [f32; 2])>,
    /// How hard the pen was pressed last.
    pressure: Option<f32>,
}

/// One round spot, seen from the corner of the field.
#[derive(Clone, Copy)]
struct Dot {
    center: egui::Vec2,
    radius: f32,
    strength: f32,
}

/// The display label of a pressure choice, mapped to a message at the app
/// boundary through its stable key. The services crate keeps only its neutral
/// English `name()`.
fn pressure_use_label(localization: &Localizer, chosen: PressureUse) -> String {
    let args = MessageArgs::new().with("use", chosen.key());
    localization.format(MessageId::PenPressureUse, &args)
}

/// Let the user choose what pressing harder changes.
pub(crate) fn ui_pressure_use(
    ui: &mut egui::Ui,
    chosen: &mut PressureUse,
    localization: &Localizer,
) {
    egui::ComboBox::from_id_salt("pen_pressure_use")
        .selected_text(pressure_use_label(localization, *chosen))
        .show_ui(ui, |ui| {
            for choice in PressureUse::ALL {
                ui.selectable_value(chosen, choice, pressure_use_label(localization, choice));
            }
        })
        .response
        .on_hover_text(localization.text(MessageId::PenPressureUseHint));
}

fn percent(value: &mut f32) -> Slider<'_> {
    let show = |value: f64, _| format!("{:.0} %", value * 100.0);
    let read = |text: &str| {
        let number = text.trim().trim_end_matches('%').trim().parse::<f64>();
        number.ok().map(|value| value / 100.0)
    };
    Slider::new(value, 0.0..=1.0)
        .custom_formatter(show)
        .custom_parser(read)
}

impl LumenarkApp {
    pub(crate) fn ui_pen_page(&mut self, ui: &mut egui::Ui) {
        let localization = self.localization.clone();
        title(ui, &localization.text(MessageId::PenSettingsBrushTitle));
        let settings = &mut self.settings.pen;
        egui::Grid::new("pen_settings")
            .num_columns(2)
            .spacing([16.0, 6.0])
            .show(ui, |ui| {
                ui.label(localization.text(MessageId::PenSettingsPressureChanges));
                ui_pressure_use(ui, &mut settings.pressure, &localization);
                ui.end_row();

                let uses = settings.pressure;
                ui.label(localization.text(MessageId::PenSettingsFeel));
                ui.horizontal(|ui| {
                    ui.add_enabled_ui(uses != PressureUse::Nothing, |ui| {
                        ui.weak(localization.text(MessageId::PenSettingsFeelSoft));
                        ui.add(Slider::new(&mut settings.firmness, -1.0..=1.0).show_value(false))
                            .on_hover_text(localization.text(MessageId::PenSettingsFeelHint))
                            .double_clicked()
                            .then(|| settings.firmness = 0.0);
                        ui.weak(localization.text(MessageId::PenSettingsFeelFirm));
                    });
                });
                ui.end_row();

                ui.label(localization.text(MessageId::PenSettingsSmallestSize));
                let slider = percent(&mut settings.smallest_size);
                ui.add_enabled(uses.changes_size(), slider)
                    .on_hover_text(localization.text(MessageId::PenSettingsSmallestSizeHint))
                    .on_disabled_hover_text(
                        localization.text(MessageId::PenSettingsSmallestSizeDisabled),
                    );
                ui.end_row();

                ui.label(localization.text(MessageId::PenSettingsSmallestStrength));
                let slider = percent(&mut settings.smallest_strength);
                ui.add_enabled(uses.changes_strength(), slider)
                    .on_hover_text(localization.text(MessageId::PenSettingsSmallestStrengthHint))
                    .on_disabled_hover_text(
                        localization.text(MessageId::PenSettingsSmallestStrengthDisabled),
                    );
                ui.end_row();

                ui.label(localization.text(MessageId::PenSettingsSmoothStrokes));
                ui.add(percent(&mut settings.smoothing))
                    .on_hover_text(localization.text(MessageId::PenSettingsSmoothStrokesHint));
                ui.end_row();
            });

        next_title(ui, &localization.text(MessageId::PenSettingsTryTitle));
        self.pen_trial.ui(ui, &self.settings.pen, &localization);

        next_title(
            ui,
            &localization.text(MessageId::PenSettingsSecondWindowTitle),
        );
        self.ui_second_window_settings(ui);

        next_title(ui, &localization.text(MessageId::PenSettingsTouchTitle));
        let fingers_move = &mut self.settings.second_window.fingers_move;
        ui.toggle(
            fingers_move,
            localization.text(MessageId::PenSettingsFingersMove),
        )
        .on_hover_text(localization.text(MessageId::PenSettingsFingersMoveHint));

        next_title(
            ui,
            &localization.text(MessageId::PenSettingsFoundTabletsTitle),
        );
        self.ui_found_tablets(ui);

        next_title(
            ui,
            &localization.text(MessageId::PenSettingsTabletKeysTitle),
        );
        self.ui_tablet_keys(ui);
    }

    /// Show the pens and tablets that the desktop reports, and the current pen state.
    fn ui_found_tablets(&mut self, ui: &mut egui::Ui) {
        let localization = self.localization.clone();
        let devices = pen::devices(ui.ctx());
        let state = pen::pen_state(ui.ctx());

        if devices.is_empty() {
            ui.weak(no_tablets_help(&localization));
        } else {
            egui::Grid::new("found_tablets")
                .num_columns(2)
                .spacing([16.0, 4.0])
                .show(ui, |ui| {
                    for device in &devices {
                        // The device name the desktop reports stays raw.
                        ui.label(&device.name);
                        let args = MessageArgs::new().with("capabilities", capability_key(device));
                        ui.weak(localization.format(MessageId::PenDeviceCapabilities, &args));
                        ui.end_row();
                    }
                });
        }

        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.label(localization.text(MessageId::PenNowLabel));
            if !state.is_near {
                ui.weak(localization.text(MessageId::PenNowAway));
            } else {
                let end = if state.is_eraser {
                    MessageId::PenNowEraser
                } else {
                    MessageId::PenNowTip
                };
                ui.label(localization.text(end));
                if !state.buttons.is_empty() {
                    ui.weak(pen_buttons_text(&localization, &state.buttons));
                }
            }
        });
    }
}

/// The stable key of the reported capability set, in the fixed order
/// pressure, tilt, eraser, for [`MessageId::PenDeviceCapabilities`].
fn capability_key(device: &PenDevice) -> &'static str {
    match (device.has_pressure, device.has_tilt, device.is_eraser) {
        (false, false, false) => "none",
        (true, false, false) => "pressure",
        (false, true, false) => "tilt",
        (false, false, true) => "eraser",
        (true, true, false) => "pressure-tilt",
        (true, false, true) => "pressure-eraser",
        (false, true, true) => "tilt-eraser",
        (true, true, true) => "pressure-tilt-eraser",
    }
}

/// The display name of a pen button, mapped to a message at the app boundary
/// through its stable key. The pen crate keeps only its neutral English
/// `name()`.
fn pen_button_name(localization: &Localizer, button: PenButton) -> String {
    let args = MessageArgs::new().with("button", button.key());
    localization.format(MessageId::PenButtonName, &args)
}

/// The held pen buttons as one complete message, so Rust never joins
/// translated fragments. There are at most three buttons.
fn pen_buttons_text(localization: &Localizer, buttons: &[PenButton]) -> String {
    let names: Vec<String> = buttons
        .iter()
        .map(|button| pen_button_name(localization, *button))
        .collect();
    match names.as_slice() {
        [first] => {
            let args = MessageArgs::new().with("first", first.as_str());
            localization.format(MessageId::PenNowButtonsOne, &args)
        }
        [first, second] => {
            let args = MessageArgs::new()
                .with("first", first.as_str())
                .with("second", second.as_str());
            localization.format(MessageId::PenNowButtonsTwo, &args)
        }
        [first, second, third, ..] => {
            let args = MessageArgs::new()
                .with("first", first.as_str())
                .with("second", second.as_str())
                .with("third", third.as_str());
            localization.format(MessageId::PenNowButtonsThree, &args)
        }
        [] => String::new(),
    }
}

impl PenTrial {
    fn ui(&mut self, ui: &mut egui::Ui, settings: &PenSettings, localization: &Localizer) {
        let size = vec2(ui.available_width(), TRY_HEIGHT);
        let (rect, response) = ui.allocate_exact_size(size, Sense::click_and_drag());
        let visuals = ui.visuals();
        let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
        painter.rect_filled(rect, 4.0, visuals.extreme_bg_color);
        let is_own_press =
            response.is_pointer_button_down_on() || response.clicked() || response.drag_stopped();
        if is_own_press {
            for (event, pressure) in pen::events_with_pressure(ui.ctx()) {
                self.add(&event, pressure, settings, rect.min);
            }
        } else {
            self.end = None;
        }
        // The strongest part of the lines is on top, as in masks.
        let mut dots: Vec<&Dot> = self.dots.iter().collect();
        dots.sort_by(|a, b| a.strength.total_cmp(&b.strength));
        for dot in dots {
            let ink = visuals.strong_text_color();
            let color = visuals.extreme_bg_color.lerp_to_gamma(ink, dot.strength);
            painter.circle_filled(rect.min + dot.center, dot.radius, color);
        }
        if self.dots.is_empty() {
            let place = rect.center();
            let font = egui::TextStyle::Body.resolve(ui.style());
            let color: Color32 = visuals.weak_text_color();
            let text = localization.text(MessageId::PenTrialDrawHere);
            painter.text(place, egui::Align2::CENTER_CENTER, text, font, color);
        }
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            if ui
                .add_enabled(
                    !self.dots.is_empty(),
                    egui::Button::new(localization.text(MessageId::PenTrialClear)),
                )
                .clicked()
            {
                *self = Self::default();
            }
            match self.pressure {
                Some(pressure) => {
                    // Pre-format the number in Rust to preserve the legacy
                    // display exactly, without locale grouping.
                    let percent = format!("{:.0}", pressure * 100.0);
                    let args = MessageArgs::new().with("percent", percent.as_str());
                    ui.label(localization.format(MessageId::PenTrialPressure, &args))
                }
                None if self.dots.is_empty() => ui.label(""),
                None => ui.label(localization.text(MessageId::PenTrialNoPressure)),
            };
        });
        if !self.dots.is_empty() && self.pressure.is_none() {
            ui.weak(no_pressure_help(localization));
        }
    }

    fn add(&mut self, event: &Event, pressure: Option<f32>, settings: &PenSettings, corner: Pos2) {
        let (pos, is_start) = match event {
            Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed: true,
                ..
            } => (*pos, true),
            Event::PointerMoved(pos) if self.end.is_some() => (*pos, false),
            Event::PointerButton {
                button: PointerButton::Primary,
                pressed: false,
                ..
            } => {
                self.end = None;
                return;
            }
            _ => return,
        };
        if is_start {
            self.pressure = pressure.filter(|p| *p != pen::NO_PRESSURE);
        } else if self.pressure.is_some() {
            self.pressure = pressure.or(self.pressure);
        }
        let factors = self.pressure.map(|p| settings.factors(p));
        let factors = factors.unwrap_or_default();
        let factors = [factors.size, factors.strength].map(|factor| factor.unwrap_or(1.0));
        let last = self.end.filter(|_| !is_start);
        let (start, old_factors) = last.unwrap_or((pos, factors));
        let mut end = pos;
        if self.pressure.is_some() {
            let [x, y] = settings.smooth(start.into(), pos.into());
            end = Pos2::new(x, y);
        }
        self.end = Some((end, factors));
        // Close dots look like a line.
        let count = start.distance(end).ceil().clamp(1.0, 500.0) as u16;
        self.dots.extend((1..=count).map(|i| {
            let part = f32::from(i) / f32::from(count);
            let [size, strength] = [0, 1].map(|k| egui::lerp(old_factors[k]..=factors[k], part));
            Dot {
                center: start.lerp(end, part) - corner,
                radius: (TRY_RADIUS * size).max(0.5),
                strength,
            }
        }));
        let too_many = self.dots.len().saturating_sub(MOST_DOTS);
        self.dots.drain(..too_many);
    }
}

/// The stable platform key for the help messages that depend on the system.
fn help_platform() -> &'static str {
    if cfg!(windows) {
        "windows"
    } else if cfg!(target_os = "macos") {
        "macos"
    } else {
        "other"
    }
}

/// Likely reasons why a pen paints like a mouse.
fn no_pressure_help(localization: &Localizer) -> String {
    let args = MessageArgs::new().with("platform", help_platform());
    localization.format(MessageId::PenNoPressureHelp, &args)
}

/// Likely reasons why no tablets are found.
fn no_tablets_help(localization: &Localizer) -> String {
    let args = MessageArgs::new().with("platform", help_platform());
    localization.format(MessageId::PenNoTabletsHelp, &args)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press(x: f32, pressed: bool) -> Event {
        Event::PointerButton {
            pos: Pos2::new(x, 0.0),
            button: PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        }
    }

    #[test]
    fn test_trial_shows_the_settings() {
        let settings = PenSettings {
            pressure: PressureUse::Size,
            smoothing: 0.0,
            ..PenSettings::default()
        };
        let mut trial = PenTrial::default();
        let mut add = |event: &Event, pressure| {
            trial.add(event, pressure, &settings, Pos2::ZERO);
        };
        let moved = |x| Event::PointerMoved(Pos2::new(x, 0.0));
        add(&moved(0.0), Some(0.0));
        add(&press(10.0, true), Some(0.0));
        add(&moved(20.0), Some(1.0));
        add(&press(20.0, false), None);
        add(&moved(40.0), Some(0.0));
        assert_eq!(trial.dots.len(), 11);
        assert!((trial.dots[0].radius - TRY_RADIUS * 0.2).abs() < 1e-4);
        assert_eq!(trial.dots[10].radius, TRY_RADIUS);
        let is_even = |pair: &[Dot]| (0.0..1.0).contains(&(pair[1].radius - pair[0].radius));
        assert!(trial.dots.windows(2).all(is_even));
        assert_eq!(trial.pressure, Some(1.0));

        // A mouse paints with the full size.
        trial.add(&press(0.0, true), None, &settings, Pos2::ZERO);
        assert_eq!(trial.dots[11].radius, TRY_RADIUS);
        assert_eq!(trial.pressure, None);
    }

    #[test]
    fn exact_english_for_the_pressure_and_settings_labels() {
        let localization = Localizer::bootstrap();
        let text = |id: MessageId| localization.text(id);

        // Pressure choices map through the stable key at the app boundary,
        // and the English catalog matches the services crate's neutral name.
        for (choice, expected) in [
            (PressureUse::Nothing, "Nothing"),
            (PressureUse::Size, "Size"),
            (PressureUse::Strength, "Strength"),
            (PressureUse::Both, "Size and strength"),
        ] {
            assert_eq!(
                pressure_use_label(&localization, choice),
                expected,
                "{choice:?}"
            );
            assert_eq!(pressure_use_label(&localization, choice), choice.name());
        }
        assert_eq!(
            text(MessageId::PenPressureUseHint),
            "What pressing the pen harder changes. Finished strokes stay as they are."
        );

        for (id, expected) in [
            (MessageId::PenSettingsBrushTitle, "Brush"),
            (MessageId::PenSettingsPressureChanges, "Pressure changes"),
            (MessageId::PenSettingsFeel, "Feel"),
            (MessageId::PenSettingsFeelSoft, "Soft"),
            (MessageId::PenSettingsFeelFirm, "Firm"),
            (
                MessageId::PenSettingsFeelHint,
                "How hard you have to press. Double-click for the middle.",
            ),
            (MessageId::PenSettingsSmallestSize, "Smallest size"),
            (
                MessageId::PenSettingsSmallestSizeHint,
                "Size of the brush with very light pressure",
            ),
            (
                MessageId::PenSettingsSmallestSizeDisabled,
                "Pressure does not change the size",
            ),
            (MessageId::PenSettingsSmallestStrength, "Smallest strength"),
            (
                MessageId::PenSettingsSmallestStrengthHint,
                "Strength of the brush with very light pressure",
            ),
            (
                MessageId::PenSettingsSmallestStrengthDisabled,
                "Pressure does not change the strength",
            ),
            (MessageId::PenSettingsSmoothStrokes, "Smooth strokes"),
            (
                MessageId::PenSettingsSmoothStrokesHint,
                "Evens out a shaking hand. The line follows the pen later.",
            ),
            (MessageId::PenSettingsTryTitle, "Try the pen"),
            (MessageId::PenSettingsSecondWindowTitle, "Second window"),
            (MessageId::PenSettingsTouchTitle, "Touch"),
            (
                MessageId::PenSettingsFingersMove,
                "Fingers move and zoom the photo",
            ),
            (
                MessageId::PenSettingsFingersMoveHint,
                "Otherwise, they paint. The palm is ignored while a pen is used.",
            ),
            (MessageId::PenSettingsFoundTabletsTitle, "Found tablets"),
            (
                MessageId::PenSettingsTabletKeysTitle,
                "Keys and dial of the tablet",
            ),
            (MessageId::PenTrialDrawHere, "Draw here. No photo changes."),
            (MessageId::PenTrialClear, "Clear"),
            (MessageId::PenTrialNoPressure, "No pressure found"),
        ] {
            assert_eq!(text(id), expected, "{id:?}");
        }
        let args = MessageArgs::new().with("percent", "45");
        assert_eq!(
            localization.format(MessageId::PenTrialPressure, &args),
            "Pressure 45 %"
        );
    }

    #[test]
    fn exact_english_for_the_found_tablets_messages() {
        let localization = Localizer::bootstrap();
        let text = |id: MessageId| localization.text(id);

        for (id, expected) in [
            (MessageId::PenNowLabel, "Pen now:"),
            (MessageId::PenNowAway, "away"),
            (MessageId::PenNowTip, "tip"),
            (MessageId::PenNowEraser, "eraser"),
        ] {
            assert_eq!(text(id), expected, "{id:?}");
        }

        // Every capability set, in the fixed order pressure, tilt, eraser.
        let device = |has_pressure, has_tilt, is_eraser| PenDevice {
            name: String::new(),
            has_pressure,
            has_tilt,
            is_eraser,
        };
        for (device, expected) in [
            (device(false, false, false), "no capabilities reported"),
            (device(true, false, false), "pressure"),
            (device(false, true, false), "tilt"),
            (device(false, false, true), "eraser"),
            (device(true, true, false), "pressure, tilt"),
            (device(true, false, true), "pressure, eraser"),
            (device(false, true, true), "tilt, eraser"),
            (device(true, true, true), "pressure, tilt, eraser"),
        ] {
            let args = MessageArgs::new().with("capabilities", capability_key(&device));
            assert_eq!(
                localization.format(MessageId::PenDeviceCapabilities, &args),
                expected,
                "{expected}"
            );
        }

        // Pen-button names map at the app boundary and match the pen crate's
        // neutral name(); the held buttons render as complete messages.
        for (button, expected) in [
            (PenButton::Tip, "Tip"),
            (PenButton::Lower, "Lower button"),
            (PenButton::Upper, "Upper button"),
        ] {
            assert_eq!(
                pen_button_name(&localization, button),
                expected,
                "{button:?}"
            );
            assert_eq!(pen_button_name(&localization, button), button.name());
        }
        assert_eq!(pen_buttons_text(&localization, &[PenButton::Tip]), "(Tip)");
        assert_eq!(
            pen_buttons_text(&localization, &[PenButton::Tip, PenButton::Lower]),
            "(Tip, Lower button)"
        );
        assert_eq!(
            pen_buttons_text(
                &localization,
                &[PenButton::Lower, PenButton::Upper, PenButton::Tip]
            ),
            "(Lower button, Upper button, Tip)"
        );
    }

    #[test]
    fn exact_english_for_the_platform_help_messages() {
        let localization = Localizer::bootstrap();
        let arg = |id: MessageId, value: &str| {
            let args = MessageArgs::new().with("platform", value);
            localization.format(id, &args)
        };

        // The platform help messages keep the exact previous English for
        // every platform key, whichever platform this test runs on.
        for (platform, expected) in [
            (
                "windows",
                "This was a mouse, or a pen without pressure. For a pen, turn on \"Windows Ink\" in the settings of the tablet driver.",
            ),
            (
                "macos",
                "On macOS, Lumenark cannot read the pressure of pens yet.",
            ),
            (
                "other",
                "This was a mouse, or a pen without pressure. Lumenark reads the pressure on Wayland, not on X11 yet. If the desktop shows no tablet in its settings, the driver may present the pen as a mouse.",
            ),
        ] {
            assert_eq!(
                arg(MessageId::PenNoPressureHelp, platform),
                expected,
                "{platform}"
            );
        }
        for (platform, expected) in [
            (
                "windows",
                "No tablets found. Pens work like a mouse on Windows; pressure needs \"Windows Ink\" in the tablet driver.",
            ),
            (
                "macos",
                "No tablets found. On macOS, Lumenark cannot read pens yet; they work like a mouse.",
            ),
            (
                "other",
                "No tablets found. On Wayland, the desktop must support the tablet protocol. On X11, pens work like a mouse. If the desktop shows no tablet in its settings, the driver may present the pen as a mouse.",
            ),
        ] {
            assert_eq!(
                arg(MessageId::PenNoTabletsHelp, platform),
                expected,
                "{platform}"
            );
        }
    }
}
