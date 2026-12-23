//! Chooses between the GPU and the CPU renderer.

use std::sync::{Mutex, PoisonError};

use image::RgbaImage;
use lumenark_core::{EditGraph, Mask};
use tracing::{info, warn};

use crate::adjust;
use crate::color::{decode_u8, encode, luminance};
use crate::cpu;
use crate::error::ImageError;
use crate::gpu::{GpuHistogram, GpuRenderer, GpuSource};
use crate::histogram::Histogram;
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

/// A histogram that is being calculated.
pub struct HistogramTask(TaskState);

enum TaskState {
    Running(GpuHistogram),
    Finished(Box<Histogram>),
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
    ///
    /// The area that `shown_mask` selects is colored red.
    pub fn preview(
        &self,
        photo: &Photo,
        graph: &EditGraph,
        view: View,
        shown_mask: Option<&Mask>,
    ) -> Result<Preview, ImageError> {
        let mut plan = Plan::new(graph)?;
        if let Some(mask) = shown_mask {
            plan.show_mask(mask);
        }
        self.on_gpu(photo, |gpu, source| {
            gpu.render_for_display(source, &plan, view)
                .map(Preview::Texture)
        })
        .unwrap_or_else(|| Ok(Preview::Image(cpu::render_plan(&photo.source, &plan, view))))
    }

    /// Render the whole photo at full resolution.
    pub fn render_full(&self, photo: &Photo, graph: &EditGraph) -> Result<RgbaImage, ImageError> {
        let plan = Plan::new(graph)?;

        // Fast-path: no edits — return the original pixels exactly.
        if plan.uniform_gain() == Some(1.0) {
            return Ok(photo.source.image().clone());
        }

        // Fast-path: uniform gain (simple exposure) — CPU is faster than GPU
        // round-trip for a single multiply per pixel. The GPU path has texture
        // upload + compute + readback overhead that dominates for simple edits.
        // cpu::apply_edit_graph internally uses the same uniform_gain fast-path.
        if plan.uniform_gain().is_some() {
            let mut image = photo.source.image().clone();
            cpu::apply_edit_graph(&mut image, graph)?;
            return Ok(image);
        }

        // Complex graph — use GPU with CPU fallback.
        self.on_gpu(photo, |gpu, source| gpu.render_full(source, graph))
            .unwrap_or_else(|| {
                let mut image = photo.source.image().clone();
                cpu::apply_edit_graph(&mut image, graph)?;
                Ok(image)
            })
    }

    /// Start calculating the histogram of the whole photo with its edits.
    ///
    /// Without a GPU, the result is ready when this returns.
    pub fn start_histogram(
        &self,
        photo: &Photo,
        graph: &EditGraph,
    ) -> Result<HistogramTask, ImageError> {
        self.on_gpu(photo, |gpu, source| {
            gpu.start_histogram(source, graph).map(TaskState::Running)
        })
        .unwrap_or_else(|| cpu_histogram(photo, graph).map(TaskState::Finished))
        .map(HistogramTask)
    }

    /// The finished histogram, or the task again if it is not ready.
    ///
    /// If the GPU failed, the CPU calculates it from the given photo and edits.
    pub fn finish_histogram(
        &self,
        photo: &Photo,
        graph: &EditGraph,
        task: HistogramTask,
    ) -> Result<Result<Histogram, HistogramTask>, ImageError> {
        let task = match task.0 {
            TaskState::Finished(histogram) => return Ok(Ok(*histogram)),
            TaskState::Running(task) => task,
        };
        self.on_gpu(photo, |gpu, _| {
            let result = gpu.finish_histogram(task)?;
            Ok(result.map_err(|task| HistogramTask(TaskState::Running(task))))
        })
        .unwrap_or_else(|| cpu_histogram(photo, graph).map(|histogram| Ok(*histogram)))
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

fn cpu_histogram(photo: &Photo, graph: &EditGraph) -> Result<Box<Histogram>, ImageError> {
    // Use reduced sampling for CPU fallback — halves computation time
    // compared to the GPU sample rate while staying visually accurate.
    let image = cpu::render_view(
        &photo.source,
        graph,
        crate::histogram::cpu_sample_view(photo.size()),
    )?;
    Ok(Box::new(Histogram::of(&image)))
}

impl Photo {
    /// Width and height in pixels.
    pub fn size(&self) -> [u32; 2] {
        self.source.image().dimensions().into()
    }

    /// Temperature and tint that make the unedited photo grey at a position given
    /// as fractions of its size. `None` if it is too dark there.
    pub fn neutral_white_balance(&self, [x, y]: [f32; 2]) -> Option<[f32; 2]> {
        /// Averages the noise of single pixels.
        const RADIUS: u32 = 2;

        let image = self.source.image();
        let range = |position: f32, side: u32| {
            let center = ((position * side as f32) as u32).min(side - 1);
            center.saturating_sub(RADIUS)..=(center + RADIUS).min(side - 1)
        };
        let mut sum = [0.0; 3];
        let mut count = 0.0;
        for y in range(y, image.height()) {
            for x in range(x, image.width()) {
                let [red, green, blue, _] = image.get_pixel(x, y).0;
                for (sum, value) in sum.iter_mut().zip([red, green, blue]) {
                    *sum += decode_u8(value);
                }
                count += 1.0;
            }
        }
        adjust::neutralize(sum.map(|sum| sum / count))
    }

    /// Brightness of the unedited photo at a position given as fractions of its
    /// size. Matches the values of luminance range masks.
    pub fn luminance_at(&self, [x, y]: [f32; 2]) -> f32 {
        let image = self.source.image();
        let pixel = image.get_pixel(
            ((x * image.width() as f32) as u32).min(image.width() - 1),
            ((y * image.height() as f32) as u32).min(image.height() - 1),
        );
        let [red, green, blue, _] = pixel.0;
        encode(luminance([red, green, blue].map(decode_u8)))
    }
}
