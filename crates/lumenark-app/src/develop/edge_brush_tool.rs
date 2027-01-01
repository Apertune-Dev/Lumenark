//! Finds where strokes of the edge-aware brush end, in the background (ADR-068).

use eframe::egui;
use lumenark_core::ImageId;
use lumenark_services::EdgeArea;

use crate::app::LumenarkApp;
use crate::background::Background;
use crate::develop::mask_tools::{BrushKind, CanvasTool};
use crate::localization::MessageId;

/// The search for the edges around a stroke, and the photo that it belongs to.
pub struct RunningSearch {
    photo: ImageId,
    area: Background<EdgeArea>,
}

impl LumenarkApp {
    /// Show what the last search found, and start the next one if the strokes changed since then.
    /// Returns whether all strokes have their area.
    pub(crate) fn update_edge_brush(&mut self, ctx: &egui::Context) -> bool {
        let photo = self.session.as_ref().map(|s| s.image_ref().id);
        let running = self.edge_search.as_ref();
        if let Some((found_in, result)) = running.and_then(|s| Some((s.photo, s.area.result()?))) {
            self.edge_search = None;
            match (result, &mut self.session) {
                (Ok(area), Some(session)) => {
                    if session.use_edge_area(area) {
                        self.mark_edits_dirty();
                        ctx.request_repaint();
                    }
                }
                (Err(e), Some(session)) if photo == Some(found_in) => {
                    session.skip_edge_search();
                    self.show_task_error(MessageId::DevelopErrorMaskEdit, e.as_ref());
                }
                _ => {}
            }
        }
        if let Some(session) = &mut self.session
            && session.take_found_at_once()
        {
            self.invalidate_previews();
            self.histogram.invalidate();
            ctx.request_repaint();
        }
        let is_chosen = self.mask_tools.tool == CanvasTool::Brush
            && self.mask_tools.brush_kind == BrushKind::EdgeAware
            && self.mask_tools.dodge_burn().is_none();
        let Some(session) = &mut self.session else {
            return true;
        };
        if self.edge_search.is_none()
            && let Some(photo) = photo
            && let Some(search) = session
                .edge_search()
                .or_else(|| is_chosen.then(|| session.edge_preparation()).flatten())
        {
            let area = Background::start(ctx, move || search.run());
            self.edge_search = Some(RunningSearch { photo, area });
        }
        !session.needs_edge_search()
    }
}
