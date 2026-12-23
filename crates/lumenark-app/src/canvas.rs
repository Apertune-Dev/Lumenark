//! Image canvas widget — displays the current image with zoom and pan.

use eframe::egui::{self, Color32, Rect, TextureId, Vec2, pos2, vec2};
use lumenark_image::View;

/// Part of the canvas an image fills when fitted.
const FIT_MARGIN: f32 = 0.95;
const ZOOM_RANGE: std::ops::RangeInclusive<f32> = 0.1..=10.0;
/// Factor by which the zoom buttons change the size.
const ZOOM_STEP: f32 = 1.25;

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

    /// Show the canvas without an image. Returns whether the user wants to choose one.
    pub fn ui_empty(ui: &mut egui::Ui) -> bool {
        let area = ui.available_rect_before_wrap();
        ui.painter()
            .rect_filled(area, 0.0, ui.visuals().extreme_bg_color);
        ui.vertical_centered(|ui| {
            ui.add_space(area.height() * 0.4);
            ui.label(egui::RichText::new("No photo is open").weak().size(16.0));
            ui.add_space(8.0);
            ui.button("Choose one in the library").clicked()
        })
        .inner
    }

    /// Show an image of the given size.
    ///
    /// `render` is called with the visible part and returns the texture for it.
    /// Widgets added on top afterwards get clicks and drags first.
    pub fn ui(
        &mut self,
        ui: &mut egui::Ui,
        image_size: [u32; 2],
        render: impl FnOnce(View) -> Option<TextureId>,
    ) {
        let area = ui.available_rect_before_wrap();
        self.handle_input(ui, area);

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
    }

    /// Show the zoom and buttons to change it in a corner of the canvas. Call this
    /// last, so that nothing on the canvas takes the clicks.
    pub fn ui_zoom(&mut self, ui: &mut egui::Ui, area: Rect, image_size: [u32; 2]) {
        let pixels = self.image_rect(area, image_size).width() * ui.ctx().pixels_per_point();
        let label = zoom_label(pixels / image_size[0] as f32, self.zoom == 1.0);

        let corner = Rect::from_min_max(area.right_bottom() - vec2(180.0, 32.0), area.max);
        let layout = egui::Layout::right_to_left(egui::Align::Center);
        let builder = egui::UiBuilder::new()
            .max_rect(corner.shrink(6.0))
            .layout(layout);
        ui.scope_builder(builder, |ui| {
            let (min, max) = (*ZOOM_RANGE.start(), *ZOOM_RANGE.end());
            let button = |text| egui::Button::new(text).min_size(vec2(22.0, 0.0));
            if ui
                .add_enabled(self.zoom < max, button("+"))
                .on_hover_text("Zoom in (scroll wheel)")
                .clicked()
            {
                self.zoom_by(ZOOM_STEP);
            }
            let text = egui::RichText::new(label).monospace();
            if ui
                .button(text)
                .on_hover_text("Fit to window (double-click the photo)")
                .clicked()
            {
                self.reset_view();
            }
            if ui
                .add_enabled(self.zoom > min, button("−"))
                .on_hover_text("Zoom out (scroll wheel)")
                .clicked()
            {
                self.zoom_by(1.0 / ZOOM_STEP);
            }
        });
    }

    /// Change the size and keep what is in the center of the canvas there.
    fn zoom_by(&mut self, factor: f32) {
        let zoom = (self.zoom * factor).clamp(*ZOOM_RANGE.start(), *ZOOM_RANGE.end());
        self.pan *= zoom / self.zoom;
        self.zoom = zoom;
    }

    /// Zoom with the scroll wheel, pan by dragging, reset with a double-click.
    fn handle_input(&mut self, ui: &egui::Ui, area: Rect) {
        let response = ui.interact(
            area,
            ui.scope_id().with("canvas"),
            egui::Sense::click_and_drag(),
        );
        // Not `hovered`, which is false below the handles and tools for masks.
        if ui.rect_contains_pointer(area) {
            let scroll = scrolled_points(ui, area);
            self.zoom =
                (self.zoom * (scroll * 0.001).exp()).clamp(*ZOOM_RANGE.start(), *ZOOM_RANGE.end());
        }
        if response.dragged() {
            self.pan += response.drag_delta();
        }
        if response.double_clicked() {
            self.reset_view();
        }
    }

    /// Where the whole image lies, including parts outside the canvas.
    pub fn image_rect(&self, area: Rect, [width, height]: [u32; 2]) -> Rect {
        let image = vec2(width as f32, height as f32);
        let fit = (area.width() / image.x).min(area.height() / image.y) * FIT_MARGIN;
        Rect::from_center_size(area.center() + self.pan, image * fit * self.zoom)
    }

    /// Move the image on the screen.
    pub fn pan_by(&mut self, offset: Vec2) {
        self.pan += offset;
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
    fn test_zoom_buttons_keep_the_center() {
        let mut canvas = ImageCanvas::default();
        canvas.pan_by(vec2(80.0, -30.0));
        let center_on_image = |canvas: &ImageCanvas| {
            let rect = canvas.image_rect(AREA, IMAGE);
            ((AREA.center() - rect.min) / rect.size()).into()
        };
        let before: [f32; 2] = center_on_image(&canvas);
        for factor in [ZOOM_STEP, ZOOM_STEP, 1.0 / ZOOM_STEP, 1000.0] {
            canvas.zoom_by(factor);
            assert_close(center_on_image(&canvas), before);
        }
        assert_eq!(canvas.zoom, 10.0);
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
}
