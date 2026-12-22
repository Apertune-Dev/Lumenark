//! Keeps the texture shown on the canvas up to date.

use eframe::egui::{self, Color32, TextureHandle, TextureId, TextureOptions};
use eframe::egui_wgpu::RenderState;
use lumenark_image::{Preview, View};
use lumenark_services::{ImageSession, Renderer, ServiceError};

/// The rendered preview, as a texture `egui` can draw.
pub struct PreviewTexture {
    render_state: Option<RenderState>,
    /// What the current texture shows. `None` if it must be rendered again.
    shown: Option<View>,
    current: Option<TextureId>,
    /// Slot for textures rendered on the GPU, reused for every render.
    gpu_slot: Option<TextureId>,
    /// Texture for previews rendered on the CPU.
    cpu_texture: Option<TextureHandle>,
}

impl PreviewTexture {
    pub fn new(render_state: Option<RenderState>) -> Self {
        Self {
            render_state,
            shown: None,
            current: None,
            gpu_slot: None,
            cpu_texture: None,
        }
    }

    /// Render again on the next use, because the edits changed.
    pub fn invalidate(&mut self) {
        self.shown = None;
    }

    /// The texture to draw. `None` if the last render failed.
    pub fn texture(&self) -> Option<TextureId> {
        self.current
    }

    /// Render `view`, unless the texture shows it already.
    ///
    /// A failed render is not repeated until the view or the edits change.
    pub fn update(
        &mut self,
        ctx: &egui::Context,
        renderer: &Renderer,
        session: &ImageSession,
        view: View,
    ) -> Result<(), ServiceError> {
        if self.shown == Some(view) {
            return Ok(());
        }
        self.shown = Some(view);
        self.current = None;
        self.current = match session.preview(renderer, view)? {
            Preview::Texture(texture) => self.show_gpu_texture(&texture),
            Preview::Image(image) => {
                let size = [image.width() as usize, image.height() as usize];
                let image = to_color_image(size, image.as_raw());
                Some(self.show_cpu_image(ctx, image))
            }
        };
        Ok(())
    }

    fn show_gpu_texture(&mut self, texture: &wgpu::Texture) -> Option<TextureId> {
        let state = self.render_state.as_ref()?;
        let view = texture.create_view(&Default::default());
        // The preview has exactly one pixel per screen pixel.
        let filter = wgpu::FilterMode::Nearest;
        let mut egui_renderer = state.renderer.write();

        let slot = match self.gpu_slot {
            Some(slot) => {
                egui_renderer.update_egui_texture_from_wgpu_texture(
                    &state.device,
                    &view,
                    filter,
                    slot,
                );
                slot
            }
            None => egui_renderer.register_native_texture(&state.device, &view, filter),
        };
        self.gpu_slot = Some(slot);
        self.gpu_slot
    }

    fn show_cpu_image(&mut self, ctx: &egui::Context, image: egui::ColorImage) -> TextureId {
        let texture = match self.cpu_texture.take() {
            Some(mut texture) => {
                texture.set(image, TextureOptions::NEAREST);
                texture
            }
            None => ctx.load_texture("preview", image, TextureOptions::NEAREST),
        };
        self.cpu_texture.insert(texture).id()
    }
}

/// Convert sRGB pixels with separate alpha for `egui`.
///
/// `ColorImage::from_rgba_unmultiplied` multiplies by alpha in linear light, but
/// `egui` blends sRGB-encoded values, which makes transparent areas too bright.
/// This matches `display.wgsl`.
fn to_color_image(size: [usize; 2], rgba: &[u8]) -> egui::ColorImage {
    let multiply = |value: u8, alpha: u8| ((u16::from(value) * u16::from(alpha) + 127) / 255) as u8;
    let pixels = rgba
        .as_chunks::<4>()
        .0
        .iter()
        .map(|&[r, g, b, a]| {
            let [r, g, b] = [r, g, b].map(|value| multiply(value, a));
            Color32::from_rgba_premultiplied(r, g, b, a)
        })
        .collect();
    egui::ColorImage { size, pixels }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encoded_color_is_multiplied_by_alpha() {
        let image = to_color_image([3, 1], &[200, 100, 0, 128, 200, 100, 0, 255, 9, 9, 9, 0]);
        assert_eq!(
            image.pixels,
            [
                Color32::from_rgba_premultiplied(100, 50, 0, 128),
                Color32::from_rgb(200, 100, 0),
                Color32::TRANSPARENT,
            ]
        );
    }
}
