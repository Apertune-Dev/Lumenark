//! Controls for adjustments: sliders and the curve editor.

use std::ops::RangeInclusive;

use eframe::egui::{self, Color32, Pos2, Rect, Sense, Stroke, Vec2, pos2, vec2};
use lumenark_core::{
    ADJUSTMENT_RANGE, AdjustmentKind, Adjustments, AiSharpening, ColorStrength, Grain, LayerId,
    Light, NoiseReduction, STRENGTH_RANGE, Sharpening, SkinSmoothing, ToneCurve, ToneCurves,
    ToneRegions, Vignette, WhiteBalance,
};
use lumenark_services::LightSliderKind;

use crate::controls::{color_rail, section_localized};
use crate::develop::color_tools::{
    ColorTools, all_saturation_colors, black_white, temperature_colors, tint_colors,
};
use crate::develop::history_format::adjustment_key;
use crate::develop::mask_tools::CanvasTool;
use crate::localization::{Localizer, MessageArgs, MessageId};
use crate::toggle::ToggleUi;

/// The stable select key of a white-balance preset for the app messages,
/// derived from its core name so that reordering [`WhiteBalance::PRESETS`]
/// never attaches the wrong translation. This is a stable identifier, not
/// display text. An unknown name maps to `other`, whose branch shows the raw
/// preset name verbatim instead of mislabeling it as a known preset.
fn wb_preset_key(name: &str) -> &'static str {
    match name {
        "Daylight" => "daylight",
        "Cloudy" => "cloudy",
        "Shade" => "shade",
        "Tungsten" => "tungsten",
        "Fluorescent" => "fluorescent",
        "Flash" => "flash",
        _ => "other",
    }
}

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
    /// How much the sharpening network has done for the open photo, from 0 to 1, while the user waits for it.
    pub sharpening_progress: Option<f32>,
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

    /// The stable select key of the channel for the app messages. This is a
    /// stable identifier, not display text.
    fn key(self) -> &'static str {
        match self {
            Self::Rgb => "rgb",
            Self::Red => "red",
            Self::Green => "green",
            Self::Blue => "blue",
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
    /// whether they changed. All labels come from the active catalog; the
    /// section identities stay the stable adjustment kinds.
    pub fn ui_localized(
        &mut self,
        ui: &mut egui::Ui,
        localization: &Localizer,
        layer: Option<LayerId>,
        kinds: &[AdjustmentKind],
        (adjustments, start): (&mut Adjustments, &Adjustments),
        tool: &mut CanvasTool,
    ) -> bool {
        self.show_curve_of(layer);
        let mut changed = false;
        for kind in kinds.iter().copied() {
            let mut neutral = adjustments.clone();
            neutral.apply_selective(start, &[kind]);
            let is_edited = neutral != *adjustments;
            let title = localization.format(
                MessageId::DevelopAdjustmentName,
                &MessageArgs::new().with("kind", adjustment_key(kind)),
            );
            let output = section_localized(ui, localization, kind, title, true, is_edited, |ui| {
                changed |= match kind {
                    AdjustmentKind::NoiseReduction => noise_reduction(
                        ui,
                        localization,
                        &mut adjustments.noise_reduction,
                        &start.noise_reduction,
                    ),
                    AdjustmentKind::Skin => skin(ui, localization, &mut adjustments.skin),
                    AdjustmentKind::Sharpening => sharpening(
                        ui,
                        localization,
                        &mut adjustments.sharpening,
                        &start.sharpening,
                        self.sharpening_progress,
                    ),
                    AdjustmentKind::WhiteBalance => {
                        let changed =
                            white_balance(ui, localization, &mut adjustments.white_balance);
                        let is_picking = *tool == CanvasTool::PickGrey;
                        if ui
                            .selectable_label(
                                is_picking,
                                localization.text(MessageId::DevelopWbPickGray),
                            )
                            .on_hover_text(localization.text(MessageId::DevelopWbPickGrayHint))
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
                    AdjustmentKind::Light => light(ui, localization, &mut adjustments.light),
                    AdjustmentKind::Curves => {
                        self.curves(ui, localization, &mut adjustments.curves)
                    }
                    AdjustmentKind::Mixer if adjustments.black_white.enabled => {
                        ui.weak(localization.text(MessageId::DevelopMixerNotUsedBw));
                        false
                    }
                    AdjustmentKind::Mixer => {
                        self.color
                            .mixer(ui, localization, &mut adjustments.mixer, tool)
                    }
                    AdjustmentKind::BlackWhite => {
                        black_white(ui, localization, &mut adjustments.black_white)
                    }
                    AdjustmentKind::Vignette => {
                        vignette(ui, localization, &mut adjustments.vignette)
                    }
                    AdjustmentKind::Grain => grain(ui, localization, &mut adjustments.grain),
                    AdjustmentKind::Grading => {
                        self.color
                            .grading(ui, localization, &mut adjustments.grading)
                    }
                    AdjustmentKind::Color => color(ui, localization, &mut adjustments.color),
                };
            });
            if output.is_reset {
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

    fn curves(
        &mut self,
        ui: &mut egui::Ui,
        localization: &Localizer,
        curves: &mut ToneCurves,
    ) -> bool {
        ui.horizontal(|ui| {
            for channel in Channel::ALL {
                let is_edited = !channel.curve(curves).is_neutral();
                let name = localization.format(
                    MessageId::DevelopChannelName,
                    &MessageArgs::new().with("channel", channel.key()),
                );
                let label = if is_edited {
                    // The edited marker wraps the complete channel-name message.
                    localization.format(
                        MessageId::DevelopChannelEdited,
                        &MessageArgs::new().with("name", name.as_str()),
                    )
                } else {
                    name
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
            let button =
                egui::Button::new(localization.text(MessageId::DevelopCurveRemovePoint)).small();
            if ui
                .add_enabled(selected.is_some(), button)
                .on_disabled_hover_text(localization.text(MessageId::DevelopCurveRemovePointHint))
                .clicked()
                && let Some(index) = selected
            {
                curve.remove(index);
                self.point = None;
                changed = true;
            }
            let point = self.point.and_then(|index| curve.points().get(index));
            if let Some([before, after]) = point {
                // A raw numeric readout; the values and the arrow stay verbatim.
                let percent = |value: f32| (value * 100.0).round();
                let after = curve.regions.apply(*after);
                ui.weak(format!("{} → {}", percent(*before), percent(after)));
            }
        });
        changed | regions(ui, localization, &mut curve.regions)
    }
}

/// Sliders that bend the shown curve without points.
fn regions(ui: &mut egui::Ui, localization: &Localizer, values: &mut ToneRegions) -> bool {
    let mut changed = false;
    for (region, value) in [
        ("highlights", &mut values.highlights),
        ("lights", &mut values.lights),
        ("darks", &mut values.darks),
        ("shadows", &mut values.shadows),
    ] {
        changed |= percentage_localized(
            ui,
            localization,
            MessageId::DevelopCurveRegionName,
            &MessageArgs::new().with("region", region),
            value,
        );
    }
    changed
}

fn white_balance(ui: &mut egui::Ui, localization: &Localizer, values: &mut WhiteBalance) -> bool {
    let mut changed = false;

    // Kelvin input with preset buttons. The " K" suffix is a raw unit.
    ui.horizontal(|ui| {
        let size = vec2(LABEL_WIDTH, ui.spacing().interact_size.y);
        let layout = egui::Layout::left_to_right(egui::Align::Center);
        ui.allocate_ui_with_layout(size, layout, |ui| {
            ui.set_min_width(LABEL_WIDTH);
            ui.label(localization.text(MessageId::DevelopWbKelvin));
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

    // Preset buttons. The value is still applied by index, but the stable key
    // comes from the core name, and the raw name feeds the `other` branch, so
    // an unknown future preset is shown verbatim and never mislabeled.
    ui.horizontal_wrapped(|ui| {
        ui.label(localization.text(MessageId::DevelopWbPresets));
        for (index, (name, _, _)) in WhiteBalance::PRESETS.iter().enumerate() {
            let args = MessageArgs::new()
                .with("preset", wb_preset_key(name))
                .with("name", *name);
            let label = localization.format(MessageId::DevelopWbPresetName, &args);
            if ui.small_button(label).clicked() {
                values.apply_preset(index);
                changed = true;
            }
        }
    });

    changed
        | color_percentage(
            ui,
            localization,
            &localization.text(MessageId::DevelopWbTemperature),
            &mut values.temperature,
            &temperature_colors(),
        )
        | color_percentage(
            ui,
            localization,
            &localization.text(MessageId::DevelopWbTint),
            &mut values.tint,
            &tint_colors(),
        )
}

fn light(ui: &mut egui::Ui, localization: &Localizer, values: &mut Light) -> bool {
    // The seven light sliders reuse the shared develop-light-slider-name select.
    let slider_args = |kind: LightSliderKind| MessageArgs::new().with("slider", kind.key());
    slider_localized(
        ui,
        localization,
        MessageId::DevelopLightSliderName,
        &slider_args(LightSliderKind::Exposure),
        &mut values.exposure,
        (Light::EXPOSURE_RANGE, 0.0),
        0.05,
        |value| format!("{value:+.2}"),
    ) | percentage_localized(
        ui,
        localization,
        MessageId::DevelopLightSliderName,
        &slider_args(LightSliderKind::Brightness),
        &mut values.brightness,
    ) | percentage_localized(
        ui,
        localization,
        MessageId::DevelopLightSliderName,
        &slider_args(LightSliderKind::Contrast),
        &mut values.contrast,
    ) | percentage_localized(
        ui,
        localization,
        MessageId::DevelopLightSliderName,
        &slider_args(LightSliderKind::Highlights),
        &mut values.highlights,
    ) | percentage_localized(
        ui,
        localization,
        MessageId::DevelopLightSliderName,
        &slider_args(LightSliderKind::Shadows),
        &mut values.shadows,
    ) | percentage_localized(
        ui,
        localization,
        MessageId::DevelopLightSliderName,
        &slider_args(LightSliderKind::Whites),
        &mut values.whites,
    ) | percentage_localized(
        ui,
        localization,
        MessageId::DevelopLightSliderName,
        &slider_args(LightSliderKind::Blacks),
        &mut values.blacks,
    )
}

fn color(ui: &mut egui::Ui, localization: &Localizer, values: &mut ColorStrength) -> bool {
    let colors = all_saturation_colors();
    color_percentage(
        ui,
        localization,
        &localization.text(MessageId::DevelopColorVibrance),
        &mut values.vibrance,
        &colors,
    ) | color_percentage(
        ui,
        localization,
        &localization.text(MessageId::DevelopColorSaturation),
        &mut values.saturation,
        &colors,
    )
}

/// The controls of the sharpening network.
fn ai_sharpening(
    ui: &mut egui::Ui,
    localization: &Localizer,
    values: &mut Sharpening,
    default: &Sharpening,
    progress: Option<f32>,
) -> bool {
    let before = values.ai;
    let mut settings = before.unwrap_or_default();
    let mut is_on = before.is_some();
    ui.toggle(
        &mut is_on,
        localization.text(MessageId::DevelopAiSharpeningToggle),
    )
    .on_hover_text(localization.text(MessageId::DevelopAiSharpeningToggleHint));
    ui.add_enabled_ui(is_on, |ui| {
        strength_localized(
            ui,
            localization,
            MessageId::DevelopAiSharpeningAmount,
            &MessageArgs::new(),
            &mut settings.amount,
            AiSharpening::DEFAULT_AMOUNT,
        );
    });
    if let Some(done) = progress.filter(|_| is_on) {
        let percent = format!("{:.0}", done * 100.0);
        let args = MessageArgs::new().with("percent", percent.as_str());
        ui.weak(localization.format(MessageId::DevelopAiSharpeningProgress, &args));
        ui.add(egui::ProgressBar::new(done).desired_height(6.0));
    }
    ui.add_space(8.0);
    let after = is_on.then_some(settings);
    if after != before {
        values.set_ai(after, default);
    }
    after != before
}

fn sharpening(
    ui: &mut egui::Ui,
    localization: &Localizer,
    values: &mut Sharpening,
    default: &Sharpening,
    progress: Option<f32>,
) -> bool {
    let mut changed = ai_sharpening(ui, localization, values, default, progress);
    changed |= strength_localized(
        ui,
        localization,
        MessageId::DevelopSharpeningAmount,
        &MessageArgs::new(),
        &mut values.amount,
        default.amount,
    );
    // The others have no effect without it. The " px" suffix is a raw unit.
    ui.add_enabled_ui(values.amount > 0.0, |ui| {
        let range = (Sharpening::RADIUS_RANGE, default.radius);
        changed |= slider_localized(
            ui,
            localization,
            MessageId::DevelopSharpeningRadius,
            &MessageArgs::new(),
            &mut values.radius,
            range,
            0.1,
            |value| format!("{value:.1} px"),
        );
        changed |= strength_localized(
            ui,
            localization,
            MessageId::DevelopSharpeningThreshold,
            &MessageArgs::new(),
            &mut values.threshold,
            default.threshold,
        );
    })
    .response
    .on_hover_text(localization.text(MessageId::DevelopSharpeningHint));
    changed
}

fn noise_reduction(
    ui: &mut egui::Ui,
    localization: &Localizer,
    values: &mut NoiseReduction,
    default: &NoiseReduction,
) -> bool {
    let mut changed = strength_localized(
        ui,
        localization,
        MessageId::DevelopNoiseLuminance,
        &MessageArgs::new(),
        &mut values.luminance,
        default.luminance,
    );
    ui.add_enabled_ui(!values.is_neutral(), |ui| {
        changed |= strength_localized(
            ui,
            localization,
            MessageId::DevelopNoiseKeepDetail,
            &MessageArgs::new(),
            &mut values.detail,
            default.detail,
        );
    });
    changed
        | strength_localized(
            ui,
            localization,
            MessageId::DevelopNoiseColor,
            &MessageArgs::new(),
            &mut values.color,
            default.color,
        )
}

fn skin(ui: &mut egui::Ui, localization: &Localizer, values: &mut SkinSmoothing) -> bool {
    let default = SkinSmoothing::default();
    let response = ui.vertical(|ui| {
        let mut changed = strength_localized(
            ui,
            localization,
            MessageId::DevelopSkinSmoothness,
            &MessageArgs::new(),
            &mut values.amount,
            default.amount,
        );
        changed |= strength_localized(
            ui,
            localization,
            MessageId::DevelopSkinEvenColor,
            &MessageArgs::new(),
            &mut values.color,
            default.color,
        );
        ui.add_enabled_ui(!values.is_neutral(), |ui| {
            changed |= strength_localized(
                ui,
                localization,
                MessageId::DevelopSkinKeepPores,
                &MessageArgs::new(),
                &mut values.texture,
                default.texture,
            );
            let sizes = (SkinSmoothing::SIZE_RANGE, default.size);
            let pixels = |value: f64| format!("{value:.0} px");
            changed |= slider_localized(
                ui,
                localization,
                MessageId::DevelopSkinSize,
                &MessageArgs::new(),
                &mut values.size,
                sizes,
                1.0,
                pixels,
            );
        });
        changed
    });
    response
        .response
        .on_hover_text(localization.text(MessageId::DevelopSkinHint));
    response.inner
}

fn vignette(ui: &mut egui::Ui, localization: &Localizer, values: &mut Vignette) -> bool {
    let default = Vignette::default();
    let mut changed = percentage_localized(
        ui,
        localization,
        MessageId::DevelopVignetteAmount,
        &MessageArgs::new(),
        &mut values.amount,
    );
    ui.add_enabled_ui(!values.is_neutral(), |ui| {
        changed |= strength_localized(
            ui,
            localization,
            MessageId::DevelopVignetteMidpoint,
            &MessageArgs::new(),
            &mut values.midpoint,
            default.midpoint,
        );
        changed |= percentage_localized(
            ui,
            localization,
            MessageId::DevelopVignetteRoundness,
            &MessageArgs::new(),
            &mut values.roundness,
        );
        changed |= strength_localized(
            ui,
            localization,
            MessageId::DevelopVignetteFeather,
            &MessageArgs::new(),
            &mut values.feather,
            default.feather,
        );
    })
    .response
    .on_hover_text(localization.text(MessageId::DevelopVignetteHint));
    changed
}

fn grain(ui: &mut egui::Ui, localization: &Localizer, values: &mut Grain) -> bool {
    let default = Grain::default();
    let mut changed = strength_localized(
        ui,
        localization,
        MessageId::DevelopGrainAmount,
        &MessageArgs::new(),
        &mut values.amount,
        default.amount,
    );
    ui.add_enabled_ui(!values.is_neutral(), |ui| {
        changed |= strength_localized(
            ui,
            localization,
            MessageId::DevelopGrainSize,
            &MessageArgs::new(),
            &mut values.size,
            default.size,
        );
        changed |= strength_localized(
            ui,
            localization,
            MessageId::DevelopGrainRoughness,
            &MessageArgs::new(),
            &mut values.roughness,
            default.roughness,
        );
    })
    .response
    .on_hover_text(localization.text(MessageId::DevelopGrainHint));
    changed
}

/// A localized slider for a value that cannot be negative. The label and reset
/// hint come from the active catalog. `args` carries the stable select key for
/// select messages and is empty for plain ones.
pub fn strength_localized(
    ui: &mut egui::Ui,
    localization: &Localizer,
    id: MessageId,
    args: &MessageArgs,
    value: &mut f32,
    default: f32,
) -> bool {
    let name = localization.format(id, args);
    let hint = localization.text(MessageId::DevelopSliderResetHint);
    slider_impl(
        ui,
        (&name, &hint),
        value,
        (STRENGTH_RANGE, default),
        1.0,
        |value| format!("{value:.0}"),
        &[],
    )
}

/// A localized percentage slider: the label and reset hint come from the
/// active catalog.
pub fn percentage_localized(
    ui: &mut egui::Ui,
    localization: &Localizer,
    id: MessageId,
    args: &MessageArgs,
    value: &mut f32,
) -> bool {
    let name = localization.format(id, args);
    let hint = localization.text(MessageId::DevelopSliderResetHint);
    slider_impl(
        ui,
        (&name, &hint),
        value,
        (ADJUSTMENT_RANGE, 0.0),
        1.0,
        percentage_format,
        &[],
    )
}

/// A [`percentage_localized`] slider whose bar shows the `colors` of its directions.
pub fn color_percentage(
    ui: &mut egui::Ui,
    localization: &Localizer,
    name: &str,
    value: &mut f32,
    colors: &[Color32],
) -> bool {
    let scale = (ADJUSTMENT_RANGE, 0.0);
    color_slider(
        ui,
        localization,
        name,
        value,
        scale,
        percentage_format,
        colors,
    )
}

/// A slider for whole numbers whose bar shows `colors`, from its lowest to its highest value.
/// `name` is already localized.
pub fn color_slider(
    ui: &mut egui::Ui,
    localization: &Localizer,
    name: &str,
    value: &mut f32,
    scale: (RangeInclusive<f32>, f32),
    format: impl Fn(f64) -> String,
    colors: &[Color32],
) -> bool {
    let hint = localization.text(MessageId::DevelopSliderResetHint);
    slider_impl(ui, (name, &hint), value, scale, 1.0, format, colors)
}

fn percentage_format(value: f64) -> String {
    if value == 0.0 {
        "0".to_string()
    } else {
        format!("{value:+.0}")
    }
}

/// A slider whose label and reset hint come from the active catalog. `args`
/// carries the stable select key for select messages. A raw plugin value can
/// be passed through a complete pass-through message without translating it.
#[allow(clippy::too_many_arguments)]
pub fn slider_localized(
    ui: &mut egui::Ui,
    localization: &Localizer,
    id: MessageId,
    args: &MessageArgs,
    value: &mut f32,
    (range, default): (RangeInclusive<f32>, f32),
    step: f64,
    format: impl Fn(f64) -> String,
) -> bool {
    let name = localization.format(id, args);
    let hint = localization.text(MessageId::DevelopSliderResetHint);
    slider_impl(
        ui,
        (&name, &hint),
        value,
        (range, default),
        step,
        format,
        &[],
    )
}

/// The shared slider implementation, so the localized variants never duplicate
/// the widget. `name` is the label and `reset_hint` its hover text; each caller
/// supplies both. The bar is plain without `colors`.
fn slider_impl(
    ui: &mut egui::Ui,
    (name, reset_hint): (&str, &str),
    value: &mut f32,
    (range, default): (RangeInclusive<f32>, f32),
    step: f64,
    format: impl Fn(f64) -> String,
    colors: &[Color32],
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
            .on_hover_text(reset_hint);
        let mut changed = color_rail(ui, value, range, step, format, colors);
        if label.double_clicked() {
            *value = default;
            changed = true;
        }
        changed
    })
    .inner
}

/// Draw a curve and let the user add and move points. Returns whether it changed.
///
/// Points are shown where the curve is after its regions bend it, and follow the pointer there.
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
    let regions = curve.regions;
    let to_point = |pointer: Pos2| {
        let [x, y] = to_curve(area, pointer);
        [x, regions.before(y)]
    };
    let to_screen = |[x, y]: [f32; 2]| {
        pos2(
            area.left() + x * area.width(),
            area.bottom() - y * area.height(),
        )
    };
    let point_to_screen = |[x, y]: [f32; 2]| to_screen([x, regions.apply(y)]);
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
        let distance = |point: &[f32; 2]| point_to_screen(*point).distance(pointer);
        let nearest = curve
            .points()
            .iter()
            .enumerate()
            .min_by(|(_, a), (_, b)| distance(a).total_cmp(&distance(b)));
        *selected = match nearest {
            Some((index, point)) if distance(point) <= POINT_REACH => Some(index),
            _ => {
                let added = curve.add(to_point(pointer));
                changed |= added.is_some();
                added
            }
        };
    }
    if response.dragged_by(egui::PointerButton::Primary)
        && let (Some(index), Some(pointer)) = (*selected, response.interact_pointer_pos())
    {
        curve.move_point(index, to_point(pointer));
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
        let center = point_to_screen(*point);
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
    fn wb_preset_keys_match_the_known_names_and_never_mislabel() {
        // The key is derived from the preset NAME, not its array index, so
        // reordering PRESETS cannot attach the wrong translation.
        for (name, expected_key) in [
            ("Daylight", "daylight"),
            ("Cloudy", "cloudy"),
            ("Shade", "shade"),
            ("Tungsten", "tungsten"),
            ("Fluorescent", "fluorescent"),
            ("Flash", "flash"),
        ] {
            assert_eq!(wb_preset_key(name), expected_key, "{name}");
        }
        // Every built-in preset name is covered by the name-based mapping.
        for (name, _, _) in WhiteBalance::PRESETS {
            assert_ne!(wb_preset_key(name), "other", "built-in {name}");
        }
        // An unknown future preset is never mislabeled as a known one.
        assert_eq!(wb_preset_key("Moonlight"), "other");
        assert_eq!(wb_preset_key(""), "other");
    }

    #[test]
    fn wb_preset_names_keep_exact_english_and_raw_fallback() {
        let localization = Localizer::bootstrap();
        for (name, _, _) in WhiteBalance::PRESETS {
            let args = MessageArgs::new()
                .with("preset", wb_preset_key(name))
                .with("name", name);
            // Each built-in preset keeps its exact previous English label.
            assert_eq!(
                localization.format(MessageId::DevelopWbPresetName, &args),
                name,
                "{name}"
            );
        }
        // The `other` branch shows an unknown preset's raw name verbatim.
        let args = MessageArgs::new()
            .with("preset", wb_preset_key("Moonlight"))
            .with("name", "Moonlight");
        assert_eq!(
            localization.format(MessageId::DevelopWbPresetName, &args),
            "Moonlight"
        );
    }

    #[test]
    fn channel_names_keep_exact_english_and_rgb_token() {
        let localization = Localizer::bootstrap();
        for (channel, expected) in [
            (Channel::Rgb, "RGB"),
            (Channel::Red, "Red"),
            (Channel::Green, "Green"),
            (Channel::Blue, "Blue"),
        ] {
            let args = MessageArgs::new().with("channel", channel.key());
            assert_eq!(
                localization.format(MessageId::DevelopChannelName, &args),
                expected
            );
        }
        // RGB is a technical token and keeps its stable key.
        assert_eq!(Channel::Rgb.key(), "rgb");
        // The edited marker wraps a complete channel-name message.
        let name = localization.format(
            MessageId::DevelopChannelName,
            &MessageArgs::new().with("channel", Channel::Red.key()),
        );
        let edited = localization.format(
            MessageId::DevelopChannelEdited,
            &MessageArgs::new().with("name", name.as_str()),
        );
        assert_eq!(edited, "Red •");
    }

    /// Show something and use the pointer on it. Returns where it is.
    fn show(
        ctx: &egui::Context,
        events: Vec<egui::Event>,
        mut content: impl FnMut(&mut egui::Ui),
    ) -> Rect {
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::splat(400.0))),
            events,
            ..Default::default()
        };
        let mut rect = Rect::NOTHING;
        let mut output = ctx.run_ui(input, |ui| {
            rect = ui.scope(&mut content).response.rect;
        });
        output.textures_delta.clear();
        rect
    }

    fn press(pos: Pos2, pressed: bool) -> egui::Event {
        egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        }
    }

    #[test]
    fn points_are_on_the_curve_that_regions_bend() {
        let ctx = egui::Context::default();
        let mut curve = ToneCurve::default();
        curve.regions.lights = 100.0;
        curve.regions.darks = -40.0;
        let regions = curve.regions;
        let mut selected = None;
        let mut edit = |events| {
            let rect = show(&ctx, events, |ui| {
                edit_curve(ui, &mut curve, &mut selected, Color32::WHITE);
            });
            (rect.shrink(6.0), curve.clone(), selected)
        };
        let (area, ..) = edit(Vec::new());
        let at = |x: f32, y: f32| area.left_bottom() + vec2(x * 168.0, -y * 168.0);
        let is_at = |curve: &ToneCurve, x: f32, y: f32| {
            assert!((curve.points()[1][0] - x).abs() < 0.01);
            let shown = curve.samples(1001)[(curve.points()[1][0] * 1000.0) as usize];
            assert!((shown - y).abs() < 0.01, "{shown} instead of {y}");
        };

        // A click beside the curve adds a point there.
        edit(vec![egui::Event::PointerMoved(at(0.6, 0.5))]);
        edit(vec![press(at(0.6, 0.5), true)]);
        let (_, clicked, point) = edit(vec![press(at(0.6, 0.5), false)]);
        assert_eq!((clicked.points().len(), point), (3, Some(1)));
        is_at(&clicked, 0.6, 0.5);

        // Dragging it takes the same point along.
        edit(vec![press(at(0.6, 0.5), true)]);
        for y in [0.55, 0.6, 0.65] {
            edit(vec![egui::Event::PointerMoved(at(0.6, y))]);
        }
        let (_, dragged, _) = edit(vec![press(at(0.6, 0.65), false)]);
        assert_eq!(dragged.points().len(), 3);
        is_at(&dragged, 0.6, 0.65);
        assert_eq!(dragged.regions, regions);
    }

    #[test]
    fn region_sliders_change_only_the_chosen_channel() {
        let localization = Localizer::bootstrap();
        let ctx = egui::Context::default();
        let mut curves = ToneCurves::default();
        let mut tools = AdjustmentTools {
            channel: Channel::Blue,
            ..Default::default()
        };
        let mut edit = |events| {
            let rect = show(&ctx, events, |ui| {
                tools.curves(ui, &localization, &mut curves);
            });
            (rect, curves.clone())
        };
        let (rect, _) = edit(Vec::new());
        // The last slider is the one for the shadows. Its bar is right of the label.
        let bar = pos2(rect.left() + LABEL_WIDTH + 20.0, rect.bottom() - 8.0);
        edit(vec![egui::Event::PointerMoved(bar)]);
        edit(vec![press(bar, true)]);
        let (_, changed) = edit(vec![press(bar, false)]);
        assert!(changed.blue.regions.shadows < 0.0, "{changed:?}");
        let mut expected = ToneCurves::default();
        expected.blue.regions.shadows = changed.blue.regions.shadows;
        assert_eq!(changed, expected);
    }

    #[test]
    fn the_first_drag_goes_on_when_the_reset_button_appears() {
        let localization = Localizer::bootstrap();
        let ctx = egui::Context::default();
        let mut adjustments = Adjustments::default();
        let mut tools = AdjustmentTools::default();
        let mut edit = |events| {
            let rect = show(&ctx, events, |ui| {
                tools.ui_localized(
                    ui,
                    &localization,
                    None,
                    &[AdjustmentKind::Curves],
                    (&mut adjustments, &Adjustments::default()),
                    &mut CanvasTool::None,
                );
            });
            (rect, adjustments.curves.rgb.regions.shadows)
        };
        let (rect, _) = edit(Vec::new());
        // Without the space below the content of a section.
        let at = |x: f32| pos2(rect.left() + LABEL_WIDTH + x, rect.bottom() - 18.0);
        edit(vec![egui::Event::PointerMoved(at(100.0))]);
        edit(vec![press(at(100.0), true)]);
        let (_, first) = edit(vec![egui::Event::PointerMoved(at(60.0))]);
        let (_, second) = edit(vec![egui::Event::PointerMoved(at(20.0))]);
        edit(vec![press(at(20.0), false)]);
        assert!(second < first && first < 0.0, "{first}, then {second}");
    }

    #[test]
    fn region_names_are_in_their_order() {
        let localization = Localizer::bootstrap();
        for (region, expected) in [
            ("highlights", "Highlights"),
            ("lights", "Lights"),
            ("darks", "Darks"),
            ("shadows", "Shadows"),
        ] {
            let args = MessageArgs::new().with("region", region);
            assert_eq!(
                localization.format(MessageId::DevelopCurveRegionName, &args),
                expected
            );
        }
    }

    #[test]
    fn section_titles_and_light_sliders_reuse_the_shared_messages() {
        let localization = Localizer::bootstrap();
        // Section titles reuse DevelopAdjustmentName with adjustment_key.
        for (kind, expected) in [
            (AdjustmentKind::Light, "Light"),
            (AdjustmentKind::Curves, "Curves"),
            (AdjustmentKind::Mixer, "Color mixer"),
            (AdjustmentKind::BlackWhite, "Black & white"),
            (AdjustmentKind::WhiteBalance, "White balance"),
            (AdjustmentKind::Grain, "Grain"),
        ] {
            let args = MessageArgs::new().with("kind", adjustment_key(kind));
            assert_eq!(
                localization.format(MessageId::DevelopAdjustmentName, &args),
                expected,
                "{kind:?}"
            );
        }
        // The seven light sliders reuse DevelopLightSliderName with the stable
        // LightSliderKind key.
        for (slider, expected) in [
            (LightSliderKind::Exposure, "Exposure"),
            (LightSliderKind::Brightness, "Brightness"),
            (LightSliderKind::Contrast, "Contrast"),
            (LightSliderKind::Highlights, "Highlights"),
            (LightSliderKind::Shadows, "Shadows"),
            (LightSliderKind::Whites, "Whites"),
            (LightSliderKind::Blacks, "Blacks"),
        ] {
            let args = MessageArgs::new().with("slider", slider.key());
            assert_eq!(
                localization.format(MessageId::DevelopLightSliderName, &args),
                expected,
                "{slider:?}"
            );
        }
    }
}
