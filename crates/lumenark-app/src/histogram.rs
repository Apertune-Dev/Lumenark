//! Histogram of the open image.

use eframe::egui::{self, Color32, Mesh, Pos2, Rect, Sense, Shape, Stroke, pos2, vec2};
use lumenark_image::{Histogram, HistogramTask};
use lumenark_services::{ImageSession, Renderer, ServiceError};

const HEIGHT: f32 = 84.0;
/// Dark in every theme, because the colors of the curves are added to it.
const BACKGROUND: Color32 = Color32::from_gray(0x14);
/// Neighboring values drawn as one point. Brightening 8-bit photos leaves gaps
/// between values, which would look like a comb.
const VALUES_PER_POINT: usize = 4;

/// Shows the histogram and keeps it up to date without blocking the UI.
#[derive(Default)]
pub struct HistogramView {
    shown: Option<Histogram>,
    running: Option<HistogramTask>,
    is_outdated: bool,
}

impl HistogramView {
    /// Calculate again, because the edits changed.
    pub fn invalidate(&mut self) {
        self.is_outdated = true;
    }

    /// Start over for another image.
    pub fn reset(&mut self) {
        *self = Self {
            is_outdated: true,
            ..Self::default()
        };
    }

    /// Collect a finished histogram and start the next one if needed.
    ///
    /// Only one runs at a time, so a fast drag skips steps instead of queueing.
    pub fn update(
        &mut self,
        ctx: &egui::Context,
        renderer: &Renderer,
        session: &ImageSession,
    ) -> Result<(), ServiceError> {
        if let Some(task) = self.running.take() {
            match session.finish_histogram(renderer, task)? {
                Ok(histogram) => self.shown = Some(histogram),
                Err(task) => self.running = Some(task),
            }
        }
        if self.running.is_none() && std::mem::take(&mut self.is_outdated) {
            self.running = Some(session.start_histogram(renderer)?);
        }
        if self.running.is_some() {
            ctx.request_repaint();
        }
        Ok(())
    }

    pub fn ui(&self, ui: &mut egui::Ui) {
        let size = vec2(ui.available_width(), HEIGHT);
        let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 0.0, BACKGROUND);
        for quarter in [0.25, 0.5, 0.75] {
            let x = egui::lerp(rect.x_range(), quarter);
            let line = Stroke::new(1.0_f32, Color32::from_gray(0x1d));
            painter.vline(x, rect.y_range(), line);
        }

        if let Some(histogram) = &self.shown {
            // Colors without alpha are added, so that overlaps become brighter.
            let curves = [
                (&histogram.luminosity, Color32::from_gray(50)),
                (&histogram.red, Color32::from_rgb_additive(130, 40, 36)),
                (&histogram.green, Color32::from_rgb_additive(36, 95, 46)),
                (&histogram.blue, Color32::from_rgb_additive(38, 70, 134)),
            ];
            let curves = curves.map(|(counts, color)| (group(counts), color));
            let highest = scale(curves.iter().map(|(heights, _)| heights.as_slice()));
            for (heights, color) in &curves {
                painter.add(filled_curve(rect, heights, highest, *color));
            }
        }

        let clipping = |part: fn(&Histogram) -> f32| self.shown.as_ref().map(part);
        ui.horizontal(|ui| {
            ui_clipping(ui, "Shadows", clipping(Histogram::clipped_shadows));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui_clipping(ui, "Highlights", clipping(Histogram::clipped_highlights));
            });
        });
    }
}

/// Show how much is clipped, in a warning color if it is visible in the number.
fn ui_clipping(ui: &mut egui::Ui, name: &str, part: Option<f32>) {
    let percent = part.map(|part| part * 100.0);
    let color = if percent.is_some_and(|percent| percent >= 0.05) {
        ui.visuals().warn_fg_color
    } else {
        ui.visuals().weak_text_color()
    };
    let text = percent.map_or("–".to_string(), |percent| format!("{percent:.1}%"));
    ui.colored_label(color, egui::RichText::new(format!("{name} {text}")).small())
        .on_hover_text(format!(
            "{name}: part of the photo with lost detail in at least one color channel"
        ));
}

/// Add up neighboring values.
fn group(counts: &[u32; 256]) -> Vec<f32> {
    counts
        .chunks(VALUES_PER_POINT)
        .map(|values| values.iter().sum::<u32>() as f32)
        .collect()
}

/// The count to draw at full height.
///
/// Ignores the first and last point. Clipped pixels collect there and would
/// flatten the rest of the curve.
fn scale<'a>(curves: impl Iterator<Item = &'a [f32]>) -> f32 {
    curves
        .flat_map(|heights| &heights[1..heights.len() - 1])
        .copied()
        .fold(1.0, f32::max)
}

fn filled_curve(rect: Rect, heights: &[f32], highest: f32, color: Color32) -> Shape {
    let mut mesh = Mesh::default();
    let last = (heights.len() - 1) as f32;
    for (index, height) in heights.iter().enumerate() {
        let x = egui::lerp(rect.x_range(), index as f32 / last);
        let part = (height / highest).min(1.0);
        let top: Pos2 = pos2(x, egui::lerp(rect.bottom()..=rect.top() + 4.0, part));
        mesh.colored_vertex(top, color);
        mesh.colored_vertex(pos2(x, rect.bottom()), color);
    }
    for left in (0..mesh.vertices.len() as u32 - 2).step_by(2) {
        mesh.add_triangle(left, left + 1, left + 2);
        mesh.add_triangle(left + 1, left + 2, left + 3);
    }
    Shape::mesh(mesh)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_clipped_pixels_do_not_flatten_the_curve() {
        let mut counts = [0; 256];
        counts[0] = 90_000;
        counts[100] = 40;
        counts[101] = 10;
        counts[255] = 90_000;
        let heights = group(&counts);
        assert_eq!(heights.len(), 64);
        assert_eq!(scale([heights.as_slice()].into_iter()), 50.0);
    }

    #[test]
    fn test_empty_histogram_can_be_drawn() {
        let heights = group(&[0; 256]);
        assert_eq!(scale([heights.as_slice()].into_iter()), 1.0);
    }
}
