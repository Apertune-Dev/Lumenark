//! Chooses between the GPU and the CPU renderer.

use std::sync::{Mutex, PoisonError};

use apertune_core::EditGraph;
use image::RgbaImage;
use tracing::{info, warn};

use crate::cpu;
use crate::error::ImageError;
use crate::gpu::{GpuRenderer, GpuSource};
use crate::plan::Plan;
use crate::source::Source;
use crate::view::View;

/// Renders photos on the GPU if possible, and otherwise on the CPU.
pub struct Renderer {
    gpu: Option<GpuRenderer>,
    fallback: Mutex<Fallback>,
}

/// Why the CPU is used instead of the GPU.
#[derive(Default)]
struct Fallback {
    /// Reason of the latest failure. Cleared when the GPU works again.
    reason: Option<String>,
    /// Message the user has not seen yet.
    notice: Option<String>,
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
        Self {
            gpu: None,
            fallback: Mutex::default(),
        }
    }

    /// Render on the GPU, with the CPU as fallback.
    pub fn gpu(gpu: GpuRenderer) -> Self {
        Self {
            gpu: Some(gpu),
            fallback: Mutex::default(),
        }
    }

    /// Render on the GPU that draws the window, unless it is only emulated.
    ///
    /// `on_device_lost` is called from any thread when the GPU stops working.
    pub fn for_window(
        adapter: &wgpu::AdapterInfo,
        device: wgpu::Device,
        queue: wgpu::Queue,
        on_device_lost: impl Fn() + Send + 'static,
    ) -> Self {
        let result = if adapter.device_type == wgpu::DeviceType::Cpu {
            Err(ImageError::Gpu("no graphics card found".to_string()))
        } else {
            GpuRenderer::with_lost_callback(device, queue, on_device_lost)
        };
        match result {
            Ok(gpu) => {
                info!(adapter = adapter.name, "Rendering on the GPU");
                Self::gpu(gpu)
            }
            Err(e) => {
                let renderer = Self::cpu();
                renderer.report_fallback(&e);
                renderer
            }
        }
    }

    /// Prepare a photo for rendering. Needed once per photo.
    pub fn prepare(&self, image: RgbaImage) -> Photo {
        let gpu = self.gpu.as_ref().and_then(|gpu| {
            gpu.upload(&image)
                .inspect_err(|e| self.report_fallback(e))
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
        self.on_gpu(photo, |gpu, source| {
            gpu.render_for_display(source, graph, view)
                .map(Preview::Texture)
        })
        .unwrap_or_else(|| cpu::render_view(&photo.source, graph, view).map(Preview::Image))
    }

    /// Render the whole photo at full resolution.
    pub fn render_full(&self, photo: &Photo, graph: &EditGraph) -> Result<RgbaImage, ImageError> {
        if Plan::new(graph)?.uniform_gain() == Some(1.0) {
            // Without edits, keep every pixel exactly as it is.
            return Ok(photo.source.image().clone());
        }
        self.on_gpu(photo, |gpu, source| gpu.render_full(source, graph))
            .unwrap_or_else(|| {
                let mut image = photo.source.image().clone();
                cpu::apply_edit_graph(&mut image, graph)?;
                Ok(image)
            })
    }

    /// A message about falling back to the CPU, once per problem.
    pub fn take_notice(&self) -> Option<String> {
        self.fallback().notice.take()
    }

    /// Whether the GPU stopped working. Its window cannot be drawn any more.
    pub fn is_device_lost(&self) -> bool {
        self.gpu.as_ref().is_some_and(GpuRenderer::is_device_lost)
    }

    /// Use shaders that changed on disk. Returns whether there were any.
    #[cfg(debug_assertions)]
    pub fn reload_changed_shaders(&self) -> bool {
        self.gpu
            .as_ref()
            .is_some_and(GpuRenderer::reload_changed_shaders)
    }

    /// Run `render` on the GPU. `None` if the CPU must do the work instead.
    fn on_gpu<T>(
        &self,
        photo: &Photo,
        render: impl FnOnce(&GpuRenderer, &GpuSource) -> Result<T, ImageError>,
    ) -> Option<Result<T, ImageError>> {
        match render(self.gpu.as_ref()?, photo.gpu.as_ref()?) {
            Err(e @ ImageError::Gpu(_)) => {
                self.report_fallback(&e);
                None
            }
            result => {
                self.fallback().reason = None;
                Some(result)
            }
        }
    }

    /// Log a GPU problem and keep it for the user, unless it is the same as before.
    fn report_fallback(&self, error: &ImageError) {
        let reason = error.to_string();
        let mut fallback = self.fallback();
        if fallback.reason.as_ref() != Some(&reason) {
            warn!(error = reason, "Rendering on the CPU");
            // The full reason can be many lines long and is in the log.
            let summary = reason.lines().next().unwrap_or_default();
            fallback.notice = Some(format!("Using the slower CPU renderer ({summary})"));
            fallback.reason = Some(reason);
        }
    }

    fn fallback(&self) -> std::sync::MutexGuard<'_, Fallback> {
        self.fallback.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Photo {
    /// Width and height in pixels.
    pub fn size(&self) -> [u32; 2] {
        self.source.image().dimensions().into()
    }
}
