//! The settings page for pens of drawing tablets, with a field to try them.

use eframe::egui::{self, Color32, Event, PointerButton, Pos2, Sense, Slider, vec2};
use lumenark_services::{PenSettings, PressureUse};

use crate::app::LumenarkApp;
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

/// Let the user choose what pressing harder changes.
pub(crate) fn ui_pressure_use(ui: &mut egui::Ui, chosen: &mut PressureUse) {
    egui::ComboBox::from_id_salt("pen_pressure_use")
        .selected_text(chosen.name())
        .show_ui(ui, |ui| {
            for choice in PressureUse::ALL {
                ui.selectable_value(chosen, choice, choice.name());
            }
        })
        .response
        .on_hover_text("What pressing the pen harder changes. Finished strokes stay as they are.");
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
        title(ui, "Brush");
        let settings = &mut self.settings.pen;
        egui::Grid::new("pen_settings")
            .num_columns(2)
            .spacing([16.0, 6.0])
            .show(ui, |ui| {
                ui.label("Pressure changes");
                ui_pressure_use(ui, &mut settings.pressure);
                ui.end_row();

                let uses = settings.pressure;
                ui.label("Feel");
                ui.horizontal(|ui| {
                    ui.add_enabled_ui(uses != PressureUse::Nothing, |ui| {
                        ui.weak("Soft");
                        ui.add(Slider::new(&mut settings.firmness, -1.0..=1.0).show_value(false))
                            .on_hover_text(
                                "How hard you have to press. Double-click for the middle.",
                            )
                            .double_clicked()
                            .then(|| settings.firmness = 0.0);
                        ui.weak("Firm");
                    });
                });
                ui.end_row();

                ui.label("Smallest size");
                let slider = percent(&mut settings.smallest_size);
                ui.add_enabled(uses.changes_size(), slider)
                    .on_hover_text("Size of the brush with very light pressure")
                    .on_disabled_hover_text("Pressure does not change the size");
                ui.end_row();

                ui.label("Smallest strength");
                let slider = percent(&mut settings.smallest_strength);
                ui.add_enabled(uses.changes_strength(), slider)
                    .on_hover_text("Strength of the brush with very light pressure")
                    .on_disabled_hover_text("Pressure does not change the strength");
                ui.end_row();

                ui.label("Smooth strokes");
                ui.add(percent(&mut settings.smoothing))
                    .on_hover_text("Evens out a shaking hand. The line follows the pen later.");
                ui.end_row();
            });

        next_title(ui, "Try the pen");
        self.pen_trial.ui(ui, &self.settings.pen);

        next_title(ui, "Second window");
        self.ui_second_window_settings(ui);

        next_title(ui, "Touch");
        let fingers_move = &mut self.settings.second_window.fingers_move;
        ui.toggle(fingers_move, "Fingers move and zoom the photo")
            .on_hover_text("Otherwise, they paint. The palm is ignored while a pen is used.");

        next_title(ui, "Found tablets");
        self.ui_found_tablets(ui);

        next_title(ui, "Keys and dial of the tablet");
        self.ui_tablet_keys(ui);
    }

    /// Show the pens and tablets that the desktop reports, and the current pen state.
    fn ui_found_tablets(&mut self, ui: &mut egui::Ui) {
        let devices = pen::devices(ui.ctx());
        let state = pen::pen_state(ui.ctx());

        if devices.is_empty() {
            ui.weak(no_tablets_help());
        } else {
            egui::Grid::new("found_tablets")
                .num_columns(2)
                .spacing([16.0, 4.0])
                .show(ui, |ui| {
                    for device in &devices {
                        ui.label(&device.name);
                        let mut capabilities = Vec::new();
                        if device.has_pressure {
                            capabilities.push("pressure");
                        }
                        if device.has_tilt {
                            capabilities.push("tilt");
                        }
                        if device.is_eraser {
                            capabilities.push("eraser");
                        }
                        if capabilities.is_empty() {
                            ui.weak("no capabilities reported");
                        } else {
                            ui.weak(capabilities.join(", "));
                        }
                        ui.end_row();
                    }
                });
        }

        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.label("Pen now:");
            if !state.is_near {
                ui.weak("away");
            } else {
                let end = if state.is_eraser { "eraser" } else { "tip" };
                ui.label(end);
                if !state.buttons.is_empty() {
                    let names: Vec<_> = state.buttons.iter().map(|b| b.name()).collect();
                    ui.weak(format!("({})", names.join(", ")));
                }
            }
        });
    }
}

impl PenTrial {
    fn ui(&mut self, ui: &mut egui::Ui, settings: &PenSettings) {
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
            let text = "Draw here. No photo changes.";
            painter.text(place, egui::Align2::CENTER_CENTER, text, font, color);
        }
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            if ui
                .add_enabled(!self.dots.is_empty(), egui::Button::new("Clear"))
                .clicked()
            {
                *self = Self::default();
            }
            match self.pressure {
                Some(pressure) => ui.label(format!("Pressure {:.0} %", pressure * 100.0)),
                None if self.dots.is_empty() => ui.label(""),
                None => ui.label("No pressure found"),
            };
        });
        if !self.dots.is_empty() && self.pressure.is_none() {
            ui.weak(no_pressure_help());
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

/// Likely reasons why a pen paints like a mouse.
fn no_pressure_help() -> &'static str {
    if cfg!(windows) {
        "This was a mouse, or a pen without pressure. For a pen, turn on \"Windows Ink\" in the \
         settings of the tablet driver."
    } else if cfg!(target_os = "macos") {
        "On macOS, Lumenark cannot read the pressure of pens yet."
    } else {
        "This was a mouse, or a pen without pressure. Lumenark reads the pressure on Wayland, not \
         on X11 yet. If the desktop shows no tablet in its settings, the driver may present the pen \
         as a mouse."
    }
}

/// Likely reasons why no tablets are found.
fn no_tablets_help() -> &'static str {
    if cfg!(windows) {
        "No tablets found. Pens work like a mouse on Windows; pressure needs \"Windows Ink\" in the \
         tablet driver."
    } else if cfg!(target_os = "macos") {
        "No tablets found. On macOS, Lumenark cannot read pens yet; they work like a mouse."
    } else {
        "No tablets found. On Wayland, the desktop must support the tablet protocol. On X11, pens \
         work like a mouse. If the desktop shows no tablet in its settings, the driver may present \
         the pen as a mouse."
    }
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
}
