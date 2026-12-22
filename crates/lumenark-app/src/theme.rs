//! Visual theme. Colors come from the "Capture One Dark" preset in `mockups/v2/`
//! with a "Nordic Light" alternative for bright environments.

use eframe::egui::{Color32, Context, Stroke, Theme, Visuals};

const CANVAS: Color32 = Color32::from_rgb(0x14, 0x14, 0x14);
const PANEL: Color32 = Color32::from_rgb(0x1d, 0x1d, 0x1d);
const RAISED: Color32 = Color32::from_rgb(0x2a, 0x2a, 0x2a);
const LINE: Color32 = Color32::from_rgb(0x35, 0x35, 0x35);
const TRACK: Color32 = Color32::from_rgb(0x4a, 0x4a, 0x4a);
const TEXT: Color32 = Color32::from_rgb(0xe6, 0xe6, 0xe6);
const DIM_TEXT: Color32 = Color32::from_rgb(0xa8, 0xa8, 0xa8);
const ACCENT: Color32 = Color32::from_rgb(0xff, 0x9d, 0x33);
const ON_ACCENT: Color32 = Color32::from_rgb(0x1c, 0x10, 0x03);

// Nordic Light palette
const LIGHT_CANVAS: Color32 = Color32::from_rgb(0xe5, 0xe9, 0xf0);
const LIGHT_PANEL: Color32 = Color32::from_rgb(0xec, 0xef, 0xf4);
const LIGHT_RAISED: Color32 = Color32::from_rgb(0xd8, 0xde, 0xe9);
const LIGHT_LINE: Color32 = Color32::from_rgb(0xd8, 0xde, 0xe9);
const LIGHT_TRACK: Color32 = Color32::from_rgb(0xc0, 0xc8, 0xd8);
const LIGHT_TEXT: Color32 = Color32::from_rgb(0x2e, 0x34, 0x40);
const LIGHT_DIM_TEXT: Color32 = Color32::from_rgb(0x4c, 0x56, 0x6a);
const LIGHT_ACCENT: Color32 = Color32::from_rgb(0x5e, 0x81, 0xac);
const LIGHT_ON_ACCENT: Color32 = Color32::from_rgb(0xec, 0xef, 0xf4);

/// Available theme presets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThemePreset {
    #[default]
    Dark,
    Light,
}

impl ThemePreset {
    pub fn name(&self) -> &'static str {
        match self {
            Self::Dark => "Capture One Dark",
            Self::Light => "Nordic Light",
        }
    }

    pub fn all() -> &'static [Self] {
        &[Self::Dark, Self::Light]
    }
}

/// Apply a theme preset to the egui context.
pub fn apply_preset(ctx: &Context, preset: ThemePreset) {
    match preset {
        ThemePreset::Dark => {
            ctx.set_theme(Theme::Dark);
            ctx.set_visuals_of(Theme::Dark, dark());
        }
        ThemePreset::Light => {
            ctx.set_theme(Theme::Light);
            ctx.set_visuals_of(Theme::Light, light());
        }
    }
}

/// Use the dark theme, regardless of the system setting.
pub fn apply(ctx: &Context) {
    apply_preset(ctx, ThemePreset::Dark);
}

fn dark() -> Visuals {
    let mut visuals = Visuals::dark();
    visuals.panel_fill = PANEL;
    visuals.window_fill = PANEL;
    visuals.extreme_bg_color = CANVAS; // canvas around the photo, text fields
    visuals.selection.bg_fill = ACCENT;
    visuals.selection.stroke = Stroke::new(1.0_f32, ON_ACCENT);
    visuals.slider_trailing_fill = true;

    let widgets = &mut visuals.widgets;
    widgets.noninteractive.bg_stroke.color = LINE;
    widgets.noninteractive.fg_stroke.color = TEXT;
    widgets.inactive.fg_stroke.color = DIM_TEXT;
    widgets.inactive.weak_bg_fill = RAISED; // buttons
    widgets.inactive.bg_fill = TRACK; // slider tracks
    visuals
}

fn light() -> Visuals {
    let mut visuals = Visuals::light();
    visuals.panel_fill = LIGHT_PANEL;
    visuals.window_fill = LIGHT_PANEL;
    visuals.extreme_bg_color = LIGHT_CANVAS;
    visuals.selection.bg_fill = LIGHT_ACCENT;
    visuals.selection.stroke = Stroke::new(1.0_f32, LIGHT_ON_ACCENT);
    visuals.slider_trailing_fill = true;

    let widgets = &mut visuals.widgets;
    widgets.noninteractive.bg_stroke.color = LIGHT_LINE;
    widgets.noninteractive.fg_stroke.color = LIGHT_TEXT;
    widgets.inactive.fg_stroke.color = LIGHT_DIM_TEXT;
    widgets.inactive.weak_bg_fill = LIGHT_RAISED;
    widgets.inactive.bg_fill = LIGHT_TRACK;
    visuals
}
