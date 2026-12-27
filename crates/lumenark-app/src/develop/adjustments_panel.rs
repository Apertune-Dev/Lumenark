//! Controls for adjustments: sliders and the curve editor.

use std::ops::RangeInclusive;

use eframe::egui::{self, Color32, Pos2, Rect, Sense, Stroke, Vec2, pos2, vec2};
use lumenark_core::{
    ADJUSTMENT_RANGE, AdjustmentKind, Adjustments, ColorStrength, Grain, LayerId, Light,
    NoiseReduction, STRENGTH_RANGE, Sharpening, SkinSmoothing, ToneCurve, ToneCurves, Vignette,
    WhiteBalance,
};

use crate::develop::color_tools::{ColorTools, black_white};
use crate::develop::mask_tools::CanvasTool;

const LABEL_WIDTH: f32 = 76.0;
/// Largest side of the curve editor, in points.
const CURVE_SIZE: f32 = 180.0;
/// How close to a point of a curve a click selects it, in points.
const POINT_REACH: f32 = 10.0;

/// State of the controls that is not part of the edits.
#[derive(Default)]
pub struct AdjustmentTools {
    channel: Channel,
    /// Selected point of the shown curve.
    point: Option<usize>,
    /// The layer whose curve is shown. `None` for the background.
    layer: Option<LayerId>,
    pub color: ColorTools,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum Channel {
    #[default]
    Rgb,
    Red,
    Green,
    Blue,
}

impl Channel {
    const ALL: [Self; 4] = [Self::Rgb, Self::Red, Self::Green, Self::Blue];

    fn name(self) -> &'static str {
        match self {
            Self::Rgb => "RGB",
            Self::Red => "Red",
            Self::Green => "Green",
            Self::Blue => "Blue",
        }
    }

    fn curve(self, curves: &mut ToneCurves) -> &mut ToneCurve {
        match self {
            Self::Rgb => &mut curves.rgb,
            Self::Red => &mut curves.red,
            Self::Green => &mut curves.green,
            Self::Blue => &mut curves.blue,
        }
    }

    fn color(self, visuals: &egui::Visuals) -> Color32 {
        match self {
            Self::Rgb => visuals.strong_text_color(),
            Self::Red => Color32::from_rgb(225, 75, 75),
            Self::Green => Color32::from_rgb(70, 175, 85),
            Self::Blue => Color32::from_rgb(85, 135, 240),
        }
    }
}

impl AdjustmentTools {
    /// Show some adjustments of a layer, or of the background. They are reset to `start`. Returns
    /// whether they changed.
    pub fn ui(
        &mut self,
        ui: &mut egui::Ui,
        layer: Option<LayerId>,
        kinds: &[AdjustmentKind],
        (adjustments, start): (&mut Adjustments, &Adjustments),
        tool: &mut CanvasTool,
    ) -> bool {
        self.show_curve_of(layer);
        let mut changed = false;
        for kind in kinds.iter().copied() {
            let is_reset = section(ui, kind, |ui| {
                changed |= match kind {
                    AdjustmentKind::NoiseReduction => noise_reduction(
                        ui,
                        &mut adjustments.noise_reduction,
                        &start.noise_reduction,
                    ),
                    AdjustmentKind::Skin => skin(ui, &mut adjustments.skin),
                    AdjustmentKind::Sharpening => {
                        sharpening(ui, &mut adjustments.sharpening, &start.sharpening)
                    }
                    AdjustmentKind::WhiteBalance => {
                        let changed = white_balance(ui, &mut adjustments.white_balance);
                        let is_picking = *tool == CanvasTool::PickGrey;
                        if ui
                            .selectable_label(is_picking, "Pick gray")
                            .on_hover_text("Click on something in the photo that should be gray")
                            .clicked()
                        {
                            *tool = if is_picking {
                                CanvasTool::None
                            } else {
                                CanvasTool::PickGrey
                            };
                        }
                        changed
                    }
                    AdjustmentKind::Light => light(ui, &mut adjustments.light),
                    AdjustmentKind::Curves => self.curves(ui, &mut adjustments.curves),
                    AdjustmentKind::Mixer if adjustments.black_white.enabled => {
                        ui.weak("Not used in black and white");
                        false
                    }
                    AdjustmentKind::Mixer => self.color.mixer(ui, &mut adjustments.mixer, tool),
                    AdjustmentKind::BlackWhite => black_white(ui, &mut adjustments.black_white),
                    AdjustmentKind::Vignette => vignette(ui, &mut adjustments.vignette),
                    AdjustmentKind::Grain => grain(ui, &mut adjustments.grain),
                    AdjustmentKind::Grading => self.color.grading(ui, &mut adjustments.grading),
                    AdjustmentKind::Color => color(ui, &mut adjustments.color),
                };
            });
            if is_reset {
                adjustments.apply_selective(start, &[kind]);
                changed = true;
            }
        }
        changed
    }

    fn show_curve_of(&mut self, layer: Option<LayerId>) {
        if self.layer != layer {
            self.layer = layer;
            self.point = None;
        }
    }

    fn curves(&mut self, ui: &mut egui::Ui, curves: &mut ToneCurves) -> bool {
        ui.horizontal(|ui| {
            for channel in Channel::ALL {
                let is_edited = !channel.curve(curves).is_neutral();
                let name = channel.name();
                let label = if is_edited {
                    format!("{name} •")
                } else {
                    name.to_string()
                };
                if ui
                    .selectable_label(self.channel == channel, label)
                    .clicked()
                {
                    self.channel = channel;
                    self.point = None;
                }
            }
        });

        let curve = self.channel.curve(curves);
        let color = self.channel.color(ui.visuals());
        let mut changed = edit_curve(ui, curve, &mut self.point, color);

        ui.horizontal(|ui| {
            let selected = self.point.filter(|index| curve.can_remove(*index));
            let button = egui::Button::new("Remove point").small();
            if ui
                .add_enabled(selected.is_some(), button)
                .on_disabled_hover_text("Click the curve to add or select a point")
                .clicked()
                && let Some(index) = selected
            {
                curve.remove(index);
                self.point = None;
                changed = true;
            }
            if let Some([before, after]) = self.point.and_then(|index| curve.points().get(index)) {
                let percent = |value: &f32| (value * 100.0).round();
                ui.weak(format!("{} → {}", percent(before), percent(after)));
            }
        });
        changed
    }
}

/// A title that hides or shows `content`. Returns whether the user wants to reset it.
fn section(ui: &mut egui::Ui, kind: AdjustmentKind, content: impl FnOnce(&mut egui::Ui)) -> bool {
    let mut is_reset = false;
    let id = ui.make_persistent_id(kind);
    egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, true)
        .show_header(ui, |ui| {
            ui.strong(kind.name());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                is_reset = ui.small_button("Reset").clicked();
            });
        })
        .body_unindented(content);
    ui.add_space(4.0);
    is_reset
}

fn white_balance(ui: &mut egui::Ui, values: &mut WhiteBalance) -> bool {
    let mut changed = false;

    // Kelvin input with preset buttons.
    ui.horizontal(|ui| {
        let size = vec2(LABEL_WIDTH, ui.spacing().interact_size.y);
        let layout = egui::Layout::left_to_right(egui::Align::Center);
        ui.allocate_ui_with_layout(size, layout, |ui| {
            ui.set_min_width(LABEL_WIDTH);
            ui.label("Kelvin");
        });
        let mut kelvin = values.kelvin();
        let response = ui.add(
            egui::DragValue::new(&mut kelvin)
                .range(1000.0..=50000.0)
                .speed(50.0)
                .suffix(" K"),
        );
        if response.changed() {
            values.set_kelvin(kelvin);
            changed = true;
        }
    });

    // Preset buttons.
    ui.horizontal_wrapped(|ui| {
        ui.label("Presets:");
        for (index, (name, _, _)) in WhiteBalance::PRESETS.iter().enumerate() {
            if ui.small_button(*name).clicked() {
                values.apply_preset(index);
                changed = true;
            }
        }
    });

    changed
        | percentage(ui, "Temperature", &mut values.temperature)
        | percentage(ui, "Tint", &mut values.tint)
}

fn light(ui: &mut egui::Ui, values: &mut Light) -> bool {
    slider(
        ui,
        "Exposure",
        &mut values.exposure,
        (Light::EXPOSURE_RANGE, 0.0),
        0.05,
        |value| format!("{value:+.2}"),
    ) | percentage(ui, "Brightness", &mut values.brightness)
        | percentage(ui, "Contrast", &mut values.contrast)
        | percentage(ui, "Highlights", &mut values.highlights)
        | percentage(ui, "Shadows", &mut values.shadows)
        | percentage(ui, "Whites", &mut values.whites)
        | percentage(ui, "Blacks", &mut values.blacks)
}

fn color(ui: &mut egui::Ui, values: &mut ColorStrength) -> bool {
    percentage(ui, "Vibrance", &mut values.vibrance)
        | percentage(ui, "Saturation", &mut values.saturation)
}

fn sharpening(ui: &mut egui::Ui, values: &mut Sharpening, default: &Sharpening) -> bool {
    let mut changed = strength(ui, "Amount", &mut values.amount, default.amount);
    // The others have no effect without it.
    ui.add_enabled_ui(!values.is_neutral(), |ui| {
        let range = (Sharpening::RADIUS_RANGE, default.radius);
        changed |= slider(ui, "Radius", &mut values.radius, range, 0.1, |value| {
            format!("{value:.1} px")
        });
        changed |= strength(ui, "Threshold", &mut values.threshold, default.threshold);
    })
    .response
    .on_hover_text("Radius: size of the details. Threshold: leaves out noise and smooth areas.");
    changed
}

fn noise_reduction(
    ui: &mut egui::Ui,
    values: &mut NoiseReduction,
    default: &NoiseReduction,
) -> bool {
    let mut changed = strength(ui, "Luminance", &mut values.luminance, default.luminance);
    ui.add_enabled_ui(!values.is_neutral(), |ui| {
        changed |= strength(ui, "Keep detail", &mut values.detail, default.detail);
    });
    changed | strength(ui, "Color", &mut values.color, default.color)
}

fn skin(ui: &mut egui::Ui, values: &mut SkinSmoothing) -> bool {
    let default = SkinSmoothing::default();
    let response = ui.vertical(|ui| {
        let mut changed = strength(ui, "Smoothness", &mut values.amount, default.amount);
        changed |= strength(ui, "Even color", &mut values.color, default.color);
        ui.add_enabled_ui(!values.is_neutral(), |ui| {
            changed |= strength(ui, "Keep pores", &mut values.texture, default.texture);
            let sizes = (SkinSmoothing::SIZE_RANGE, default.size);
            let pixels = |value: f64| format!("{value:.0} px");
            changed |= slider(ui, "Size", &mut values.size, sizes, 1.0, pixels);
        });
        changed
    });
    response.response.on_hover_text(
        "For a layer that selects skin. Even color: weakens red areas. Size: of the largest \
         unevenness in the photo, about the width of a pimple.",
    );
    response.inner
}

fn vignette(ui: &mut egui::Ui, values: &mut Vignette) -> bool {
    let default = Vignette::default();
    let mut changed = percentage(ui, "Amount", &mut values.amount);
    ui.add_enabled_ui(!values.is_neutral(), |ui| {
        changed |= strength(ui, "Midpoint", &mut values.midpoint, default.midpoint);
        changed |= percentage(ui, "Roundness", &mut values.roundness);
        changed |= strength(ui, "Feather", &mut values.feather, default.feather);
    })
    .response
    .on_hover_text(
        "Midpoint: distance from the center. Roundness: left is a rectangle, right a circle. \
         Feather: how soft the edge is.",
    );
    changed
}

fn grain(ui: &mut egui::Ui, values: &mut Grain) -> bool {
    let default = Grain::default();
    let mut changed = strength(ui, "Amount", &mut values.amount, default.amount);
    ui.add_enabled_ui(!values.is_neutral(), |ui| {
        changed |= strength(ui, "Size", &mut values.size, default.size);
        changed |= strength(ui, "Roughness", &mut values.roughness, default.roughness);
    })
    .response
    .on_hover_text("Zoom to 100% to judge it. Small pictures show less of it.");
    changed
}

/// A slider for a value that cannot be negative.
pub fn strength(ui: &mut egui::Ui, name: &str, value: &mut f32, default: f32) -> bool {
    slider(ui, name, value, (STRENGTH_RANGE, default), 1.0, |value| {
        format!("{value:.0}")
    })
}

pub fn percentage(ui: &mut egui::Ui, name: &str, value: &mut f32) -> bool {
    slider(ui, name, value, (ADJUSTMENT_RANGE, 0.0), 1.0, |value| {
        if value == 0.0 {
            "0".to_string()
        } else {
            format!("{value:+.0}")
        }
    })
}

/// A slider with a range and the value that a double-click on its name restores. Returns whether it changed.
pub fn slider(
    ui: &mut egui::Ui,
    name: &str,
    value: &mut f32,
    (range, default): (RangeInclusive<f32>, f32),
    step: f64,
    format: impl Fn(f64) -> String,
) -> bool {
    ui.horizontal(|ui| {
        let size = vec2(LABEL_WIDTH, ui.spacing().interact_size.y);
        let layout = egui::Layout::left_to_right(egui::Align::Center);
        let label = ui
            .allocate_ui_with_layout(size, layout, |ui| {
                ui.set_min_width(LABEL_WIDTH);
                ui.add(egui::Label::new(name).sense(Sense::click()))
            })
            .inner
            .on_hover_text("Double-click to reset");
        // The slider rounds what it shows, even if the user does not touch it. That must not
        // change exact values, such as an angle that was calculated.
        let mut shown = *value;
        let slider = egui::Slider::new(&mut shown, range)
            .step_by(step)
            .custom_formatter(|value, _| format(value));
        ui.add(slider);
        let mut changed = f64::from((shown - *value).abs()) > step * 0.51;
        if changed {
            *value = shown;
        }
        if label.double_clicked() {
            *value = default;
            changed = true;
        }
        changed
    })
    .inner
}

/// Draw a curve and let the user add and move points. Returns whether it changed.
fn edit_curve(
    ui: &mut egui::Ui,
    curve: &mut ToneCurve,
    selected: &mut Option<usize>,
    color: Color32,
) -> bool {
    let side = ui.available_width().min(CURVE_SIZE);
    let (response, painter) = ui.allocate_painter(Vec2::splat(side), Sense::click_and_drag());
    // Leaves room for points at the border.
    let area = response.rect.shrink(6.0);
    let to_screen = |[x, y]: [f32; 2]| {
        pos2(
            area.left() + x * area.width(),
            area.bottom() - y * area.height(),
        )
    };
    let mut changed = false;

    // The pointer has moved already when a drag starts.
    let pressed = if response.drag_started_by(egui::PointerButton::Primary) {
        ui.input(|input| input.pointer.press_origin())
    } else {
        response
            .interact_pointer_pos()
            .filter(|_| response.clicked())
    };
    if let Some(pointer) = pressed {
        let distance = |point: &[f32; 2]| to_screen(*point).distance(pointer);
        let nearest = curve
            .points()
            .iter()
            .enumerate()
            .min_by(|(_, a), (_, b)| distance(a).total_cmp(&distance(b)));
        *selected = match nearest {
            Some((index, point)) if distance(point) <= POINT_REACH => Some(index),
            _ => {
                let added = curve.add(to_curve(area, pointer));
                changed |= added.is_some();
                added
            }
        };
    }
    if response.dragged_by(egui::PointerButton::Primary)
        && let (Some(index), Some(pointer)) = (*selected, response.interact_pointer_pos())
    {
        curve.move_point(index, to_curve(area, pointer));
        changed = true;
    }

    let visuals = ui.visuals();
    painter.rect_filled(area, 2.0, visuals.extreme_bg_color);
    let grid = Stroke::new(1.0_f32, visuals.widgets.noninteractive.bg_stroke.color);
    for quarter in 0..=4 {
        let at = quarter as f32 / 4.0;
        painter.line_segment([to_screen([at, 0.0]), to_screen([at, 1.0])], grid);
        painter.line_segment([to_screen([0.0, at]), to_screen([1.0, at])], grid);
    }
    painter.line_segment([to_screen([0.0, 0.0]), to_screen([1.0, 1.0])], grid);

    let samples = curve.samples(area.width() as usize + 1);
    let last = samples.len().saturating_sub(1).max(1) as f32;
    let line = samples
        .iter()
        .enumerate()
        .map(|(index, y)| to_screen([index as f32 / last, *y]))
        .collect();
    painter.line(line, Stroke::new(1.5_f32, color));
    for (index, point) in curve.points().iter().enumerate() {
        let center = to_screen(*point);
        if *selected == Some(index) {
            painter.circle_filled(center, 5.0, color);
        } else {
            painter.circle_filled(center, 4.0, visuals.extreme_bg_color);
        }
        painter.circle_stroke(center, 4.5, Stroke::new(1.5_f32, color));
    }
    changed
}

fn to_curve(area: Rect, position: Pos2) -> [f32; 2] {
    [
        ((position.x - area.left()) / area.width()).clamp(0.0, 1.0),
        ((area.bottom() - position.y) / area.height()).clamp(0.0, 1.0),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_showing_a_slider_keeps_the_exact_value() {
        let mut value = 1.9606;
        egui::__run_test_ui(|ui| {
            let format = |value: f64| value.to_string();
            let range = (-45.0..=45.0, 0.0);
            assert!(!slider(ui, "Angle", &mut value, range, 0.1, format));
        });
        assert_eq!(value, 1.9606);
    }
}
