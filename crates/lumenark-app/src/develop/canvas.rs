//! Image canvas widget — displays the current image with zoom.

use eframe::egui::{self, Color32, Pos2, Rect, Vec2, pos2, vec2};
use lumenark_core::Enlargement;
use lumenark_image::View;

use crate::develop::preview::Frame;
use crate::localization::{Localizer, MessageArgs, MessageId};
use crate::pen;
use crate::theme;

/// Part of the canvas an image fills when fitted.
const FIT_MARGIN: f32 = 0.95;
const ZOOM_RANGE: std::ops::RangeInclusive<f32> = 0.1..=10.0;
/// Factor by which the zoom buttons change the size.
const ZOOM_STEP: f32 = 1.25;

/// Zoom level of a canvas with an image, which is centered unless it can be moved.
pub struct ImageCanvas {
    /// Zoom factor (1.0 = fit to view).
    zoom: f32,
    /// How far the user moved the image, as fractions of its size.
    pan: Vec2,
    /// Whether the image fills the canvas without a margin, and every drag moves it. Otherwise, only
    /// the middle button does.
    pub is_full: bool,
    /// Whether fingers move and zoom the image, instead of using what is above it.
    pub fingers_move: bool,
    /// The closest zoom factor.
    most_zoom: f32,
    /// Divider position for before/after compare, as a fraction of the image
    /// width (0.0 = left edge, 1.0 = right edge). `None` when compare is off.
    pub compare_position: Option<f32>,
}

impl Default for ImageCanvas {
    fn default() -> Self {
        Self {
            zoom: 1.0,
            pan: Vec2::ZERO,
            is_full: false,
            fingers_move: false,
            most_zoom: *ZOOM_RANGE.end(),
            compare_position: None,
        }
    }
}

impl ImageCanvas {
    /// A canvas without a margin, on which the image can be moved.
    pub fn full() -> Self {
        Self {
            is_full: true,
            ..Self::default()
        }
    }

    /// Fit the image to the canvas.
    pub fn reset_view(&mut self) {
        self.zoom = 1.0;
        self.pan = Vec2::ZERO;
    }

    /// Allow such a close look at an image that edits enlarge that each of its new pixels can be seen, however large it
    /// is.
    /// `image_size` is without the enlargement.
    pub fn set_enlargement(
        &mut self,
        enlargement: Option<Enlargement>,
        ctx: &egui::Context,
        area: Rect,
        image_size: [u32; 2],
    ) {
        /// Screen pixels for each new pixel.
        const CLOSEST: f32 = 2.0;

        let usual = *ZOOM_RANGE.end();
        self.most_zoom = enlargement.map_or(usual, |enlargement| {
            let fitting = self.fitting_rect(area, image_size).width() * ctx.pixels_per_point();
            let enlarged = enlargement.enlarged(image_size)[0] as f32;
            usual.max(CLOSEST * enlarged / fitting.max(1.0))
        });
    }

    /// What is closer already stays, so that turning an enlargement off shows the same part without it.
    fn limited(&self, zoom: f32) -> f32 {
        zoom.clamp(*ZOOM_RANGE.start(), self.most_zoom.max(self.zoom))
    }

    /// The zoom factor, and how far the image was moved, for another canvas.
    pub fn view(&self) -> (f32, Vec2) {
        (self.zoom, self.pan)
    }

    /// Show the same part as another canvas, also if only its photo is enlarged and can be seen so closely.
    pub fn set_view(&mut self, (zoom, pan): (f32, Vec2)) {
        self.zoom = zoom.max(*ZOOM_RANGE.start());
        self.pan = pan;
    }

    /// Show the canvas without an image. Returns whether the user wants to choose one.
    pub fn ui_empty(ui: &mut egui::Ui, localization: &Localizer) -> bool {
        let area = ui.available_rect_before_wrap();
        ui.painter()
            .rect_filled(area, 0.0, theme::canvas_color(ui.ctx()));
        ui.vertical_centered(|ui| {
            ui.add_space(area.height() * 0.4);
            let color = theme::canvas_text_color(ui.ctx());
            let text = egui::RichText::new(localization.text(MessageId::DevelopNoPhotoOpen));
            ui.label(text.color(color).size(16.0));
            ui.add_space(8.0);
            ui.button(localization.text(MessageId::DevelopCanvasChooseInLibrary))
                .clicked()
        })
        .inner
    }

    /// Show an image of the given size.
    ///
    /// `render` is called with the visible part and returns what to draw for it.
    /// Widgets added on top afterwards get clicks and drags first. Returns where the user
    /// clicked, if nothing else took the click.
    pub fn ui(
        &mut self,
        ui: &mut egui::Ui,
        image_size: [u32; 2],
        render: impl FnOnce(View) -> Option<Frame>,
    ) -> Option<Pos2> {
        let area = ui.available_rect_before_wrap();
        let clicked = self.handle_input(ui, area, image_size);

        let painter = ui.painter_at(area);
        painter.rect_filled(area, 0.0, theme::canvas_color(ui.ctx()));

        let pixels_per_point = ui.ctx().pixels_per_point();
        let image_rect = self.image_rect(area, image_size);
        if let Some((visible, view)) = visible_part(area, image_rect, image_size, pixels_per_point)
            && let Some(frame) = render(view)
        {
            let whole_texture = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
            let place = frame.place(visible, view, image_size);
            painter.image(frame.texture, place, whole_texture, Color32::WHITE);
        }
        clicked
    }

    /// Show an image with a before/after comparison divider.
    ///
    /// The left side of the divider shows the unedited photo (`render_before`),
    /// the right side shows the edited photo (`render_after`). The divider can
    /// be dragged horizontally. `self.compare_position` stores the divider
    /// position as a fraction of the image width; it must be `Some` for this
    /// method to draw the comparison.
    pub fn ui_compare(
        &mut self,
        ui: &mut egui::Ui,
        image_size: [u32; 2],
        render_after: impl FnOnce(View) -> Option<Frame>,
        render_before: impl FnOnce(View) -> Option<Frame>,
    ) -> Option<Pos2> {
        let area = ui.available_rect_before_wrap();
        let clicked = self.handle_input(ui, area, image_size);

        let painter = ui.painter_at(area);
        painter.rect_filled(area, 0.0, theme::canvas_color(ui.ctx()));

        let pixels_per_point = ui.ctx().pixels_per_point();
        let image_rect = self.image_rect(area, image_size);
        let Some(position) = self.compare_position else {
            return clicked;
        };

        if let Some((visible, view)) = visible_part(area, image_rect, image_size, pixels_per_point)
        {
            let whole_texture = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
            let divider_x = image_rect.left() + image_rect.width() * position;

            // Edited photo on the right of the divider.
            if let Some(frame) = render_after(view) {
                let clip = Rect::from_min_max(pos2(divider_x, visible.min.y), visible.max);
                let painter = painter.with_clip_rect(clip.intersect(area));
                let place = frame.place(visible, view, image_size);
                painter.image(frame.texture, place, whole_texture, Color32::WHITE);
            }

            // Unedited photo on the left of the divider.
            if let Some(frame) = render_before(view) {
                let clip = Rect::from_min_max(visible.min, pos2(divider_x, visible.max.y));
                let painter = painter.with_clip_rect(clip.intersect(area));
                let place = frame.place(visible, view, image_size);
                painter.image(frame.texture, place, whole_texture, Color32::WHITE);
            }
        }

        self.ui_compare_divider(ui, area, image_rect, position);
        clicked
    }

    /// Draw the draggable divider line and handle for before/after compare.
    fn ui_compare_divider(
        &mut self,
        ui: &mut egui::Ui,
        area: Rect,
        image_rect: Rect,
        position: f32,
    ) {
        let divider_x = image_rect.left() + image_rect.width() * position;
        let top = image_rect.top().max(area.top());
        let bottom = image_rect.bottom().min(area.bottom());
        if top >= bottom {
            return;
        }

        let painter = ui.painter_at(area);
        let line_color = ui.visuals().text_color();

        // The vertical divider line.
        painter.line_segment(
            [pos2(divider_x, top), pos2(divider_x, bottom)],
            egui::Stroke::new(2.0, line_color),
        );

        // A round handle in the middle, with left/right arrows.
        let center = pos2(divider_x, (top + bottom) / 2.0);
        let handle_radius = 14.0;
        painter.circle_filled(center, handle_radius, ui.visuals().window_fill());
        painter.circle_stroke(center, handle_radius, egui::Stroke::new(2.0, line_color));
        let arrow = egui::Stroke::new(2.0, line_color);
        // Left arrow.
        painter.line_segment([center + vec2(-3.0, -5.0), center + vec2(-8.0, 0.0)], arrow);
        painter.line_segment([center + vec2(-8.0, 0.0), center + vec2(-3.0, 5.0)], arrow);
        // Right arrow.
        painter.line_segment([center + vec2(3.0, -5.0), center + vec2(8.0, 0.0)], arrow);
        painter.line_segment([center + vec2(8.0, 0.0), center + vec2(3.0, 5.0)], arrow);

        // Drag handling: detect drags near the divider line.
        let handle_rect = Rect::from_center_size(center, vec2(handle_radius * 4.0, bottom - top));
        let response = ui.interact(
            handle_rect,
            ui.scope_id().with("compare_divider"),
            egui::Sense::drag(),
        );
        if response.dragged()
            && let Some(pointer) = response.interact_pointer_pos()
            && image_rect.width() > 0.0
        {
            let new_position =
                ((pointer.x - image_rect.left()) / image_rect.width()).clamp(0.0, 1.0);
            self.compare_position = Some(new_position);
        }
        if response.hovered() || response.dragged() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
        }
    }

    /// Show the zoom and buttons to change it in a corner of the canvas, with the
    /// button hints and the zoom wording from the active catalog. Call this
    /// last, so that nothing on the canvas takes the clicks.
    pub fn ui_zoom_localized(
        &mut self,
        ui: &mut egui::Ui,
        localization: &Localizer,
        area: Rect,
        image_size: [u32; 2],
    ) {
        self.ui_zoom_impl(ui, area, image_size, localization);
    }

    fn ui_zoom_impl(
        &mut self,
        ui: &mut egui::Ui,
        area: Rect,
        image_size: [u32; 2],
        localization: &Localizer,
    ) {
        let corner = Rect::from_min_max(area.right_bottom() - vec2(150.0, 32.0), area.max);
        // Buttons only take clicks, so that the brush below would paint while they are pressed.
        let id = ui.scope_id().with("below zoom");
        ui.interact(corner, id, egui::Sense::click_and_drag());
        let layout = egui::Layout::right_to_left(egui::Align::Center);
        let builder = egui::UiBuilder::new()
            .max_rect(corner.shrink(6.0))
            .layout(layout);
        ui.scope_builder(builder, |ui| {
            self.ui_zoom_buttons_impl(ui, area, image_size, localization)
        });
    }

    /// Show the zoom buttons with their hints from the active catalog.
    pub fn ui_zoom_buttons_localized(
        &mut self,
        ui: &mut egui::Ui,
        localization: &Localizer,
        area: Rect,
        image_size: [u32; 2],
    ) {
        self.ui_zoom_buttons_impl(ui, area, image_size, localization);
    }

    fn ui_zoom_buttons_impl(
        &mut self,
        ui: &mut egui::Ui,
        area: Rect,
        image_size: [u32; 2],
        localization: &Localizer,
    ) {
        let (label, zoom_in, fit, zoom_out) = (
            self.zoom_text(localization, ui.ctx(), area, image_size),
            localization.text(MessageId::DevelopCanvasZoomInHint),
            localization.text(MessageId::DevelopCanvasFitHint),
            localization.text(MessageId::DevelopCanvasZoomOutHint),
        );
        let (min, max) = (*ZOOM_RANGE.start(), self.most_zoom);
        let button = |text| egui::Button::new(text).min_size(vec2(22.0, 0.0));
        if ui
            .add_enabled(self.zoom < max, button("+"))
            .on_hover_text(zoom_in)
            .clicked()
        {
            self.zoom_by(ZOOM_STEP);
        }
        let text = egui::RichText::new(label).monospace();
        if ui.button(text).on_hover_text(fit).clicked() {
            self.reset_view();
        }
        if ui
            .add_enabled(self.zoom > min, button("−"))
            .on_hover_text(zoom_out)
            .clicked()
        {
            self.zoom_by(1.0 / ZOOM_STEP);
        }
    }

    /// The zoom as it is shown to the user, in the active catalog.
    pub fn zoom_text(
        &self,
        localization: &Localizer,
        ctx: &egui::Context,
        area: Rect,
        image_size: [u32; 2],
    ) -> String {
        zoom_label_localized(
            localization,
            self.zoom_scale(ctx, area, image_size),
            self.zoom == 1.0,
        )
    }

    /// Screen pixels per image pixel at the current zoom.
    fn zoom_scale(&self, ctx: &egui::Context, area: Rect, image_size: [u32; 2]) -> f32 {
        let pixels = self.image_rect(area, image_size).width() * ctx.pixels_per_point();
        pixels / image_size[0] as f32
    }

    /// Change the zoom level. What is in the middle of the canvas stays there.
    pub(crate) fn zoom_by(&mut self, factor: f32) {
        self.zoom = self.limited(self.zoom * factor);
    }

    /// Zoom with the scroll wheel, reset with a double-click, and move the image if that is
    /// possible.
    fn handle_input(&mut self, ui: &egui::Ui, area: Rect, image_size: [u32; 2]) -> Option<Pos2> {
        let sense = if self.is_full {
            egui::Sense::click_and_drag()
        } else {
            egui::Sense::click()
        };
        let response = ui.interact(area, ui.scope_id().with("canvas"), sense);
        // Works above the handles and tools for masks as well, which use the first button.
        let has_middle = |i: &egui::InputState| {
            i.pointer.middle_down() && i.pointer.press_origin().is_some_and(|at| area.contains(at))
        };
        let is_above = ui.rect_contains_pointer(area) || response.dragged();
        let has_fingers = self.fingers_move && pen::is_finger(ui.ctx());
        let moved = if has_fingers {
            self.follow_fingers(ui, area, image_size)
        } else if is_above && ui.input(has_middle) {
            ui.input(|i| i.pointer.delta())
        } else if response.dragged() {
            response.drag_delta()
        } else {
            Vec2::ZERO
        };
        if moved != Vec2::ZERO {
            // Starts from where it is shown, so that dragging back works at once.
            let shown = self.image_rect(area, image_size);
            let center = shown.center() + moved - area.center();
            self.pan = center / shown.size().max(Vec2::splat(1.0));
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        }
        // Not `hovered`, which is false below the handles and tools for masks.
        if ui.rect_contains_pointer(area) {
            let scroll = scrolled_points(ui, area);
            self.zoom_by((scroll * 0.001).exp());
        }
        if response.double_clicked() {
            self.reset_view();
        }
        response
            .interact_pointer_pos()
            .filter(|_| response.clicked())
    }

    /// Zoom with two fingers. What is between them stays there. Returns how far they moved.
    fn follow_fingers(&mut self, ui: &egui::Ui, area: Rect, image_size: [u32; 2]) -> Vec2 {
        let is_inside =
            |i: &egui::InputState| i.pointer.press_origin().is_some_and(|at| area.contains(at));
        if !ui.input(is_inside) {
            return Vec2::ZERO;
        }
        let Some(touch) = ui.input(egui::InputState::multi_touch) else {
            // The pointer jumps to where the first finger touches.
            return ui.input(|i| {
                let is_new = i.pointer.primary_pressed();
                if is_new {
                    Vec2::ZERO
                } else {
                    i.pointer.delta()
                }
            });
        };
        let before = self.image_rect(area, image_size);
        let from_center = touch.center_pos - touch.translation_delta - before.center();
        self.zoom_by(touch.zoom_delta);
        let after = self.image_rect(area, image_size);
        let growth = after.width() / before.width();
        let wanted = before.center() + from_center * (1.0 - growth) + touch.translation_delta;
        wanted - after.center()
    }

    /// Where an image lies that is neither enlarged nor moved.
    pub fn fitting_rect(&self, area: Rect, image_size: [u32; 2]) -> Rect {
        let canvas = Self {
            is_full: self.is_full,
            ..Self::default()
        };
        canvas.image_rect(area, image_size)
    }

    /// Where the whole image lies, including parts outside the canvas.
    /// The image is centered, unless it is larger than the canvas and was moved.
    pub fn image_rect(&self, area: Rect, [width, height]: [u32; 2]) -> Rect {
        let image = vec2(width as f32, height as f32);
        let margin = if self.is_full { 1.0 } else { FIT_MARGIN };
        let fit = (area.width() / image.x).min(area.height() / image.y) * margin;
        let size = image * fit * self.zoom;
        // The background is only visible where the image is too small.
        let limit = ((size - area.size()) / 2.0).max(Vec2::ZERO);
        let offset = (self.pan * size).clamp(-limit, limit);
        Rect::from_center_size(area.center() + offset, size)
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

/// Text for the current zoom, in the active catalog. `scale` is screen pixels
/// per image pixel. The numeric readout is formatted in Rust and passed as a
/// raw argument, so it stays byte-identical; the catalog supplies the wording.
fn zoom_label_localized(localization: &Localizer, scale: f32, is_fit: bool) -> String {
    let percent = format!("{:.0}", scale * 100.0);
    let kind = if is_fit { "fit" } else { "scale" };
    let args = MessageArgs::new()
        .with("kind", kind)
        .with("percent", percent.as_str());
    localization.format(MessageId::DevelopCanvasZoom, &args)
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
    fn test_pixels_of_enlarged_images_can_be_seen() {
        let ctx = egui::Context::default();
        let mut canvas = ImageCanvas::default();
        canvas.zoom_by(1000.0);
        assert!(canvas.zoom_scale(&ctx, AREA, IMAGE) < 1.0);
        let enlargement = Enlargement {
            times: 4,
            ..Enlargement::default()
        };
        canvas.set_enlargement(Some(enlargement), &ctx, AREA, IMAGE);
        assert_eq!(canvas.zoom, 10.0, "the view stays");
        canvas.zoom_by(1000.0);
        let scale = canvas.zoom_scale(&ctx, AREA, enlargement.enlarged(IMAGE));
        assert!((scale - 2.0).abs() < 0.01, "{scale}");
        let closest = canvas.zoom;
        canvas.set_enlargement(None, &ctx, AREA, IMAGE);
        canvas.zoom_by(2.0);
        assert_eq!(canvas.zoom, closest, "the same part stays visible");
        let mut compared = ImageCanvas::default();
        compared.set_view(canvas.view());
        assert_eq!(compared.view(), canvas.view());
        canvas.reset_view();
        canvas.zoom_by(1000.0);
        assert_eq!(canvas.zoom, 10.0);
        // Small images can be seen as closely as before.
        canvas.set_enlargement(Some(enlargement), &ctx, AREA, [40, 30]);
        canvas.zoom_by(1000.0);
        assert_eq!(canvas.zoom, 10.0);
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
    fn test_two_fingers_zoom_and_move_the_image() {
        let ctx = egui::Context::default();
        let mut canvas = ImageCanvas::full();
        canvas.fingers_move = true;
        canvas.zoom_by(2.0);
        crate::pen::tests::use_fingers(&ctx);
        let mut frame = |events| {
            let input = egui::RawInput {
                screen_rect: Some(AREA),
                events,
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                let panel = egui::CentralPanel::default().frame(egui::Frame::NONE);
                panel.show(ui, |ui| canvas.ui(ui, IMAGE, |_| None));
            });
            output.textures_delta.clear(); // `egui` panics if they are dropped unused
            canvas.image_rect(AREA, IMAGE)
        };
        let touch = |id, phase, pos| egui::Event::Touch {
            device_id: egui::TouchDeviceId(1),
            id: egui::TouchId(id),
            phase,
            pos,
            force: None,
        };
        let press = |pos| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        };
        let (start, moved) = (egui::TouchPhase::Start, egui::TouchPhase::Move);
        let [a, b] = [pos2(400.0, 300.0), pos2(500.0, 300.0)];
        // The pointer comes from somewhere else, which must not move the image.
        frame(vec![egui::Event::PointerMoved(pos2(900.0, 600.0))]);
        let first = frame(vec![
            touch(1, start, a),
            egui::Event::PointerMoved(a),
            press(a),
        ]);
        assert_eq!(first.center(), AREA.center());
        // One finger.
        let a = a + vec2(20.0, 10.0);
        let second = frame(vec![touch(1, moved, a), egui::Event::PointerMoved(a)]);
        assert!((second.center() - first.center() - vec2(20.0, 10.0)).length() < 0.1);
        // Two fingers, whose middle moves while they go apart.
        let before = frame(vec![touch(2, start, b)]);
        let middle = a + (b - a) / 2.0;
        let on_image = |rect: Rect, at: Pos2| (at - rect.min) / rect.size();
        let held = on_image(before, middle);
        let by = vec2(15.0, 5.0);
        let (a, b) = (a + (a - b) * 0.1 + by, b + (b - a) * 0.1 + by);
        let after = frame(vec![
            touch(1, moved, a),
            egui::Event::PointerMoved(a),
            touch(2, moved, b),
        ]);
        assert!((after.width() / before.width() - 1.2).abs() < 0.01);
        let now = on_image(after, middle + by);
        assert!((now - held).length() < 0.001, "{now} is not {held}");
    }

    #[test]
    fn test_middle_button_moves_the_image() {
        let ctx = egui::Context::default();
        let mut canvas = ImageCanvas::default();
        canvas.zoom_by(2.0);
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
            canvas.image_rect(AREA, IMAGE).center() - AREA.center()
        };
        let start = AREA.center();
        for (button, expected) in [
            (egui::PointerButton::Primary, Vec2::ZERO),
            (egui::PointerButton::Middle, vec2(30.0, -20.0)),
        ] {
            let press = |pos, pressed| egui::Event::PointerButton {
                pos,
                button,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            frame(vec![egui::Event::PointerMoved(start)]);
            frame(vec![press(start, true)]);
            let end = start + vec2(30.0, -20.0);
            let moved = frame(vec![egui::Event::PointerMoved(end)]);
            // The panel around the canvas has a margin, which changes the scale a little.
            assert!((moved - expected).length() < 1.5, "{moved:?} {button:?}");
            frame(vec![press(end, false)]);
        }
    }

    #[test]
    fn test_zoom_keeps_image_centered() {
        let mut canvas = ImageCanvas::default();
        for factor in [ZOOM_STEP, ZOOM_STEP, 1.0 / ZOOM_STEP, 1000.0] {
            canvas.zoom_by(factor);
            let rect = canvas.image_rect(AREA, IMAGE);
            // The image center must always match the canvas center.
            assert_close(
                [rect.center().x, rect.center().y],
                [AREA.center().x, AREA.center().y],
            );
        }
        assert_eq!(canvas.zoom, 10.0);
    }

    #[test]
    fn test_moved_image_covers_the_canvas() {
        let mut canvas = ImageCanvas {
            pan: vec2(0.3, -9.0),
            ..ImageCanvas::full()
        };
        // It fits into the canvas, so there is nothing to see elsewhere.
        assert_eq!(canvas.image_rect(AREA, IMAGE).center(), AREA.center());
        assert_eq!(canvas.image_rect(AREA, IMAGE).height(), AREA.height());

        canvas.zoom = 4.0;
        let rect = canvas.image_rect(AREA, IMAGE);
        assert_close(
            [rect.center().x - AREA.center().x, 0.0],
            [0.3 * 3200.0, 0.0],
        );
        assert_eq!(rect.bottom(), AREA.bottom());
        // The same part stays in the middle.
        canvas.zoom = 8.0;
        let rect = canvas.image_rect(AREA, IMAGE);
        assert_close(
            [rect.center().x - AREA.center().x, 0.0],
            [0.3 * 6400.0, 0.0],
        );

        canvas.reset_view();
        assert_eq!(canvas.image_rect(AREA, IMAGE).center(), AREA.center());
    }

    #[test]
    fn test_zoom_label_shows_real_scale() {
        let localization = Localizer::bootstrap();
        // The localized wording is byte-identical to the previous raw labels.
        assert_eq!(zoom_label_localized(&localization, 0.11, true), "Fit 11%");
        assert_eq!(zoom_label_localized(&localization, 1.0, false), "100%");
        // The numeric readout keeps its previous rounding, also at .5.
        assert_eq!(zoom_label_localized(&localization, 0.125, false), "12%");
    }

    #[test]
    fn exact_english_for_the_zoom_hints() {
        let localization = Localizer::bootstrap();
        for (id, expected) in [
            (MessageId::DevelopCanvasZoomInHint, "Zoom in (scroll wheel)"),
            (
                MessageId::DevelopCanvasFitHint,
                "Fit to window (double-click the photo)",
            ),
            (
                MessageId::DevelopCanvasZoomOutHint,
                "Zoom out (scroll wheel)",
            ),
        ] {
            assert_eq!(localization.text(id), expected, "{id:?}");
        }
    }

    #[test]
    fn exact_english_for_the_empty_canvas() {
        let localization = Localizer::bootstrap();
        assert_eq!(
            localization.text(MessageId::DevelopNoPhotoOpen),
            "No photo is open"
        );
        assert_eq!(
            localization.text(MessageId::DevelopCanvasChooseInLibrary),
            "Choose one in the library"
        );
    }

    #[test]
    fn test_empty_canvas_draws_and_offers_the_library() {
        let ctx = egui::Context::default();
        let localization = Localizer::bootstrap();
        let input = egui::RawInput {
            screen_rect: Some(AREA),
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                // Without a click, the user does not want to choose a photo.
                assert!(!ImageCanvas::ui_empty(ui, &localization));
            });
        });
        output.textures_delta.clear(); // `egui` panics if they are dropped unused
    }

    #[test]
    fn test_localized_zoom_buttons_run() {
        // The path the Develop editor uses for its zoom buttons.
        let ctx = egui::Context::default();
        let localization = Localizer::bootstrap();
        let mut canvas = ImageCanvas::default();
        let input = egui::RawInput {
            screen_rect: Some(AREA),
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                canvas.ui_zoom_localized(ui, &localization, AREA, IMAGE);
            });
        });
        output.textures_delta.clear(); // `egui` panics if they are dropped unused
        assert_eq!(canvas.zoom, 1.0);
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
