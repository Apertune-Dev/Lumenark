//! Histogram of the open image.

use std::sync::Arc;

use eframe::egui::{self, Color32, Mesh, Pos2, Rect, Sense, Shape, Stroke, pos2, vec2};
use lumenark_image::{Histogram, HistogramTask};
use lumenark_services::{ImageSession, Renderer};
use serde::{Deserialize, Serialize};

use crate::background::Background;
use crate::controls::segmented;
use crate::localization::{Localizer, MessageArgs, MessageId};
use crate::tasks::TaskError;

const HEIGHT: f32 = 84.0;
/// About the width of the buttons for the style.
const BUTTONS_WIDTH: f32 = 62.0;
/// Dark in every theme, because the colors of the curves are added to it.
const BACKGROUND: Color32 = Color32::from_gray(0x14);
/// Neighboring values drawn as one point. Brightening 8-bit photos leaves gaps
/// between values, which would look like a comb.
const VALUES_PER_POINT: usize = 4;

/// What the histogram shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum HistogramStyle {
    /// Red, green, blue, and the brightness on top of each other.
    #[default]
    Colors,
    /// Only the brightness, from shadows to highlights.
    Brightness,
}

impl HistogramStyle {
    fn other(self) -> Self {
        match self {
            Self::Colors => Self::Brightness,
            Self::Brightness => Self::Colors,
        }
    }

    /// The curves to draw on top of each other. Colors without alpha are added, so that
    /// overlaps become brighter.
    fn curves(self, histogram: &Histogram) -> Vec<(&[u32], Color32)> {
        // The other values are only used with a high dynamic range.
        let end = if histogram.is_bright() {
            Histogram::VALUES
        } else {
            Histogram::WHITE
        };
        match self {
            Self::Colors => vec![
                (&histogram.luminosity[..end], Color32::from_gray(50)),
                (
                    &histogram.red[..end],
                    Color32::from_rgb_additive(130, 40, 36),
                ),
                (
                    &histogram.green[..end],
                    Color32::from_rgb_additive(36, 95, 46),
                ),
                (
                    &histogram.blue[..end],
                    Color32::from_rgb_additive(38, 70, 134),
                ),
            ],
            Self::Brightness => vec![(&histogram.luminosity[..end], Color32::from_gray(0xb8))],
        }
    }
}

/// A histogram that is not finished.
enum Running {
    /// The CPU is calculating it, or the GPU is starting on another thread.
    Thread(Background<HistogramTask>),
    Task(HistogramTask),
}

/// Shows the histogram and keeps it up to date without blocking the UI.
#[derive(Default)]
pub struct HistogramView {
    shown: Option<Histogram>,
    running: Option<Running>,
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
        renderer: &Arc<Renderer>,
        session: &ImageSession,
    ) -> Result<(), TaskError> {
        self.running = match self.running.take() {
            Some(Running::Thread(work)) => match work.result() {
                Some(task) => Some(Running::Task(task?)),
                None => Some(Running::Thread(work)),
            },
            running => running,
        };
        if let Some(Running::Task(task)) = self.running.take_if(|r| matches!(r, Running::Task(_))) {
            match session.finish_histogram(renderer, task)? {
                Ok(histogram) => self.shown = Some(histogram),
                Err(task) => self.running = Some(Running::Task(task)),
            }
        }
        if self.running.is_none() && std::mem::take(&mut self.is_outdated) {
            let job = session.render_job();
            self.running = Some(if job.is_slow(renderer) {
                let renderer = Arc::clone(renderer);
                let work = move || job.start_histogram(&renderer);
                Running::Thread(Background::start(ctx, work))
            } else {
                Running::Task(job.start_histogram(renderer)?)
            });
        }
        // A thread asks for a new frame itself.
        if matches!(self.running, Some(Running::Task(_))) {
            ctx.request_repaint();
        }
        Ok(())
    }

    /// `style` changes if the user chooses another one.
    pub fn ui(&self, ui: &mut egui::Ui, localization: &Localizer, style: &mut HistogramStyle) {
        let size = vec2(ui.available_width(), HEIGHT);
        let (rect, response) = ui.allocate_exact_size(size, Sense::click());
        let is_bright = self.shown.as_ref().is_some_and(Histogram::is_bright);
        // One complete message per case: the HDR variant already contains the
        // base hint and the stops argument, so nothing is concatenated.
        let hint = if is_bright {
            let args = MessageArgs::new().with("stops", Histogram::STOPS);
            localization.format(MessageId::DevelopHistogramHintHdr, &args)
        } else {
            localization.text(MessageId::DevelopHistogramHint)
        };
        if response.on_hover_text(hint).clicked() {
            *style = style.other();
        }
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 0.0, BACKGROUND);
        let white = if is_bright {
            Histogram::WHITE as f32 / Histogram::VALUES as f32
        } else {
            1.0
        };
        let line = |part: f32, gray: u8| {
            let x = egui::lerp(rect.x_range(), part);
            let line = Stroke::new(1.0_f32, Color32::from_gray(gray));
            painter.vline(x, rect.y_range(), line);
        };
        for quarter in [0.25, 0.5, 0.75] {
            line(quarter * white, 0x1d);
        }

        if let Some(histogram) = &self.shown {
            let curves = style.curves(histogram).into_iter();
            let curves: Vec<_> = curves
                .map(|(counts, color)| (group(counts), color))
                .collect();
            let highest = scale(curves.iter().map(|(heights, _)| heights.as_slice()));
            for (heights, color) in &curves {
                painter.add(filled_curve(rect, heights, highest, *color));
            }
        }
        if is_bright {
            for stop in 1..Histogram::STOPS {
                let part = stop as f32 / Histogram::STOPS as f32;
                line(white + (1.0 - white) * part, 0x1d);
            }
            // On top of the curves, because this is the border to what other screens lose.
            line(white, 0x70);
        }

        let clipping = |part: fn(&Histogram) -> f32| self.shown.as_ref().map(part);
        ui.horizontal(|ui| {
            let width = ui.available_width();
            let first = ui.cursor().left();
            ui_clipping(
                ui,
                localization,
                "shadows",
                MessageId::DevelopHistogramClippingShadowsHint,
                clipping(Histogram::clipped_shadows),
            );
            // In the middle, so that they do not move when the numbers change.
            ui.spacing_mut().button_padding.x = 5.0;
            ui.spacing_mut().item_spacing.x = 2.0;
            let start = first + (width - BUTTONS_WIDTH) / 2.0;
            ui.add_space((start - ui.cursor().left()).max(0.0));
            ui.style_mut().override_text_style = Some(egui::TextStyle::Small);
            // The style choices reuse the shared brightness label and the raw
            // RGB token, exactly as the Settings page does.
            let brightness = localization.text(MessageId::HistogramBrightness);
            let choices = [
                (HistogramStyle::Colors, "RGB"),
                (HistogramStyle::Brightness, brightness.as_str()),
            ];
            segmented(ui, style, &choices);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let hint = if is_bright {
                    MessageId::DevelopHistogramClippingHighlightsHdrHint
                } else {
                    MessageId::DevelopHistogramClippingHighlightsHint
                };
                ui_clipping(
                    ui,
                    localization,
                    "highlights",
                    hint,
                    clipping(Histogram::clipped_highlights),
                );
            });
        });
    }
}

/// Show how much is clipped, in a warning color if it is visible in the number.
/// `kind` is the stable select key (shadows/highlights) and `hint` the complete
/// meaning message for this kind and dynamic range.
fn ui_clipping(
    ui: &mut egui::Ui,
    localization: &Localizer,
    kind: &'static str,
    hint: MessageId,
    part: Option<f32>,
) {
    let percent = part.map(|part| part * 100.0);
    let color = if percent.is_some_and(|percent| percent >= 0.05) {
        ui.visuals().warn_fg_color
    } else {
        ui.visuals().weak_text_color()
    };
    // The raw formatted percentage or dash; the % unit stays verbatim.
    let text = percent.map_or("–".to_string(), |percent| format!("{percent:.1}%"));
    let args = MessageArgs::new()
        .with("kind", kind)
        .with("percent", text.as_str());
    let label = localization.format(MessageId::DevelopHistogramClipping, &args);
    ui.colored_label(color, egui::RichText::new(label).small())
        .on_hover_text(localization.text(hint));
}

/// Add up neighboring values.
fn group(counts: &[u32]) -> Vec<f32> {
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
    fn test_finished_in_the_background_without_a_graphics_card() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("photo.png");
        let gray = image::Rgb([128, 128, 128]);
        image::RgbImage::from_pixel(8, 8, gray).save(&path).unwrap();
        let renderer = Arc::new(Renderer::cpu());
        let session = lumenark_services::open_image(None, &renderer, &path).unwrap();
        let mut view = HistogramView::default();
        view.reset();
        let ctx = egui::Context::default();
        view.update(&ctx, &renderer, &session).unwrap();
        assert!(view.shown.is_none(), "does not wait");
        for _ in 0..500 {
            if view.shown.is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
            view.update(&ctx, &renderer, &session).unwrap();
        }
        let histogram = view.shown.unwrap();
        assert_eq!(histogram.luminosity[128], 64);
        let curves = HistogramStyle::Brightness.curves(&histogram);
        assert_eq!(curves.len(), 1);
        assert_eq!(HistogramStyle::Colors.curves(&histogram).len(), 4);
    }

    #[test]
    fn test_empty_histogram_can_be_drawn() {
        let heights = group(&[0; 256]);
        assert_eq!(scale([heights.as_slice()].into_iter()), 1.0);
    }

    #[test]
    fn histogram_hint_and_hdr_variant_are_complete_messages() {
        let localization = Localizer::bootstrap();
        // The base hint is a single complete message.
        assert_eq!(
            localization.text(MessageId::DevelopHistogramHint),
            "Click to switch between colors and brightness"
        );
        // The HDR variant already contains the base hint and the stops
        // argument, so nothing is concatenated. Histogram::STOPS is 3, which
        // takes the `other` plural branch.
        let args = MessageArgs::new().with("stops", Histogram::STOPS);
        assert_eq!(
            localization.format(MessageId::DevelopHistogramHintHdr, &args),
            "Click to switch between colors and brightness\nRight of the bright line: highlights brighter than white, up to 3 stops"
        );
    }

    #[test]
    fn histogram_style_choices_keep_exact_english() {
        let localization = Localizer::bootstrap();
        // The style choices reuse the shared brightness label and the raw RGB
        // token, exactly as the Settings page does. RGB is a technical token
        // and stays unchanged in every catalog.
        assert_eq!(localization.text(MessageId::HistogramBrightness), "Light");
        let brightness = localization.text(MessageId::HistogramBrightness);
        let choices = [
            (HistogramStyle::Colors, "RGB"),
            (HistogramStyle::Brightness, brightness.as_str()),
        ];
        assert_eq!(choices[0].1, "RGB");
        assert_eq!(choices[1].1, "Light");
        // The style serialization is unchanged.
        assert_eq!(
            serde_json::to_string(&HistogramStyle::Colors).unwrap(),
            "\"Colors\""
        );
        assert_eq!(
            serde_json::to_string(&HistogramStyle::Brightness).unwrap(),
            "\"Brightness\""
        );
    }

    #[test]
    fn histogram_clipping_labels_keep_exact_english() {
        let localization = Localizer::bootstrap();
        // Mirror ui_clipping: the raw formatted percentage or dash; the % unit
        // and the dash stay verbatim, and the kind is a stable select key.
        let label = |kind: &str, part: Option<f32>| {
            let percent = part.map(|part| part * 100.0);
            let text = percent.map_or("–".to_string(), |percent| format!("{percent:.1}%"));
            let args = MessageArgs::new()
                .with("kind", kind)
                .with("percent", text.as_str());
            localization.format(MessageId::DevelopHistogramClipping, &args)
        };
        assert_eq!(label("shadows", Some(0.123)), "Shadows 12.3%");
        assert_eq!(label("highlights", Some(0.05)), "Highlights 5.0%");
        assert_eq!(label("shadows", None), "Shadows –");
        assert_eq!(label("highlights", None), "Highlights –");
    }

    #[test]
    fn histogram_clipping_hints_keep_exact_english() {
        let localization = Localizer::bootstrap();
        assert_eq!(
            localization.text(MessageId::DevelopHistogramClippingShadowsHint),
            "Shadows: part of the photo with lost detail in at least one color channel"
        );
        assert_eq!(
            localization.text(MessageId::DevelopHistogramClippingHighlightsHint),
            "Highlights: part of the photo with lost detail in at least one color channel"
        );
        assert_eq!(
            localization.text(MessageId::DevelopHistogramClippingHighlightsHdrHint),
            "Highlights: part of the photo that is brighter than this screen can show"
        );
    }
}
