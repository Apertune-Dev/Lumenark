//! Applies the theme that the user chose.

use eframe::egui::{
    self, Color32, Context, FontFamily, FontId, Id, Margin, Stroke, Style, TextStyle, Visuals, vec2,
};
use lumenark_services::theme::{Density, Rgb, Theme, text_on};

/// What `egui` has no place for.
#[derive(Clone, Copy)]
struct Extras {
    canvas: u8,
    density: Density,
}

/// Use a theme, regardless of the system setting.
pub fn apply(ctx: &Context, theme: &Theme) {
    let base = if theme.palette.is_dark() {
        egui::Theme::Dark
    } else {
        egui::Theme::Light
    };
    ctx.set_theme(base);
    ctx.style_mut_of(base, |style| {
        style.visuals = visuals(theme);
        set_density(style, theme.density);
    });
    let extras = Extras {
        canvas: theme.canvas,
        density: theme.density,
    };
    ctx.data_mut(|data| data.insert_temp(Id::NULL, extras));
    // Everything grows with the text, so that it still fits.
    ctx.set_zoom_factor(f32::from(theme.text_size) / 100.0);
}

pub fn color([red, green, blue]: Rgb) -> Color32 {
    Color32::from_rgb(red, green, blue)
}

fn extras(ctx: &Context) -> Extras {
    let default = Theme::default();
    ctx.data(|data| data.get_temp(Id::NULL)).unwrap_or(Extras {
        canvas: default.canvas,
        density: default.density,
    })
}

/// The gray around a photo.
pub fn canvas_color(ctx: &Context) -> Color32 {
    Color32::from_gray(extras(ctx).canvas)
}

/// For text that is next to a photo.
pub fn canvas_text_color(ctx: &Context) -> Color32 {
    color(text_on([extras(ctx).canvas; 3]))
}

/// Choose between a size for a comfortable and for a compact layout.
pub fn sized(ctx: &Context, comfortable: f32, compact: f32) -> f32 {
    match extras(ctx).density {
        Density::Comfortable => comfortable,
        Density::Compact => compact,
    }
}

fn visuals(theme: &Theme) -> Visuals {
    let colors = theme.palette.colors();
    let mut visuals = if theme.palette.is_dark() {
        Visuals::dark()
    } else {
        Visuals::light()
    };
    visuals.panel_fill = color(colors.panel);
    visuals.window_fill = color(colors.panel);
    visuals.extreme_bg_color = color(colors.field);
    visuals.selection.bg_fill = color(theme.accent);
    visuals.selection.stroke = Stroke::new(1.0_f32, color(theme.on_accent()));
    visuals.hyperlink_color = color(theme.accent);
    visuals.warn_fg_color = color(colors.warning);
    visuals.weak_text_color = Some(color(colors.weak_text));
    visuals.slider_trailing_fill = true;

    let widgets = &mut visuals.widgets;
    widgets.noninteractive.bg_stroke.color = color(colors.line);
    widgets.noninteractive.fg_stroke.color = color(colors.text);
    widgets.inactive.fg_stroke.color = color(colors.weak_text);
    widgets.inactive.weak_bg_fill = color(colors.raised); // buttons
    widgets.inactive.bg_fill = color(colors.track); // slider tracks
    visuals
}

fn set_density(style: &mut Style, density: Density) {
    // Also undoes an earlier choice.
    let default = Style::default();
    style.spacing = default.spacing;
    style.text_styles = default.text_styles;
    if density == Density::Comfortable {
        return;
    }
    let spacing = &mut style.spacing;
    spacing.item_spacing = vec2(6.0, 2.0);
    spacing.window_margin = Margin::same(4);
    spacing.menu_margin = Margin::same(4);
    spacing.button_padding = vec2(6.0, 1.0);
    spacing.interact_size = vec2(36.0, 17.0);
    spacing.icon_width = 13.0;
    spacing.indent = 15.0;
    for (text, size) in [
        (TextStyle::Body, 12.0),
        (TextStyle::Button, 12.0),
        (TextStyle::Heading, 16.0),
    ] {
        let font = FontId::new(size, FontFamily::Proportional);
        style.text_styles.insert(text, font);
    }
    let font = FontId::new(12.0, FontFamily::Monospace);
    style.text_styles.insert(TextStyle::Monospace, font);
}

#[cfg(test)]
mod tests {
    use lumenark_services::theme::Palette;

    use super::*;

    #[test]
    fn test_themes_replace_each_other() {
        let ctx = Context::default();
        let theme = Theme {
            accent: [1, 2, 3],
            canvas: 200,
            density: Density::Compact,
            ..Theme::built_in(Palette::Light)
        };
        apply(&ctx, &theme);
        let style = ctx.style_of(egui::Theme::Light);
        assert_eq!(ctx.theme(), egui::Theme::Light);
        assert_eq!(style.visuals.selection.bg_fill, Color32::from_rgb(1, 2, 3));
        assert_eq!(style.spacing.interact_size.y, 17.0);
        assert_eq!(canvas_color(&ctx), Color32::from_gray(200));
        assert_eq!(canvas_text_color(&ctx), Color32::from_gray(0x11));
        assert_eq!(sized(&ctx, 2.0, 1.0), 1.0);

        apply(&ctx, &Theme::built_in(Palette::Nordic));
        let style = ctx.style_of(egui::Theme::Light);
        assert_eq!(style.spacing, Style::default().spacing);
        assert_eq!(style.text_styles, Style::default().text_styles);
        assert_eq!(sized(&ctx, 2.0, 1.0), 2.0);
    }
}
