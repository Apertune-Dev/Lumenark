//! Enlarging a photo with a neural network as an edit: the controls in the Detail tab. The
//! [preview](crate::develop::preview) runs the network for what is visible.

use std::time::Duration;

use eframe::egui::{self, Align2, Color32, FontId, Rect, vec2};
use lumenark_core::Enlargement;

use crate::app::LumenarkApp;
use crate::controls::segmented;
use crate::develop::preview::PreviewTexture;
use crate::localization::{Localizer, MessageArgs, MessageId, TECHNICAL_DETAILS};
use crate::toggle::ToggleUi;

impl LumenarkApp {
    /// Render the controls for the whole photo.
    pub(crate) fn ui_enlargement(&mut self, ui: &mut egui::Ui) {
        let localization = self.localization.clone();
        let Some(session) = &mut self.session else {
            return;
        };
        let before = session.graph().enlargement;
        let mut settings = before.unwrap_or_default();
        let mut is_on = before.is_some();
        ui.toggle(
            &mut is_on,
            localization.text(MessageId::DevelopEnlargeToggle),
        )
        .on_hover_text(localization.text(MessageId::DevelopEnlargeToggleHint));
        if is_on {
            let names = Enlargement::TIMES.map(|times| (times, times_text(&localization, times)));
            let names: Vec<_> = names.collect();
            let choices: Vec<_> = names.iter().map(|(t, name)| (*t, name.as_str())).collect();
            segmented(ui, &mut settings.times, &choices);
        }
        let after = is_on.then_some(settings);
        let is_changed = after != before;
        if is_changed {
            session.set_enlargement(after);
        }
        if is_on {
            let size = session.enlarged_size();
            let is_too_large = session.is_enlarged_too_much();
            let shows_details = self.preview.shows_details(session);
            ui.weak(size_text(&localization, size));
            if is_too_large {
                let text = localization.text(MessageId::DevelopEnlargeTooLarge);
                ui.colored_label(ui.visuals().warn_fg_color, text);
            }
            if let Some(done) = self.preview.enlarging() {
                ui.weak(progress_text(&localization, done));
                ui.add(egui::ProgressBar::new(done).desired_height(6.0));
                ui.ctx().request_repaint_after(Duration::from_millis(200));
            } else if !shows_details {
                ui.weak(localization.text(MessageId::DevelopEnlargeZoomIn));
            }
        }
        ui.add_space(8.0);
        if is_changed {
            self.mark_edits_dirty();
        }
    }

    /// Tell the user if the graphics card could not run the network for one of the previews.
    pub(crate) fn report_enlargement_problem(&mut self) {
        let previews = [
            &mut self.preview,
            &mut self.compare_preview,
            &mut self.loupe.texture,
            &mut self.second_window.preview,
        ];
        let problems = previews.map(PreviewTexture::take_network_problem);
        let Some(problem) = problems.into_iter().flatten().next() else {
            return;
        };
        let problem = problem.lines().next().unwrap_or_default();
        let args = MessageArgs::new().with(TECHNICAL_DETAILS, problem);
        self.show_message(MessageId::DevelopStatusEnlargeFallback, &args);
    }
}

/// Tell in a corner of a photo how far its new details are. Nothing else says why it is still soft.
pub(crate) fn paint_enlarging(
    ui: &egui::Ui,
    area: Rect,
    preview: &PreviewTexture,
    localization: &Localizer,
) {
    let Some(done) = preview.enlarging() else {
        return;
    };
    let painter = ui.painter_at(area);
    let text = progress_text(localization, done);
    let text = painter.layout_no_wrap(text, FontId::proportional(12.0), Color32::WHITE);
    // Above the note of a tool.
    let corner = area.left_bottom() + vec2(14.0, -48.0);
    let place = Align2::LEFT_BOTTOM.anchor_size(corner, text.size());
    painter.rect_filled(place.expand(4.0), 3.0, Color32::from_black_alpha(150));
    painter.galley(place.min, text, Color32::WHITE);
    ui.ctx().request_repaint_after(Duration::from_millis(200));
}

fn times_text(localization: &Localizer, times: u32) -> String {
    let times = times.to_string();
    let args = MessageArgs::new().with("times", times.as_str());
    localization.format(MessageId::DevelopEnlargeTimes, &args)
}

fn size_text(localization: &Localizer, size: [u32; 2]) -> String {
    let [width, height] = size.map(|side| side.to_string());
    let args = MessageArgs::new()
        .with("width", width.as_str())
        .with("height", height.as_str());
    localization.format(MessageId::DevelopEnlargeSize, &args)
}

fn progress_text(localization: &Localizer, done: f32) -> String {
    let percent = format!("{:.0}", done * 100.0);
    let args = MessageArgs::new().with("percent", percent.as_str());
    localization.format(MessageId::DevelopEnlargeProgress, &args)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_texts() {
        let localization = Localizer::bootstrap();
        assert_eq!(times_text(&localization, 3), "3×");
        let size = size_text(&localization, [12_000, 8000]);
        assert_eq!(size, "12000 × 8000 pixels");
        assert_eq!(progress_text(&localization, 0.43), "Enlarging… 43%");
        let args = MessageArgs::new().with(TECHNICAL_DETAILS, "disk failure");
        assert_eq!(
            localization.format(MessageId::DevelopStatusEnlargeFallback, &args),
            "Enlarged without the graphics card, which is slower (disk failure)"
        );
    }
}
