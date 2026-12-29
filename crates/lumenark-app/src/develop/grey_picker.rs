//! Sets the white balance with something in the photo that should be gray.

use eframe::egui::{self, Color32, CornerRadius, FontId, Pos2, Rect, Stroke, StrokeKind, vec2};
use lumenark_image::{GreyProblem, GreySample};

use crate::app::LumenarkApp;
use crate::develop::mask_tools::{CanvasTool, picked_position};
use crate::localization::{Localizer, MessageArgs, MessageId};
use crate::screens::map::ScreenMap;

const SWATCH: f32 = 30.0;
const PADDING: f32 = 6.0;

impl LumenarkApp {
    /// Start or stop picking.
    pub(crate) fn toggle_grey_picker(&mut self) {
        let is_active = self.mask_tools.tool == CanvasTool::PickGrey;
        self.choose_tool(if is_active {
            CanvasTool::None
        } else {
            CanvasTool::PickGrey
        });
    }

    /// Show the color at the pointer, and use it after a click.
    pub(crate) fn ui_pick_grey(&mut self, ui: &egui::Ui, area: Rect, map: &ScreenMap) {
        if let Some(position) = picked_position(ui, area, map) {
            self.pick_white_balance(position);
            ui.ctx().request_repaint();
            return;
        }
        let pointer = ui.input(|i| i.pointer.hover_pos());
        let Some(pointer) = pointer.filter(|_| ui.rect_contains_pointer(area)) else {
            return;
        };
        let position = map.to_photo(pointer);
        let is_inside = position.iter().all(|side| (0.0..=1.0).contains(side));
        let Some(session) = self.session.as_ref().filter(|_| is_inside) else {
            return;
        };
        // A click tells what went wrong.
        if let Ok(sample) = session.grey_sample(position, self.selection.primary()) {
            let localization = self.localization.clone();
            paint_sample(ui, &localization, area, pointer, &sample);
        }
    }

    fn pick_white_balance(&mut self, position: [f32; 2]) {
        let layer = self.selection.primary();
        let Some(session) = &mut self.session else {
            return;
        };
        let sample = match session.pick_white_balance(position, layer) {
            Ok(sample) => sample,
            Err(e) => return self.show_service_error(MessageId::DevelopErrorGreyPick, &e),
        };
        // The tool stays if it did not work, for another try.
        if sample.white_balance.is_ok() {
            session.finish_step();
            self.mask_tools.tool = CanvasTool::None;
            self.mark_edits_dirty();
        }
        let id = match sample.white_balance {
            Err(GreyProblem::TooDark) => MessageId::DevelopStatusGreyTooDark,
            Err(GreyProblem::TooBright) => MessageId::DevelopStatusGreyTooBright,
            Ok(_) if sample.is_out_of_range() => MessageId::DevelopStatusGreyOutOfRange,
            Ok(_) => MessageId::DevelopStatusGreySet,
        };
        self.show_message(id, &MessageArgs::new());
    }
}

/// Paint the color, its values in percent, and a hint next to the pointer.
fn paint_sample(
    ui: &egui::Ui,
    localization: &Localizer,
    area: Rect,
    pointer: Pos2,
    sample: &GreySample,
) {
    let hint = match sample.white_balance {
        Err(GreyProblem::TooDark) => MessageId::DevelopGreyHintTooDark,
        Err(GreyProblem::TooBright) => MessageId::DevelopGreyHintTooBright,
        Ok(_) if sample.is_grey() => MessageId::DevelopGreyHintGray,
        Ok(_) if sample.is_out_of_range() => MessageId::DevelopGreyHintColorful,
        Ok(_) => MessageId::DevelopGreyHintClick,
    };
    let [red, green, blue] = sample.color.map(|value| (value * 100.0).round() as u8);
    let painter = ui.painter_at(area);
    let layout =
        |text: String| painter.layout_no_wrap(text, FontId::proportional(12.0), Color32::WHITE);
    // The RGB percent readout is a raw technical value and stays verbatim.
    let values = layout(format!("R {red}  G {green}  B {blue} %"));
    let hint = layout(localization.text(hint));
    let width = values.size().x.max(hint.size().x);
    let size = vec2(SWATCH + width + 3.0 * PADDING, SWATCH + 2.0 * PADDING);

    // Below the pointer on the right, or on the other side if there is no room.
    let mut start = pointer + vec2(18.0, 18.0);
    if start.x + size.x > area.right() {
        start.x = pointer.x - 18.0 - size.x;
    }
    // The note about the tool is at the bottom.
    if start.y + size.y > area.bottom() - 40.0 {
        start.y = pointer.y - 18.0 - size.y;
    }
    let place = Rect::from_min_size(start, size);
    painter.rect_filled(place, 4.0, Color32::from_black_alpha(200));
    let swatch = Rect::from_min_size(place.min + vec2(PADDING, PADDING), vec2(SWATCH, SWATCH));
    let [red, green, blue] = sample.color.map(|value| (value * 255.0).round() as u8);
    painter.rect_filled(
        swatch,
        CornerRadius::ZERO,
        Color32::from_rgb(red, green, blue),
    );
    let border = Stroke::new(1.0_f32, Color32::from_white_alpha(90));
    painter.rect_stroke(swatch, CornerRadius::ZERO, border, StrokeKind::Outside);
    let text = swatch.right_top() + vec2(PADDING, 0.0);
    painter.galley(text, values, Color32::WHITE);
    painter.galley(text + vec2(0.0, SWATCH / 2.0), hint, Color32::WHITE);
}
