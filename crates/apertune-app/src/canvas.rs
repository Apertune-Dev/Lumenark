//! Image canvas widget — displays the current image with zoom and pan.

use eframe::egui::{self, Color32, TextureHandle};
use image::RgbaImage;

/// Widget for displaying an image in the central canvas area.
pub struct ImageCanvas {
    /// The texture handle for the currently displayed image.
    texture: Option<TextureHandle>,
    /// Full image dimensions. The texture can be smaller, see [`shrink_to_fit`].
    image_size: Option<(usize, usize)>,
    /// Zoom factor (1.0 = fit to view).
    zoom: f32,
    /// Pan offset in screen coordinates.
    pan: egui::Vec2,
    /// Pending image to be uploaded to GPU on next frame.
    pending_image: Option<RgbaImage>,
}

impl ImageCanvas {
    pub fn new() -> Self {
        Self {
            texture: None,
            image_size: None,
            zoom: 1.0,
            pan: egui::Vec2::ZERO,
            pending_image: None,
        }
    }

    /// Display a newly opened image and reset zoom and pan.
    pub fn set_image(&mut self, img: RgbaImage) {
        self.update_image(img);
        self.reset_view();
    }

    /// Replace the pixels of the current image, keeping zoom and pan.
    pub fn update_image(&mut self, img: RgbaImage) {
        self.image_size = Some((img.width() as usize, img.height() as usize));
        // Texture will be created on next ui() call when we have access to egui context
        self.pending_image = Some(img);
    }

    fn reset_view(&mut self) {
        self.zoom = 1.0;
        self.pan = egui::Vec2::ZERO;
    }

    /// Render the canvas.
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        // Upload pending image to GPU texture
        if let Some(img) = self.pending_image.take() {
            let img = shrink_to_fit(img, ui.input(|i| i.max_texture_side));
            let size = [img.width() as usize, img.height() as usize];
            let image_data = egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw());
            let handle =
                ui.ctx()
                    .load_texture("current_image", image_data, egui::TextureOptions::LINEAR);
            self.texture = Some(handle);
        }

        let available_rect = ui.available_rect_before_wrap();

        // Draw background
        ui.painter()
            .rect_filled(available_rect, 0.0, ui.visuals().extreme_bg_color);

        let Some(texture) = &self.texture else {
            // No image — show placeholder text
            ui.centered_and_justified(|ui| {
                ui.label(
                    egui::RichText::new("No image loaded\n\nClick 'Open…' to import an image")
                        .weak()
                        .size(16.0),
                );
            });
            return;
        };

        let Some((img_width, img_height)) = self.image_size else {
            return;
        };

        // Calculate display size (fit to view by default)
        let available_size = available_rect.size();
        let image_aspect = img_width as f32 / img_height as f32;
        let available_aspect = available_size.x / available_size.y;

        let (display_width, display_height) = if image_aspect > available_aspect {
            // Image is wider — constrain by width
            let w = available_size.x * 0.95 * self.zoom;
            let h = w / image_aspect;
            (w, h)
        } else {
            // Image is taller — constrain by height
            let h = available_size.y * 0.95 * self.zoom;
            let w = h * image_aspect;
            (w, h)
        };

        let display_size = egui::vec2(display_width, display_height);
        let center = available_rect.center() + self.pan;
        let image_rect = egui::Rect::from_center_size(center, display_size);

        // Draw the image
        ui.painter().image(
            texture.id(),
            image_rect,
            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
            Color32::WHITE,
        );

        // Draw border around image
        ui.painter().rect_stroke(
            image_rect,
            0.0,
            egui::Stroke::new(1.0_f32, ui.visuals().widgets.noninteractive.bg_stroke.color),
            egui::StrokeKind::Inside,
        );

        // Handle zoom with scroll wheel
        let response = ui.interact(
            available_rect,
            ui.id().with("canvas"),
            egui::Sense::click_and_drag(),
        );

        if response.hovered() {
            let scroll_delta = ui.input(|i| i.smooth_scroll_delta.y);
            if scroll_delta != 0.0 {
                let zoom_factor = (scroll_delta * 0.001).exp();
                self.zoom = (self.zoom * zoom_factor).clamp(0.1, 10.0);
            }
        }

        // Handle pan with drag
        if response.dragged() {
            self.pan += response.drag_delta();
        }

        // Double-click to reset zoom/pan
        if response.double_clicked() {
            self.reset_view();
        }

        // Show zoom level in corner
        let scale = display_width * ui.ctx().pixels_per_point() / img_width as f32;
        let zoom_text = zoom_label(scale, self.zoom == 1.0);
        ui.painter().text(
            available_rect.right_bottom() - egui::vec2(60.0, 20.0),
            egui::Align2::CENTER_CENTER,
            zoom_text,
            egui::FontId::monospace(12.0),
            ui.visuals().weak_text_color(),
        );
    }
}

impl Default for ImageCanvas {
    fn default() -> Self {
        Self::new()
    }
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

/// Scale an image down if it is larger than the GPU's texture size limit.
fn shrink_to_fit(img: RgbaImage, max_side: usize) -> RgbaImage {
    let max_side = u32::try_from(max_side).unwrap_or(u32::MAX);
    let longest = img.width().max(img.height());
    if longest <= max_side {
        return img;
    }
    let scaled = |side: u32| {
        let side = u64::from(side) * u64::from(max_side) / u64::from(longest);
        (side as u32).max(1)
    };
    image::imageops::thumbnail(&img, scaled(img.width()), scaled(img.height()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_zoom_label_shows_real_scale() {
        assert_eq!(zoom_label(0.11, true), "Fit 11%");
        assert_eq!(zoom_label(1.0, false), "100%");
    }

    #[test]
    fn test_shrink_to_fit() {
        assert_eq!(
            shrink_to_fit(RgbaImage::new(30, 20), 30).dimensions(),
            (30, 20)
        );
        assert_eq!(
            shrink_to_fit(RgbaImage::new(30, 20), 15).dimensions(),
            (15, 10)
        );
        assert_eq!(
            shrink_to_fit(RgbaImage::new(1, 40), 10).dimensions(),
            (1, 10)
        );
    }

    #[test]
    fn test_only_a_new_image_resets_the_view() {
        let mut canvas = ImageCanvas::new();
        canvas.zoom = 3.0;
        canvas.pan = egui::vec2(10.0, 20.0);

        canvas.update_image(RgbaImage::new(2, 2));
        assert_eq!(canvas.zoom, 3.0);
        assert_eq!(canvas.pan, egui::vec2(10.0, 20.0));

        canvas.set_image(RgbaImage::new(2, 2));
        assert_eq!(canvas.zoom, 1.0);
        assert_eq!(canvas.pan, egui::Vec2::ZERO);
    }
}
