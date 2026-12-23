//! Controls for adjustments: sliders and the curve editor.

use std::ops::RangeInclusive;

use eframe::egui::{self, Color32, Pos2, Rect, Sense, Stroke, Vec2, pos2, vec2};
use lumenark_core::{
    ADJUSTMENT_RANGE, AdjustmentKind, Adjustments, ColorStrength, LayerAdjustments, LayerId, Light,
    ToneCurve, ToneCurves, WhiteBalance,
};

const LABEL_WIDTH: f32 = 76.0;
/// Largest side of the curve editor, in points.
const CURVE_SIZE: f32 = 180.0;
/// How close to a point of a curve a click selects it, in points.
const POINT_REACH: f32 = 10.0;

/// State of the controls that is not part of the edits.
#[derive(Default)]
pub struct AdjustmentTools {
    /// Whether a click on the photo sets the white balance.
    pub picks_grey: bool,
    channel: Channel,
    /// Selected point of the shown curve.
    point: Option<usize>,
    /// The layer whose curve is shown. `None` for the background.
    layer: Option<LayerId>,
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

/// What the buttons next to a title do.
#[derive(Clone, Copy, PartialEq, Eq)]
enum TitleButton {
    Reset,
    Remove,
}

impl AdjustmentTools {
    /// Show all adjustments of the background. Returns whether they changed.
    pub fn ui_background(&mut self, ui: &mut egui::Ui, adjustments: &mut Adjustments) -> bool {
        self.show_curve_of(None);
        let mut changed = false;
        for kind in AdjustmentKind::ALL {
            let button = section(ui, kind, false, |ui| {
                changed |= match kind {
                    AdjustmentKind::WhiteBalance => {
                        let values = &mut adjustments.white_balance;
                        let changed = white_balance(ui, values);
                        ui.toggle_value(&mut self.picks_grey, "Pick grey")
                            .on_hover_text("Click on something in the photo that should be grey");
                        changed
                    }
                    AdjustmentKind::Light => light(ui, &mut adjustments.light),
                    AdjustmentKind::Curves => self.curves(ui, &mut adjustments.curves),
                    AdjustmentKind::Color => color(ui, &mut adjustments.color),
                };
            });
            if button == Some(TitleButton::Reset) {
                match kind {
                    AdjustmentKind::WhiteBalance => adjustments.white_balance = Default::default(),
                    AdjustmentKind::Light => adjustments.light = Default::default(),
                    AdjustmentKind::Curves => adjustments.curves = Default::default(),
                    AdjustmentKind::Color => adjustments.color = Default::default(),
                }
                changed = true;
            }
        }
        changed
    }

    /// Show the adjustments a layer has, and a menu to add others. Returns whether
    /// anything changed.
    pub fn ui_layer(
        &mut self,
        ui: &mut egui::Ui,
        layer: LayerId,
        adjustments: &mut LayerAdjustments,
    ) -> bool {
        self.show_curve_of(Some(layer));
        let mut changed = false;

        let missing: Vec<_> = AdjustmentKind::ALL
            .into_iter()
            .filter(|kind| !adjustments.contains(*kind))
            .collect();
        ui.add_enabled_ui(!missing.is_empty(), |ui| {
            ui.menu_button("+ Adjustment", |ui| {
                for kind in missing {
                    if ui.button(kind.name()).clicked() {
                        adjustments.add(kind);
                        changed = true;
                    }
                }
            })
            .response
            .on_hover_text("Add another adjustment to this layer")
            .on_disabled_hover_text("This layer has all adjustments");
        });
        ui.add_space(4.0);

        for kind in AdjustmentKind::ALL {
            if !adjustments.contains(kind) {
                continue;
            }
            let button = section(ui, kind, true, |ui| {
                changed |= match kind {
                    AdjustmentKind::WhiteBalance => adjustments
                        .white_balance
                        .as_mut()
                        .is_some_and(|values| white_balance(ui, values)),
                    AdjustmentKind::Light => adjustments
                        .light
                        .as_mut()
                        .is_some_and(|values| light(ui, values)),
                    AdjustmentKind::Curves => adjustments
                        .curves
                        .as_mut()
                        .is_some_and(|curves| self.curves(ui, curves)),
                    AdjustmentKind::Color => adjustments
                        .color
                        .as_mut()
                        .is_some_and(|values| color(ui, values)),
                };
            });
            if let Some(button) = button {
                adjustments.remove(kind);
                if button == TitleButton::Reset {
                    adjustments.add(kind);
                }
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

/// A title that hides or shows `content`, with buttons. Returns the clicked one.
fn section(
    ui: &mut egui::Ui,
    kind: AdjustmentKind,
    is_removable: bool,
    content: impl FnOnce(&mut egui::Ui),
) -> Option<TitleButton> {
    let mut clicked = None;
    let id = ui.make_persistent_id((kind, is_removable));
    egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, true)
        .show_header(ui, |ui| {
            ui.strong(kind.name());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if is_removable
                    && ui
                        .small_button("✕")
                        .on_hover_text("Remove this adjustment from the layer")
                        .clicked()
                {
                    clicked = Some(TitleButton::Remove);
                }
                if ui.small_button("Reset").clicked() {
                    clicked = Some(TitleButton::Reset);
                }
            });
        })
        .body_unindented(content);
    ui.add_space(4.0);
    clicked
}

fn white_balance(ui: &mut egui::Ui, values: &mut WhiteBalance) -> bool {
    percentage(ui, "Temperature", &mut values.temperature)
        | percentage(ui, "Tint", &mut values.tint)
}

fn light(ui: &mut egui::Ui, values: &mut Light) -> bool {
    slider(
        ui,
        "Exposure",
        &mut values.exposure,
        Light::EXPOSURE_RANGE,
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

fn percentage(ui: &mut egui::Ui, name: &str, value: &mut f32) -> bool {
    slider(ui, name, value, ADJUSTMENT_RANGE, 1.0, |value| {
        if value == 0.0 {
            "0".to_string()
        } else {
            format!("{value:+.0}")
        }
    })
}

/// A slider that a double-click on its name resets. Returns whether it changed.
fn slider(
    ui: &mut egui::Ui,
    name: &str,
    value: &mut f32,
    range: RangeInclusive<f32>,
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
        let slider = egui::Slider::new(value, range)
            .step_by(step)
            .custom_formatter(|value, _| format(value));
        let mut changed = ui.add(slider).changed();
        if label.double_clicked() {
            *value = 0.0;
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
