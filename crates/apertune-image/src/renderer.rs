//! Chooses between the GPU and the CPU renderer.

use apertune_core::EditGraph;
use image::RgbaImage;
use tracing::warn;

use crate::cpu;
use crate::error::ImageError;
use crate::gpu::{GpuRenderer, GpuSource};
use crate::source::Source;
use crate::view::View;

/// Renders photos on the GPU if possible, and otherwise on the CPU.
pub struct Renderer {
    gpu: Option<GpuRenderer>,
}

/// A decoded photo, ready to render.
pub struct Photo {
    source: Source,
    /// Missing without a GPU, or if the photo did not fit into its memory.
    gpu: Option<GpuSource>,
}

/// A rendered preview, wherever it was made.
pub enum Preview {
    /// Linear light, with colors multiplied by alpha while sRGB-encoded.
    Texture(wgpu::Texture),
    /// sRGB with separate alpha.
    Image(RgbaImage),
}

impl Renderer {
    /// Render on the CPU only.
    pub fn cpu() -> Self {
        Self { gpu: None }
    }

    /// Render on the GPU, with the CPU as fallback.
    pub fn gpu(gpu: GpuRenderer) -> Self {
        Self { gpu: Some(gpu) }
    }

    /// Prepare a photo for rendering. Needed once per photo.
    pub fn prepare(&self, image: RgbaImage) -> Photo {
        let gpu = self.gpu.as_ref().and_then(|gpu| {
            gpu.upload(&image)
                .inspect_err(|e| warn!(error = %e, "Cannot load photo on the GPU, using the CPU"))
                .ok()
        });
        Photo {
            source: Source::new(image),
            gpu,
        }
    }

    /// Render the visible part of a photo for display.
    pub fn preview(
        &self,
        photo: &Photo,
        graph: &EditGraph,
        view: View,
    ) -> Result<Preview, ImageError> {
        if let (Some(gpu), Some(source)) = (&self.gpu, &photo.gpu) {
            match gpu.render_for_display(source, graph, view) {
                Err(ImageError::Gpu(e)) => {
                    warn!(error = %e, "GPU preview failed, using the CPU");
                }
                result => return result.map(Preview::Texture),
            }
        }
        cpu::render_view(&photo.source, graph, view).map(Preview::Image)
    }

    /// Render the whole photo at full resolution.
    pub fn render_full(&self, photo: &Photo, graph: &EditGraph) -> Result<RgbaImage, ImageError> {
        let mut image = photo.source.image().clone();
        cpu::apply_edit_graph(&mut image, graph)?;
        Ok(image)
    }
}

impl Photo {
    /// Width and height in pixels.
    pub fn size(&self) -> [u32; 2] {
        self.source.image().dimensions().into()
    }
}
