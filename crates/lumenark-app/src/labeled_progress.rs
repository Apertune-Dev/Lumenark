//! Progress bars with a text inside that is readable on the filled and on the empty part.

use eframe::egui::{Color32, ProgressBar, Rect, Response, Role, TextStyle, Ui, WidgetInfo, vec2};

/// Space between the text and the ends of the bar.
const MARGIN: f32 = 8.0;

/// Show a bar with a text. It gets wider than `width` if the text needs more space.
///
/// `ProgressBar::text` has one color for the whole text, which is made for the filled part and
/// hard to read on the empty one. Here, the color changes where the filled part ends.
pub fn labeled_progress(ui: &mut Ui, share: f32, width: f32, text: String) -> Response {
    let share = share.clamp(0.0, 1.0);
    let font = TextStyle::Button.resolve(ui.style());
    let galley = ui
        .painter()
        .layout_no_wrap(text.clone(), font, Color32::PLACEHOLDER);
    let width = width.max(galley.size().x + 2.0 * MARGIN);
    let response = ui.add(ProgressBar::new(share).desired_width(width));
    response.widget_info(|| {
        let mut info = WidgetInfo::labeled(Role::ProgressIndicator, ui.is_enabled(), &text);
        info.value = Some((f64::from(share) * 100.0).floor());
        info
    });
    let rect = response.rect;
    if !ui.is_rect_visible(rect) {
        return response;
    }
    let at = rect.left_center() + vec2(MARGIN, -galley.size().y / 2.0);
    let (filled, empty) = parts(rect, share);
    let visuals = ui.visuals();
    for (part, color) in [
        (filled, visuals.selection.stroke.color),
        (empty, visuals.text_color()),
    ] {
        ui.painter()
            .with_clip_rect(part.intersect(ui.clip_rect()))
            .galley(at, galley.clone(), color);
    }
    response
}

/// The filled and the empty part of a bar. Its ends are round, so `egui` always fills at least a
/// circle.
fn parts(rect: Rect, share: f32) -> (Rect, Rect) {
    let filled = (rect.width() * share).max(rect.height());
    rect.split_left_right_at_x(rect.left() + filled)
}

#[cfg(test)]
mod tests {
    use eframe::egui::{Context, Pos2, RawInput, Shape, Vec2};
    use lumenark_services::theme::{Palette, Theme};

    use super::*;

    /// Show a bar once. Returns where it is, and the clip area and color of each text.
    fn show(ctx: &Context, share: f32, text: &str) -> (Rect, Vec<(Rect, Color32)>) {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::splat(600.0))),
            ..Default::default()
        };
        let mut rect = Rect::NOTHING;
        let mut output = ctx.run_ui(input, |ui| {
            rect = labeled_progress(ui, share, 160.0, text.to_string()).rect;
        });
        output.textures_delta.clear();
        let texts = output.shapes.iter().filter_map(|shape| match &shape.shape {
            Shape::Text(text) => Some((shape.clip_rect, text.fallback_color)),
            _ => None,
        });
        (rect, texts.collect())
    }

    #[test]
    fn test_text_is_readable_on_both_parts() {
        for palette in Palette::ALL {
            let ctx = Context::default();
            crate::theme::apply(&ctx, &Theme::built_in(palette));
            let (rect, texts) = show(&ctx, 0.5, "5987 of 11900");
            let [(filled, on_filled), (empty, on_empty)] = texts[..] else {
                panic!("{palette:?}: {texts:?}");
            };
            // Together they are the whole bar, without an overlap.
            assert_eq!(filled.left(), rect.left());
            assert_eq!(filled.right(), rect.center().x);
            assert_eq!(empty.left(), filled.right());
            assert_eq!(empty.right(), rect.right());
            let visuals = ctx.global_style().visuals.clone();
            for (text, background) in [
                (on_filled, visuals.selection.bg_fill),
                (on_empty, visuals.extreme_bg_color),
            ] {
                let difference = (text.intensity() - background.intensity()).abs();
                assert!(difference > 0.25, "{palette:?}: {difference}");
            }
        }
    }

    #[test]
    fn test_parts_at_the_ends() {
        let rect = Rect::from_min_size(Pos2::ZERO, vec2(160.0, 18.0));
        assert_eq!(parts(rect, 0.0).0.width(), 18.0);
        assert_eq!(parts(rect, 1.0).0, rect);
        assert_eq!(parts(rect, 1.0).1.width(), 0.0);
    }

    #[test]
    fn test_long_texts_fit() {
        let ctx = Context::default();
        assert_eq!(show(&ctx, 0.5, "1 of 2").0.width(), 160.0);
        assert!(show(&ctx, 0.5, &"long ".repeat(12)).0.width() > 200.0);
    }
}
