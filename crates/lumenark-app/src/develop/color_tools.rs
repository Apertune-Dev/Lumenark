//! Controls for the color mixer and color grading.

use eframe::egui::{self, Color32, Mesh, Pos2, Sense, Shape, Stroke, Vec2, vec2};
use lumenark_core::{BlackWhite, ColorGrading, ColorMixer, MixerColor, STRENGTH_RANGE, ToneTint};
use lumenark_image::hue_color;

use crate::develop::adjustments_panel::{
    color_percentage, color_slider, percentage_localized, strength_localized,
};
use crate::develop::mask_tools::CanvasTool;
use crate::localization::{Localizer, MessageArgs, MessageId};
use crate::toggle::ToggleUi;

const SWATCH: f32 = 20.0;
/// Largest diameter of a color wheel, in points.
const LARGEST_WHEEL: f32 = 110.0;
const WHEEL_SPACING: f32 = 6.0;
/// Triangles around a color wheel.
const SEGMENTS: u32 = 72;

/// The stable select key of a mixer color for the app messages, so the color
/// labels, the accessibility text, and the picked-color status are localized.
/// This is a stable identifier, not display text. Shared with the editor.
pub(crate) fn mixer_color_key(color: MixerColor) -> &'static str {
    match color {
        MixerColor::Red => "red",
        MixerColor::Orange => "orange",
        MixerColor::Yellow => "yellow",
        MixerColor::Green => "green",
        MixerColor::Aqua => "aqua",
        MixerColor::Blue => "blue",
        MixerColor::Purple => "purple",
        MixerColor::Magenta => "magenta",
    }
}

/// The stable select key of a black-and-white filter for the app messages,
/// derived from its core name. An unknown name maps to `other`, whose branch
/// shows the raw name verbatim instead of mislabeling it as a known filter.
fn bw_filter_key(name: &str) -> &'static str {
    match name {
        "None" => "none",
        "Yellow" => "yellow",
        "Orange" => "orange",
        "Red" => "red",
        "Green" => "green",
        "Blue" => "blue",
        _ => "other",
    }
}

/// The localized name of a mixer color.
fn mixer_color_name(localization: &Localizer, color: MixerColor) -> String {
    localization.format(
        MessageId::DevelopMixerColorName,
        &MessageArgs::new().with("color", mixer_color_key(color)),
    )
}

/// What is chosen in these controls. It is not part of the edits.
pub struct ColorTools {
    pub mixer_color: MixerColor,
    tone: Tone,
}

impl Default for ColorTools {
    fn default() -> Self {
        Self {
            mixer_color: MixerColor::Red,
            tone: Tone::Shadows,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tone {
    Shadows,
    Midtones,
    Highlights,
}

impl Tone {
    const ALL: [Self; 3] = [Self::Shadows, Self::Midtones, Self::Highlights];

    /// The stable select key of the tone for the app messages. This is a stable
    /// identifier, not display text.
    fn key(self) -> &'static str {
        match self {
            Self::Shadows => "shadows",
            Self::Midtones => "midtones",
            Self::Highlights => "highlights",
        }
    }

    fn tint(self, grading: &mut ColorGrading) -> &mut ToneTint {
        match self {
            Self::Shadows => &mut grading.shadows,
            Self::Midtones => &mut grading.midtones,
            Self::Highlights => &mut grading.highlights,
        }
    }
}

impl ColorTools {
    /// Show the color mixer. Returns whether it changed.
    pub fn mixer(
        &mut self,
        ui: &mut egui::Ui,
        localization: &Localizer,
        mixer: &mut ColorMixer,
        tool: &mut CanvasTool,
    ) -> bool {
        ui.horizontal(|ui| {
            let count = MixerColor::ALL.len() as f32;
            let free = ui.available_width() - count * SWATCH;
            ui.spacing_mut().item_spacing.x = (free / (count - 1.0)).clamp(2.0, 12.0);
            for color in MixerColor::ALL {
                let is_edited = mixer.get(color) != Default::default();
                if swatch(
                    ui,
                    localization,
                    color,
                    color == self.mixer_color,
                    is_edited,
                )
                .clicked()
                {
                    self.mixer_color = color;
                }
            }
        });
        ui.horizontal(|ui| {
            ui.strong(mixer_color_name(localization, self.mixer_color));
            let is_picking = *tool == CanvasTool::PickMixerColor;
            if ui
                .selectable_label(
                    is_picking,
                    localization.text(MessageId::DevelopPickFromPhoto),
                )
                .on_hover_text(localization.text(MessageId::DevelopMixerPickHint))
                .clicked()
            {
                *tool = if is_picking {
                    CanvasTool::None
                } else {
                    CanvasTool::PickMixerColor
                };
            }
        });

        let [before, after] = self.mixer_color.neighbors();
        let color = swatch_color(self.mixer_color);
        let change = mixer.get_mut(self.mixer_color);
        let hue = ui.scope(|ui| {
            color_percentage(
                ui,
                localization,
                &localization.text(MessageId::DevelopMixerHue),
                &mut change.hue,
                &[swatch_color(before), color, swatch_color(after)],
            )
        });
        // The neighboring colors are stable select keys, so the whole hint is
        // one complete message and never assembled from fragments.
        let hint_args = MessageArgs::new()
            .with("before", mixer_color_key(before))
            .with("after", mixer_color_key(after));
        hue.response
            .on_hover_text(localization.format(MessageId::DevelopMixerHueHint, &hint_args));
        hue.inner
            | color_percentage(
                ui,
                localization,
                &localization.text(MessageId::DevelopMixerSaturation),
                &mut change.saturation,
                &[GREY, color],
            )
            | color_percentage(
                ui,
                localization,
                &localization.text(MessageId::DevelopMixerLuminance),
                &mut change.luminance,
                &brightness_colors(color),
            )
    }

    /// Show the color wheels. Returns whether something changed.
    pub fn grading(
        &mut self,
        ui: &mut egui::Ui,
        localization: &Localizer,
        grading: &mut ColorGrading,
    ) -> bool {
        let mut changed = false;
        let count = Tone::ALL.len() as f32;
        let width = (ui.available_width() - WHEEL_SPACING * (count - 1.0)) / count;
        let size = Vec2::splat(width.min(LARGEST_WHEEL));
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = WHEEL_SPACING;
            for tone in Tone::ALL {
                ui.vertical(|ui| {
                    ui.set_width(size.x);
                    ui.vertical_centered(|ui| {
                        let is_selected = tone == self.tone;
                        let tone_name = localization.format(
                            MessageId::DevelopToneName,
                            &MessageArgs::new().with("tone", tone.key()),
                        );
                        let label = ui
                            .selectable_label(is_selected, tone_name)
                            .on_hover_text(localization.text(MessageId::DevelopGradingWheelHint));
                        if label.clicked() {
                            self.tone = tone;
                        }
                        let response = wheel(ui, tone.tint(grading), size, is_selected);
                        if response.changed() {
                            self.tone = tone;
                            changed = true;
                        }
                    });
                });
            }
        });
        ui.add_space(4.0);

        let tint = self.tone.tint(grading);
        // The "°" suffix is a raw unit.
        changed |= color_slider(
            ui,
            localization,
            &localization.text(MessageId::DevelopGradingHue),
            &mut tint.hue,
            (0.0..=360.0, 0.0),
            |value| format!("{value:.0}°"),
            &hue_colors(),
        );
        changed |= color_slider(
            ui,
            localization,
            &localization.text(MessageId::DevelopGradingSaturation),
            &mut tint.saturation,
            (STRENGTH_RANGE, 0.0),
            |value| format!("{value:.0}"),
            &saturation_colors(tint.hue),
        );
        changed |= percentage_localized(
            ui,
            localization,
            MessageId::DevelopGradingLuminance,
            &MessageArgs::new(),
            &mut tint.luminance,
        );

        ui.separator();
        let is_neutral = grading.is_neutral();
        let default = ColorGrading::default();
        ui.add_enabled_ui(!is_neutral, |ui| {
            changed |= strength_localized(
                ui,
                localization,
                MessageId::DevelopGradingBlending,
                &MessageArgs::new(),
                &mut grading.blending,
                default.blending,
            );
            changed |= percentage_localized(
                ui,
                localization,
                MessageId::DevelopGradingBalance,
                &MessageArgs::new(),
                &mut grading.balance,
            );
        })
        .response
        .on_hover_text(localization.text(MessageId::DevelopGradingHint));
        changed
    }
}

/// Show the settings for black and white. Returns whether they changed.
pub fn black_white(ui: &mut egui::Ui, localization: &Localizer, values: &mut BlackWhite) -> bool {
    let mut changed = false;
    changed |= ui
        .toggle(
            &mut values.enabled,
            localization.text(MessageId::DevelopBwRemoveColor),
        )
        .on_hover_text(localization.text(MessageId::DevelopBwRemoveColorHint))
        .changed();
    if values.enabled {
        ui.horizontal(|ui| {
            ui.label(localization.text(MessageId::DevelopBwFilter));
            // A custom (edited) filter shows the localized "Custom"; a known
            // filter shows its localized name; an unknown future filter shows
            // its raw name through the `other` branch, never mislabeled.
            let selected = match values.filter_name() {
                Some(name) => {
                    let args = MessageArgs::new()
                        .with("filter", bw_filter_key(name))
                        .with("name", name);
                    localization.format(MessageId::DevelopBwFilterName, &args)
                }
                None => localization.text(MessageId::DevelopBwFilterCustom),
            };
            egui::ComboBox::from_id_salt("black and white filter")
                .width(76.0)
                .selected_text(selected)
                .show_ui(ui, |ui| {
                    for (index, filter) in BlackWhite::FILTERS.iter().enumerate() {
                        let name = filter.0;
                        let args = MessageArgs::new()
                            .with("filter", bw_filter_key(name))
                            .with("name", name);
                        let label = localization.format(MessageId::DevelopBwFilterName, &args);
                        let is_current = values.filter_name() == Some(name);
                        if ui.selectable_label(is_current, label).clicked() {
                            values.set_filter(index);
                            changed = true;
                        }
                    }
                })
                .response
                .on_hover_text(localization.text(MessageId::DevelopBwFilterHint));
        });
    }
    if values.enabled {
        for color in MixerColor::ALL {
            changed |= color_percentage(
                ui,
                localization,
                &mixer_color_name(localization, color),
                values.get_mut(color),
                &brightness_colors(swatch_color(color)),
            );
        }
    }
    changed
}

/// A button to choose a color. A dot marks changed ones.
fn swatch(
    ui: &mut egui::Ui,
    localization: &Localizer,
    color: MixerColor,
    is_selected: bool,
    is_edited: bool,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(SWATCH, SWATCH + 6.0), Sense::click());
    let name = mixer_color_name(localization, color);
    response.widget_info(|| {
        let enabled = ui.is_enabled();
        egui::WidgetInfo::selected(egui::Role::Button, enabled, is_selected, name.as_str())
    });
    let visuals = ui.visuals();
    let center = rect.center_top() + vec2(0.0, SWATCH / 2.0);
    let painter = ui.painter();
    painter.circle_filled(center, SWATCH / 2.0 - 3.0, swatch_color(color));
    if is_selected || response.hovered() || response.has_focus() {
        let line = if is_selected {
            visuals.strong_text_color()
        } else {
            visuals.weak_text_color()
        };
        painter.circle_stroke(center, SWATCH / 2.0 - 1.0, Stroke::new(1.5_f32, line));
    }
    if is_edited {
        let dot = rect.center_bottom() - vec2(0.0, 2.0);
        painter.circle_filled(dot, 2.0, visuals.text_color());
    }
    response.on_hover_text(name)
}

fn swatch_color(color: MixerColor) -> Color32 {
    match color {
        MixerColor::Red => Color32::from_rgb(229, 60, 60),
        MixerColor::Orange => Color32::from_rgb(240, 136, 50),
        MixerColor::Yellow => Color32::from_rgb(232, 208, 55),
        MixerColor::Green => Color32::from_rgb(70, 178, 75),
        MixerColor::Aqua => Color32::from_rgb(50, 198, 202),
        MixerColor::Blue => Color32::from_rgb(65, 115, 235),
        MixerColor::Purple => Color32::from_rgb(140, 90, 225),
        MixerColor::Magenta => Color32::from_rgb(218, 80, 195),
    }
}

/// Neither of the directions of a slider.
const GREY: Color32 = Color32::from_gray(140);
/// Parts of a bar that shows all hues.
const HUE_STEPS: usize = 12;
/// From cooler to warmer.
pub(super) fn temperature_colors() -> [Color32; 3] {
    [
        swatch_color(MixerColor::Blue),
        GREY,
        Color32::from_rgb(240, 172, 45),
    ]
}

/// From greener to more magenta.
pub(super) fn tint_colors() -> [Color32; 3] {
    let [green, magenta] = [MixerColor::Green, MixerColor::Magenta].map(swatch_color);
    [green, GREY, magenta]
}

/// From grey to strong colors. The upper half has all hues, so that it does not look like a change
/// towards one of them.
pub(super) fn all_saturation_colors() -> [Color32; 2 * HUE_STEPS + 1] {
    std::array::from_fn(|index| {
        let place = index as f32 / (2 * HUE_STEPS) as f32;
        let hue = 360.0 * (2.0 * place - 1.0).max(0.0);
        tint_color(hue, place * place)
    })
}

/// From grey to the strongest color of a hue.
fn saturation_colors(hue: f32) -> [Color32; 3] {
    [0.0, 0.5, 1.0].map(|strength| tint_color(hue, strength))
}

/// All hues of a color wheel.
fn hue_colors() -> [Color32; HUE_STEPS + 1] {
    std::array::from_fn(|index| tint_color(index as f32 * 360.0 / HUE_STEPS as f32, 1.0))
}

/// From a dark to a light version of a color.
fn brightness_colors(color: Color32) -> [Color32; 3] {
    let towards = |end| color.lerp_to_gamma(end, 0.7);
    [towards(Color32::BLACK), color, towards(Color32::WHITE)]
}

/// A color wheel: the direction is the hue, and the distance from the center the saturation.
fn wheel(ui: &mut egui::Ui, tint: &mut ToneTint, size: Vec2, is_selected: bool) -> egui::Response {
    let (rect, mut response) = ui.allocate_exact_size(size, Sense::click_and_drag());
    let radius = rect.width() / 2.0 - 4.0;
    let center = rect.center();
    if response.double_clicked() {
        (tint.hue, tint.saturation) = (0.0, 0.0);
        response.mark_changed();
    } else if (response.clicked() || response.dragged_by(egui::PointerButton::Primary))
        && let Some(pointer) = response.interact_pointer_pos()
    {
        [tint.hue, tint.saturation] = wheel_value((pointer - center) / radius);
        response.mark_changed();
    }

    let painter = ui.painter_at(rect);
    painter.add(wheel_mesh(center, radius));
    let visuals = ui.visuals();
    let border = if is_selected {
        Stroke::new(2.0_f32, visuals.selection.bg_fill)
    } else {
        Stroke::new(1.0_f32, visuals.widgets.noninteractive.bg_stroke.color)
    };
    painter.circle_stroke(center, radius, border);
    let dot = center + wheel_position(tint) * radius;
    let color = tint_color(tint.hue, tint.saturation / 100.0);
    painter.circle(dot, 5.0, color, Stroke::new(3.0_f32, Color32::BLACK));
    painter.circle_stroke(dot, 5.0, Stroke::new(1.5_f32, Color32::WHITE));
    response
}

/// Hue and saturation at a position relative to the center, where the wheel has a radius of 1.
fn wheel_value(position: Vec2) -> [f32; 2] {
    let hue = (-position.y).atan2(position.x).to_degrees();
    let saturation = (position.length() * 100.0).round();
    [
        hue.rem_euclid(360.0).round(),
        saturation.min(*STRENGTH_RANGE.end()),
    ]
}

/// The reverse of [`wheel_value`].
fn wheel_position(tint: &ToneTint) -> Vec2 {
    let (sine, cosine) = tint.hue.to_radians().sin_cos();
    vec2(cosine, -sine) * tint.saturation / 100.0
}

fn tint_color(hue: f32, strength: f32) -> Color32 {
    let [red, green, blue] = hue_color(hue, strength);
    Color32::from_rgb(red, green, blue)
}

/// The colors of a wheel.
pub(super) fn wheel_mesh(center: Pos2, radius: f32) -> Shape {
    let mut mesh = Mesh::default();
    mesh.colored_vertex(center, tint_color(0.0, 0.0));
    for index in 0..SEGMENTS {
        let hue = index as f32 * 360.0 / SEGMENTS as f32;
        let edge = ToneTint {
            hue,
            saturation: 100.0,
            luminance: 0.0,
        };
        let position = center + wheel_position(&edge) * radius;
        mesh.colored_vertex(position, tint_color(hue, 1.0));
        mesh.add_triangle(0, index + 1, (index + 1) % SEGMENTS + 1);
    }
    Shape::mesh(mesh)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_wheel_position_and_value() {
        for (hue, saturation) in [(0.0, 50.0), (90.0, 100.0), (195.0, 40.0), (300.0, 10.0)] {
            let tint = ToneTint {
                hue,
                saturation,
                luminance: 0.0,
            };
            assert_eq!(wheel_value(wheel_position(&tint)), [hue, saturation]);
        }
        // Outside the wheel. The hue still follows the pointer.
        assert_eq!(wheel_value(vec2(0.0, -7.0)), [90.0, 100.0]);
    }

    #[test]
    fn test_bars_show_the_color_of_each_direction() {
        let channels = |color: Color32| [color.r(), color.g(), color.b()].map(i32::from);
        let [cool, _, warm] = temperature_colors().map(channels);
        assert!(cool[2] > cool[0] && warm[0] > warm[2]);
        let [green, _, magenta] = tint_colors().map(channels);
        assert!(green[1] > green[0].max(green[2]));
        assert!(magenta[1] < magenta[0].min(magenta[2]));

        let spread = |color: Color32| {
            let [red, green, blue] = channels(color);
            red.max(green).max(blue) - red.min(green).min(blue)
        };
        let colors = all_saturation_colors();
        assert!(spread(colors[0]) < 5);
        assert!(
            colors[HUE_STEPS + 6..]
                .iter()
                .all(|color| spread(*color) > 60)
        );
        for color in MixerColor::ALL {
            let [dark, _, light] = brightness_colors(swatch_color(color)).map(channels);
            assert!((0..3).all(|index| dark[index] < light[index]), "{color:?}");
        }
    }

    #[test]
    fn every_mixer_color_keeps_its_exact_english_name() {
        let localization = Localizer::bootstrap();
        for color in MixerColor::ALL {
            let args = MessageArgs::new().with("color", mixer_color_key(color));
            let text = localization.format(MessageId::DevelopMixerColorName, &args);
            // Byte-identical to the previous MixerColor::name() labels, and the
            // select key is stable regardless of the display text.
            assert_eq!(text, color.name(), "{color:?}");
        }
        assert_eq!(mixer_color_key(MixerColor::Red), "red");
        assert_eq!(mixer_color_key(MixerColor::Magenta), "magenta");
    }

    #[test]
    fn mixer_hue_hint_is_one_complete_message() {
        let localization = Localizer::bootstrap();
        // Red's neighbors are Magenta (before) and Orange (after); English
        // lowercases the color names inside this hint.
        let args = MessageArgs::new()
            .with("before", mixer_color_key(MixerColor::Magenta))
            .with("after", mixer_color_key(MixerColor::Orange));
        assert_eq!(
            localization.format(MessageId::DevelopMixerHueHint, &args),
            "Left: more magenta. Right: more orange."
        );
    }

    #[test]
    fn grading_tones_keep_exact_english_names() {
        let localization = Localizer::bootstrap();
        for (tone, expected) in [
            (Tone::Shadows, "Shadows"),
            (Tone::Midtones, "Midtones"),
            (Tone::Highlights, "Highlights"),
        ] {
            let args = MessageArgs::new().with("tone", tone.key());
            assert_eq!(
                localization.format(MessageId::DevelopToneName, &args),
                expected
            );
        }
    }

    #[test]
    fn black_white_filter_keys_never_mislabel() {
        let localization = Localizer::bootstrap();
        for name in ["None", "Yellow", "Orange", "Red", "Green", "Blue"] {
            let args = MessageArgs::new()
                .with("filter", bw_filter_key(name))
                .with("name", name);
            // Each built-in filter keeps its exact English name.
            assert_eq!(
                localization.format(MessageId::DevelopBwFilterName, &args),
                name
            );
        }
        // An unknown future filter shows its raw name, never a known filter.
        assert_eq!(bw_filter_key("Sepia"), "other");
        let args = MessageArgs::new()
            .with("filter", bw_filter_key("Sepia"))
            .with("name", "Sepia");
        assert_eq!(
            localization.format(MessageId::DevelopBwFilterName, &args),
            "Sepia"
        );
        assert_eq!(
            localization.text(MessageId::DevelopBwFilterCustom),
            "Custom"
        );
    }
}
