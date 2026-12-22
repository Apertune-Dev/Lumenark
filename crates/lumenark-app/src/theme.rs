//! Visual theme. Colors come from the "Capture One Dark" preset in `mockups/v2/`.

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

/// Use the dark theme, regardless of the system setting.
pub fn apply(ctx: &Context) {
    ctx.set_theme(Theme::Dark);
    ctx.set_visuals_of(Theme::Dark, dark());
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
