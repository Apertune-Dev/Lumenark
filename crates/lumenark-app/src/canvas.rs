//! Image canvas widget — displays the current image with zoom and pan.

use eframe::egui::{self, Color32, Rect, TextureId, Vec2, pos2, vec2};
use lumenark_image::View;

/// Part of the canvas an image fills when fitted.
const FIT_MARGIN: f32 = 0.95;

/// Zoom and pan of the central canvas.
pub struct ImageCanvas {
    /// Zoom factor (1.0 = fit to view).
    zoom: f32,
    /// Offset of the image center from the canvas center, in points.
    pan: Vec2,
}

impl Default for ImageCanvas {
    fn default() -> Self {
        Self {
            zoom: 1.0,
            pan: Vec2::ZERO,
        }
    }
}

impl ImageCanvas {
    /// Fit the image to the canvas.
    pub fn reset_view(&mut self) {
        *self = Self::default();
    }

    /// Show the canvas without an image.
    pub fn ui_empty(ui: &mut egui::Ui) {
        let area = ui.available_rect_before_wrap();
        ui.painter()
            .rect_filled(area, 0.0, ui.visuals().extreme_bg_color);
        ui.centered_and_justified(|ui| {
            ui.label(
                egui::RichText::new("No image loaded\n\nClick 'Open…' to import an image")
                    .weak()
                    .size(16.0),
            );
        });
    }

    /// Show an image of the given size.
    ///
    /// `render` is called with the visible part and returns the texture for it.
    pub fn ui(
        &mut self,
        ui: &mut egui::Ui,
        image_size: [u32; 2],
        render: impl FnOnce(View) -> Option<TextureId>,
    ) {
        self.ui_internal(ui, image_size, true, render);
    }

    /// Show an image without processing pan/zoom input. Used when an overlay
    /// tool (gradient handles, brush) needs exclusive pointer access.
    pub fn ui_no_input(
        &mut self,
        ui: &mut egui::Ui,
        image_size: [u32; 2],
        render: impl FnOnce(View) -> Option<TextureId>,
    ) {
        self.ui_internal(ui, image_size, false, render);
    }

    fn ui_internal(
        &mut self,
        ui: &mut egui::Ui,
        image_size: [u32; 2],
        handle_input: bool,
        render: impl FnOnce(View) -> Option<TextureId>,
    ) {
        let area = ui.available_rect_before_wrap();
        if handle_input {
            self.handle_input(ui, area);
        }

        let painter = ui.painter_at(area);
        painter.rect_filled(area, 0.0, ui.visuals().extreme_bg_color);

        let pixels_per_point = ui.ctx().pixels_per_point();
        let image_rect = self.image_rect(area, image_size);
        if let Some((visible, view)) = visible_part(area, image_rect, image_size, pixels_per_point)
            && let Some(texture) = render(view)
        {
            let whole_texture = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
            painter.image(texture, visible, whole_texture, Color32::WHITE);
        }

        let scale = image_rect.width() * pixels_per_point / image_size[0] as f32;
        painter.text(
            area.right_bottom() - vec2(60.0, 20.0),
            egui::Align2::CENTER_CENTER,
            zoom_label(scale, self.zoom == 1.0),
            egui::FontId::monospace(12.0),
            ui.visuals().weak_text_color(),
        );
    }

    /// Zoom with the scroll wheel, pan by dragging, reset with a double-click.
    fn handle_input(&mut self, ui: &egui::Ui, area: Rect) {
        let response = ui.interact(
            area,
            ui.scope_id().with("canvas"),
            egui::Sense::click_and_drag(),
        );
        if response.hovered() {
            let scroll = scrolled_points(ui, area);
            self.zoom = (self.zoom * (scroll * 0.001).exp()).clamp(0.1, 10.0);
        }
        if response.dragged() {
            self.pan += response.drag_delta();
        }
        if response.double_clicked() {
            self.reset_view();
        }
    }

    /// Where the whole image lies, including parts outside the canvas.
    fn image_rect(&self, area: Rect, [width, height]: [u32; 2]) -> Rect {
        let image = vec2(width as f32, height as f32);
        let fit = (area.width() / image.x).min(area.height() / image.y) * FIT_MARGIN;
        Rect::from_center_size(area.center() + self.pan, image * fit * self.zoom)
    }

    /// Convert a screen position to normalized image coordinates (0.0–1.0,
    /// origin top-left). Returns `None` if the point is outside the image.
    pub fn screen_to_image(
        &self,
        area: Rect,
        image_size: [u32; 2],
        pos: egui::Pos2,
    ) -> Option<[f32; 2]> {
        let rect = self.image_rect(area, image_size);
        if !rect.contains(pos) {
            return None;
        }
        let uv = (pos - rect.min) / rect.size();
        Some([uv.x, uv.y])
    }

    /// Convert normalized image coordinates (0.0–1.0) to a screen position.
    pub fn image_to_screen(&self, area: Rect, image_size: [u32; 2], uv: [f32; 2]) -> egui::Pos2 {
        let rect = self.image_rect(area, image_size);
        rect.min + vec2(uv[0] * rect.width(), uv[1] * rect.height())
    }

    /// The screen rectangle where the image is drawn.
    pub fn image_rect_pub(&self, area: Rect, image_size: [u32; 2]) -> Rect {
        self.image_rect(area, image_size)
    }
}

/// How far the user scrolled vertically since the last frame.
///
/// `egui` only offers a smoothed value, which arrives spread over about 0.1 seconds.
fn scrolled_points(ui: &egui::Ui, area: Rect) -> f32 {
    let line_height = ui.options(|options| options.input_options.line_scroll_speed);
    ui.input(|input| {
        let distances = input.events.iter().map(|event| match event {
            egui::Event::MouseWheel { unit, delta, .. } => match unit {
                egui::MouseWheelUnit::Point => delta.y,
                egui::MouseWheelUnit::Line => delta.y * line_height,
                egui::MouseWheelUnit::Page => delta.y * area.height(),
            },
            _ => 0.0,
        });
        distances.sum()
    })
}

/// The visible part of an image, aligned to screen pixels: where to draw it, and
/// what to render. `None` if nothing is visible.
fn visible_part(
    area: Rect,
    image_rect: Rect,
    image_size: [u32; 2],
    pixels_per_point: f32,
) -> Option<(Rect, View)> {
    let visible = area.intersect(image_rect) * pixels_per_point;
    let (min, max) = (visible.min.round(), visible.max.round());
    let output = max - min;
    if output.x < 1.0 || output.y < 1.0 {
        return None;
    }

    // Image pixels per screen pixel.
    let step = vec2(
        image_size[0] as f32 / (image_rect.width() * pixels_per_point),
        image_size[1] as f32 / (image_rect.height() * pixels_per_point),
    );
    let origin = (min - image_rect.min * pixels_per_point) * step;
    let size = output * step;
    let view = View {
        origin: origin.into(),
        size: size.into(),
        output: [output.x as u32, output.y as u32],
        full_detail: false,
    };
    Some((Rect::from_min_max(min, max) / pixels_per_point, view))
}

/// Text for the current zoom. `scale` is screen pixels per image pixel.
fn zoom_label(scale: f32, is_fit: bool) -> String {
    let percent = scale * 100.0;
    if is_fit {
        format!("Fit {percent:.0}%")
    } else {
        format!("{percent:.0}%")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AREA: Rect = Rect {
        min: pos2(10.0, 50.0),
        max: pos2(1010.0, 650.0),
    };
    const IMAGE: [u32; 2] = [8000, 6000];

    fn assert_close(actual: [f32; 2], expected: [f32; 2]) {
        for (a, e) in actual.iter().zip(expected) {
            assert!((a - e).abs() < 0.1, "{actual:?} is not {expected:?}");
        }
    }

    #[test]
    fn test_scrolling_zooms_without_delay() {
        let ctx = egui::Context::default();
        let mut canvas = ImageCanvas::default();
        let mut frame = |events| {
            let input = egui::RawInput {
                screen_rect: Some(AREA),
                events,
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                egui::CentralPanel::default().show(ui, |ui| canvas.ui(ui, IMAGE, |_| None));
            });
            output.textures_delta.clear(); // `egui` panics if they are dropped unused
            canvas.zoom
        };
        frame(vec![egui::Event::PointerMoved(AREA.center())]);
        assert_eq!(frame(vec![]), 1.0);

        let zoomed = frame(vec![egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: vec2(0.0, 100.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
            modifiers: egui::Modifiers::NONE,
        }]);
        assert!((zoomed - 0.1_f32.exp()).abs() < 1e-4);
        assert_eq!(frame(vec![]), zoomed, "nothing follows later");
    }

    #[test]
    fn test_zoom_label_shows_real_scale() {
        assert_eq!(zoom_label(0.11, true), "Fit 11%");
        assert_eq!(zoom_label(1.0, false), "100%");
    }

    #[test]
    fn test_fitted_image_is_rendered_whole_at_screen_size() {
        let rect = ImageCanvas::default().image_rect(AREA, IMAGE);
        let (drawn, view) = visible_part(AREA, rect, IMAGE, 2.0).unwrap();

        // 95% of 600 points at 2 pixels per point.
        assert_eq!(view.output, [1520, 1140]);
        assert_close(view.origin, [0.0, 0.0]);
        assert_close(view.size, [8000.0, 6000.0]);
        assert_eq!(drawn.center(), AREA.center());
    }

    #[test]
    fn test_only_the_visible_part_is_rendered() {
        // One image pixel per screen pixel, showing the top left corner.
        let rect = Rect::from_min_size(AREA.min, vec2(8000.0, 6000.0));
        let (drawn, view) = visible_part(AREA, rect, IMAGE, 1.0).unwrap();
        assert_eq!(drawn, AREA);
        assert_eq!(view.output, [1000, 600]);
        assert_close(view.origin, [0.0, 0.0]);
        assert_close(view.size, [1000.0, 600.0]);

        // Moved so that image pixel (300, 200) is in the corner.
        let rect = rect.translate(vec2(-300.0, -200.0));
        let (_, view) = visible_part(AREA, rect, IMAGE, 1.0).unwrap();
        assert_close(view.origin, [300.0, 200.0]);
    }

    #[test]
    fn test_drawn_area_is_aligned_to_screen_pixels() {
        let rect = Rect::from_min_size(pos2(20.3, 60.7), vec2(400.2, 300.15));
        let (drawn, view) = visible_part(AREA, rect, IMAGE, 1.25).unwrap();
        for side in [drawn.min.x, drawn.min.y, drawn.max.x, drawn.max.y] {
            let pixel = side * 1.25;
            assert!((pixel - pixel.round()).abs() < 1e-3);
        }
        assert_eq!(view.output[0] as f32, (drawn.width() * 1.25).round());
    }

    #[test]
    fn test_image_outside_the_canvas_is_not_rendered() {
        let rect = Rect::from_min_size(pos2(2000.0, 0.0), vec2(400.0, 300.0));
        assert!(visible_part(AREA, rect, IMAGE, 1.0).is_none());
    }

    #[test]
    fn test_screen_to_image_roundtrip() {
        let canvas = ImageCanvas::default();
        let rect = canvas.image_rect_pub(AREA, IMAGE);

        // Center of the image should map to [0.5, 0.5].
        let center_uv = canvas.screen_to_image(AREA, IMAGE, rect.center()).unwrap();
        assert_close(center_uv, [0.5, 0.5]);

        // Top-left corner should map to [0.0, 0.0].
        let tl_uv = canvas.screen_to_image(AREA, IMAGE, rect.min).unwrap();
        assert_close(tl_uv, [0.0, 0.0]);

        // Bottom-right corner should map to [1.0, 1.0].
        let br_uv = canvas.screen_to_image(AREA, IMAGE, rect.max).unwrap();
        assert_close(br_uv, [1.0, 1.0]);

        // Roundtrip: image → screen → image.
        let uv = [0.3, 0.7];
        let screen = canvas.image_to_screen(AREA, IMAGE, uv);
        let back = canvas.screen_to_image(AREA, IMAGE, screen).unwrap();
        assert_close(back, uv);
    }

    #[test]
    fn test_screen_to_image_outside_returns_none() {
        let canvas = ImageCanvas::default();
        // Far outside the canvas area.
        assert!(
            canvas
                .screen_to_image(AREA, IMAGE, pos2(-500.0, -500.0))
                .is_none()
        );
        assert!(
            canvas
                .screen_to_image(AREA, IMAGE, pos2(5000.0, 5000.0))
                .is_none()
        );
    }
}
