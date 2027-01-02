//! A small view of the photo at 100%, to judge sharpness and noise.

use eframe::egui::{
    self, Align2, Color32, CursorIcon, FontId, Pos2, Rect, Sense, Stroke, Vec2, pos2, vec2,
};
use eframe::egui_wgpu::RenderState;
use lumenark_image::View;
use lumenark_services::Shown;

use crate::app::{LumenarkApp, Module};
use crate::develop::enlarge_tool::paint_enlarging;
use crate::develop::mask_tools::CanvasTool;
use crate::develop::preview::PreviewTexture;
use crate::develop::tabs::DevelopTab;
use crate::localization::MessageId;
use crate::theme;

/// Height in points.
const HEIGHT: f32 = 150.0;

pub struct Loupe {
    pub texture: PreviewTexture,
    /// The shown position, as fractions of the cropped photo.
    center: [f32; 2],
    /// Width and height of the shown part in photo pixels.
    size: [f32; 2],
}

impl Loupe {
    pub fn new(render_state: Option<RenderState>) -> Self {
        Self {
            texture: PreviewTexture::new(render_state),
            center: [0.5; 2],
            size: [0.0; 2],
        }
    }

    /// Show another part. `distance` is in photo pixels.
    fn move_by(&mut self, distance: Vec2, photo: [u32; 2]) {
        let distance = [distance.x, distance.y];
        for axis in [0, 1] {
            // Starts where the view really is, which is never outside the photo.
            let (first, length) = (self.origin(photo)[axis], self.size[axis]);
            let middle = first + 0.5 * length + distance[axis];
            self.center[axis] = (middle / photo[axis] as f32).clamp(0.0, 1.0);
        }
    }

    /// Show as much as fits into `available` screen pixels, if the edits make the photo `times` as large. Returns
    /// what to render.
    fn fit(&mut self, available: Vec2, photo: [u32; 2], times: f32) -> View {
        // Small photos do not fill the whole area.
        let size = available.min(vec2(photo[0] as f32, photo[1] as f32) * times);
        let size = size.floor().max(Vec2::splat(1.0));
        self.size = (size / times).into();
        View {
            origin: self.origin(photo),
            size: self.size,
            output: [size.x as u32, size.y as u32],
            full_detail: false,
        }
    }

    /// The first shown pixel. Stays inside the photo, if that is large enough.
    fn origin(&self, photo: [u32; 2]) -> [f32; 2] {
        std::array::from_fn(|axis| {
            let (side, length) = (photo[axis] as f32, self.size[axis]);
            let first = self.center[axis] * side - 0.5 * length;
            // Whole pixels, so that nothing is interpolated.
            first.min(side - length).max(0.0).round()
        })
    }

    /// The shown part on the canvas, where `drawn` is the whole photo.
    fn frame(&self, drawn: Rect, photo: [u32; 2]) -> Rect {
        let scale = drawn.size() / vec2(photo[0] as f32, photo[1] as f32);
        let first = Vec2::from(self.origin(photo)) * scale;
        Rect::from_min_size(drawn.min + first, Vec2::from(self.size) * scale)
    }
}

impl LumenarkApp {
    /// Show a part of the photo at 100%.
    pub(crate) fn ui_loupe(&mut self, ui: &mut egui::Ui) {
        let Some(session) = &self.session else { return };
        let photo = session.size();
        let scale = ui.ctx().pixels_per_point();
        // One pixel of the screen for each of an export.
        let enlargement = session.graph().enlargement;
        let times = enlargement.map_or(1.0, |enlargement| enlargement.times as f32);
        let available = vec2(ui.available_width(), HEIGHT) * scale;
        self.loupe.fit(available, photo, times);

        let space = vec2(ui.available_width(), HEIGHT);
        let (area, response) = ui.allocate_exact_size(space, Sense::drag());
        let response = response.on_hover_text(self.localization.text(MessageId::DevelopLoupeHint));
        if response.dragged() {
            self.loupe
                .move_by(-response.drag_delta() * scale / times, photo);
        }
        if response.hovered() || response.dragged() {
            ui.ctx().set_cursor_icon(CursorIcon::Move);
        }

        let view = self.loupe.fit(available, photo, times);
        let size = vec2(view.output[0] as f32, view.output[1] as f32);
        let shown = Shown {
            geometry: session.graph().geometry,
            mask: None,
            is_unedited: self.show_before,
        };
        let texture = &mut self.loupe.texture;
        let (frame, result) = texture.update(ui.ctx(), &self.renderer, session, view, shown);
        let painter = ui.painter_at(area);
        painter.rect_filled(area, 0.0, theme::canvas_color(ui.ctx()));
        if let Some(frame) = frame {
            // Aligned to pixels of the screen, which would blur it otherwise.
            let first = (area.center() * scale - size / 2.0).round() / scale;
            let place = Rect::from_min_size(first, size / scale);
            let whole = Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0));
            let painter = painter.with_clip_rect(place.intersect(area));
            let shown = frame.place(place, view, photo);
            painter.image(frame.texture, shown, whole, Color32::WHITE);
        }
        if let Err(e) = result {
            self.show_task_error(MessageId::DevelopErrorLoupeUpdate, e.as_ref());
        }
        paint_enlarging(ui, area, &self.loupe.texture, &self.localization);
        let corner = area.right_bottom() - vec2(6.0, 4.0);
        let font = FontId::monospace(11.0);
        // The corner label is a pure numeric readout without wording and
        // stays raw.
        let text = painter.layout_no_wrap("100%".into(), font, Color32::WHITE);
        let place = Align2::RIGHT_BOTTOM.anchor_size(corner, text.size());
        painter.rect_filled(place.expand(2.0), 3.0, Color32::from_black_alpha(150));
        painter.galley(place.min, text, Color32::WHITE);
        ui.separator();
    }

    /// Mark the part that the loupe shows, and move it to where the user clicked.
    pub(crate) fn ui_loupe_on_canvas(
        &mut self,
        ui: &egui::Ui,
        area: Rect,
        drawn: Rect,
        clicked: Option<Pos2>,
    ) {
        // Export shows the photo on the same canvas.
        if self.module != Module::Develop {
            return;
        }
        if self.develop_tab() != DevelopTab::Detail || self.mask_tools.tool != CanvasTool::None {
            return;
        }
        let Some(session) = &self.session else { return };
        let photo = session.size();
        if let Some(position) = clicked.filter(|position| drawn.contains(*position)) {
            let position = (position - drawn.min) / drawn.size();
            self.loupe.center = position.into();
            // The loupe was drawn before.
            ui.ctx().request_repaint();
        }
        let frame = self.loupe.frame(drawn, photo);
        let painter = ui.painter_at(area);
        let dark = Stroke::new(3.0_f32, Color32::from_black_alpha(120));
        painter.rect_stroke(frame, 0.0, dark, egui::StrokeKind::Middle);
        let light = Stroke::new(1.0_f32, Color32::from_white_alpha(220));
        painter.rect_stroke(frame, 0.0, light, egui::StrokeKind::Middle);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::localization::{Localizer, MessageArgs, TECHNICAL_DETAILS};

    #[test]
    fn test_loupe_stays_inside_the_photo() {
        let mut loupe = Loupe::new(None);
        loupe.size = [300.0, 150.0];
        assert_eq!(loupe.origin([1000, 800]), [350.0, 325.0]);

        loupe.move_by(vec2(-9000.0, 20.0), [1000, 800]);
        assert_eq!(loupe.origin([1000, 800]), [0.0, 345.0]);
        // Dragging back works at once, without the distance outside the photo.
        loupe.move_by(vec2(-50.0, 0.0), [1000, 800]);
        loupe.move_by(vec2(10.0, 0.0), [1000, 800]);
        assert_eq!(loupe.origin([1000, 800]), [10.0, 345.0]);

        // The photo is as small as the loupe.
        loupe.size = [100.0, 80.0];
        assert_eq!(loupe.origin([100, 80]), [0.0, 0.0]);
    }

    #[test]
    fn test_loupe_shows_each_pixel_of_enlarged_photos() {
        let mut loupe = Loupe::new(None);
        let view = loupe.fit(vec2(300.5, 150.0), [1000, 800], 1.0);
        assert_eq!((view.size, view.output), ([300.0, 150.0], [300, 150]));
        let view = loupe.fit(vec2(300.5, 150.0), [1000, 800], 4.0);
        assert_eq!((view.size, view.output), ([75.0, 37.5], [300, 150]));
        // A small photo fills more of the area.
        let view = loupe.fit(vec2(300.0, 150.0), [50, 20], 4.0);
        assert_eq!((view.size, view.output), ([50.0, 20.0], [200, 80]));
    }

    #[test]
    fn exact_english_for_the_loupe_texts() {
        let localization = Localizer::bootstrap();
        assert_eq!(
            localization.text(MessageId::DevelopLoupeHint),
            "Drag to see another part, or click the photo"
        );
        let args = MessageArgs::new().with(TECHNICAL_DETAILS, "disk failure");
        assert_eq!(
            localization.format(MessageId::DevelopErrorLoupeUpdate, &args),
            "Failed to update the 100% view: disk failure"
        );
    }
}
