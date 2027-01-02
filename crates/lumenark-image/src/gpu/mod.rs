//! GPU renderer. Runs the same plan as the CPU renderer, one shader pass per step.
//!
//! This module knows nothing about the UI. The desktop app passes in the device
//! that draws its window, so that results can be shown without copying them.

mod filters;
mod params;
mod pipelines;
mod shaders;
mod source;
#[cfg(test)]
mod tests;

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError, mpsc};

use tracing::{error, warn};
use wgpu::util::DeviceExt;

use crate::detail::Filter;
use crate::display::Display;
use crate::error::ImageError;
use crate::glow::Glow;
use crate::histogram::{Histogram, sample_view};
use crate::linear_image::{LinearImage, Pixel};
use crate::plan::{Combine, Operation, Plan, Step};
use crate::repair::Patch;
use crate::view::{Sampling, View};
use params::{
    BrightenParams, CombineParams, LensParams, PieceParams, SampleParams, ShapeParams, table_params,
};
use pipelines::{Pipelines, WORKING_FORMAT};
use shaders::ShaderSources;

pub use source::{GpuSource, ShownPatches};

/// Largest width and height of the pieces that exports are rendered in.
const EXPORT_TILE_SIZE: u32 = 2048;

/// Renders edit graphs with compute shaders.
pub struct GpuRenderer {
    device: wgpu::Device,
    queue: wgpu::Queue,
    shaders: Mutex<Shaders>,
    is_lost: Arc<AtomicBool>,
    /// Working textures kept for the next render.
    pool: Mutex<Pool>,
}

struct Shaders {
    pipelines: Arc<Pipelines>,
    /// What was compiled last, whether it worked or not.
    #[cfg_attr(not(debug_assertions), expect(dead_code))]
    sources: ShaderSources,
}

impl GpuRenderer {
    /// Use an existing device, for example the one that draws the window.
    pub fn new(device: wgpu::Device, queue: wgpu::Queue) -> Result<Self, ImageError> {
        Self::with_lost_callback(device, queue, || {})
    }

    /// Like `new`, and call `on_lost` from any thread when the device stops working.
    pub fn with_lost_callback(
        device: wgpu::Device,
        queue: wgpu::Queue,
        on_lost: impl Fn() + Send + 'static,
    ) -> Result<Self, ImageError> {
        let is_lost = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&is_lost);
        device.set_device_lost_callback(move |reason, message| {
            error!(?reason, message, "Graphics device lost");
            flag.store(true, Ordering::Release);
            on_lost();
        });

        let sources = ShaderSources::embedded();
        let pipelines = catch_errors(&device, &is_lost, || Pipelines::new(&device, &sources))?;
        Ok(Self {
            device,
            queue,
            shaders: Mutex::new(Shaders {
                pipelines: Arc::new(pipelines),
                sources,
            }),
            is_lost,
            pool: Mutex::default(),
        })
    }

    /// Create a device of its own, for use without a window.
    pub fn headless() -> Result<Self, ImageError> {
        let instance = wgpu::Instance::default();
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            ..Default::default()
        }))
        .map_err(|e| ImageError::Gpu(format!("no graphics adapter found: {e}")))?;
        Self::from_adapter(&adapter)
    }

    fn from_adapter(adapter: &wgpu::Adapter) -> Result<Self, ImageError> {
        let descriptor = wgpu::DeviceDescriptor {
            label: Some("lumenark"),
            required_limits: adapter.limits(),
            ..Default::default()
        };
        let (device, queue) = pollster::block_on(adapter.request_device(&descriptor))
            .map_err(|e| ImageError::Gpu(e.to_string()))?;
        Self::new(device, queue)
    }

    /// Whether the device stopped working. It cannot be used again.
    pub fn is_device_lost(&self) -> bool {
        self.is_lost.load(Ordering::Acquire)
    }

    /// Use shaders that changed on disk since the build or the last call.
    ///
    /// Returns whether new shaders are in use. If they do not compile, the
    /// previous ones stay.
    #[cfg(debug_assertions)]
    pub fn reload_changed_shaders(&self) -> bool {
        let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/src/gpu/shaders");
        self.reload_shaders(folder.as_ref())
    }

    #[cfg(debug_assertions)]
    fn reload_shaders(&self, folder: &std::path::Path) -> bool {
        // Fails while an editor replaces a file. The next call tries again.
        let Ok(sources) = ShaderSources::read(folder) else {
            return false;
        };
        let _guard = self.lock();
        let mut shaders = self.shaders.lock().unwrap_or_else(PoisonError::into_inner);
        if shaders.sources == sources {
            return false;
        }
        let result = self.catch_errors(|| Pipelines::new(&self.device, &sources));
        shaders.sources = sources;
        match result {
            Ok(pipelines) => {
                tracing::info!("Reloaded shaders");
                shaders.pipelines = Arc::new(pipelines);
                true
            }
            Err(e) => {
                error!(error = %e, "Cannot reload shaders, keeping the previous ones");
                false
            }
        }
    }

    fn pipelines(&self) -> Arc<Pipelines> {
        let shaders = self.shaders.lock().unwrap_or_else(PoisonError::into_inner);
        Arc::clone(&shaders.pipelines)
    }

    fn catch_errors<T>(&self, work: impl FnOnce() -> T) -> Result<T, ImageError> {
        catch_errors(&self.device, &self.is_lost, work)
    }

    /// Let finished GPU work call its callbacks.
    fn poll(&self, how: wgpu::PollType) -> Result<(), ImageError> {
        self.catch_errors(|| self.device.poll(how))?
            .map_err(|e| ImageError::Gpu(e.to_string()))?;
        Ok(())
    }

    /// Copy a photo to GPU memory. Needed once per photo.
    pub fn upload(&self, image: &LinearImage) -> Result<GpuSource, ImageError> {
        check_size([image.width(), image.height()])?;
        let _guard = self.lock();
        self.catch_errors(|| GpuSource::upload(&self.device, &self.queue, &self.pipelines(), image))
    }

    /// Make a photo in GPU memory contain exactly these patches, as long as the result is
    /// kept. `original` is the photo without them.
    pub(crate) fn show_patches<'a>(
        &self,
        source: &'a GpuSource,
        original: &LinearImage,
        patches: &[Arc<Patch>],
    ) -> Result<ShownPatches<'a>, ImageError> {
        let (device, queue) = (&self.device, &self.queue);
        self.catch_errors(|| {
            source.show_patches(device, queue, &self.pipelines(), original, patches)
        })
    }

    /// Render part of a photo to a texture in linear light.
    ///
    /// Returns once the work is submitted and any actual f32 lens validation has been read
    /// back. Without lens correction, the GPU may still be busy with the submitted work.
    fn render(
        &self,
        source: &GpuSource,
        plan: &Plan,
        view: View,
    ) -> Result<wgpu::Texture, ImageError> {
        check_size(view.output)?;
        let mut pool = self.lock();
        let result = match self.catch_errors(|| self.run(plan, source, view, &mut pool)) {
            Ok(result) => result,
            Err(e) => Err(e),
        };
        if result.is_err() {
            // Textures that could not be created must not be used again.
            pool.textures.clear();
        }
        result
    }

    /// Render part of a photo to a texture that `egui` can draw.
    pub(crate) fn render_for_display(
        &self,
        source: &GpuSource,
        plan: &Plan,
        view: View,
        display: &Display,
    ) -> Result<wgpu::Texture, ImageError> {
        let linear = self.render(source, plan, view)?;
        let mut pool = self.lock();
        let shown = self.catch_errors(|| {
            let output = working_texture(&self.device, view.output);
            let [red, green, blue] = display.matrix().map(|[r, g, b]| [r, g, b, 0.0]);
            let headroom = [display.headroom().unwrap_or(0.0), 0.0, 0.0, 0.0];
            let params = [red, green, blue, headroom];
            let params = self.buffer(&params, wgpu::BufferUsages::UNIFORM);
            let table = self.buffer(display.table(), wgpu::BufferUsages::STORAGE);
            let mut encoder = self.device.create_command_encoder(&Default::default());
            dispatch(
                &self.device,
                &mut encoder,
                &self.pipelines().display,
                &[
                    wgpu::BindingResource::TextureView(&linear.create_view(&Default::default())),
                    wgpu::BindingResource::TextureView(&output.create_view(&Default::default())),
                    params.as_entire_binding(),
                    table.as_entire_binding(),
                ],
                view.output,
            );
            self.queue.submit([encoder.finish()]);
            output
        })?;
        pool.textures.push(linear);
        Ok(shown)
    }

    fn buffer<T: bytemuck::Pod>(&self, data: &[T], usage: wgpu::BufferUsages) -> wgpu::Buffer {
        let descriptor = wgpu::util::BufferInitDescriptor {
            label: None,
            contents: bytemuck::cast_slice(data),
            usage,
        };
        self.device.create_buffer_init(&descriptor)
    }

    /// Render part of a photo and copy the result back.
    pub(crate) fn render_to_image(
        &self,
        source: &GpuSource,
        plan: &Plan,
        view: View,
    ) -> Result<LinearImage, ImageError> {
        let linear = self.render(source, plan, view)?;
        let mut pool = self.lock();
        let (buffer, bytes_per_row) = self.catch_errors(|| self.copy_to_buffer(&linear))?;
        let image = self.read_back(&buffer, bytes_per_row, view.output)?;
        pool.textures.push(linear);
        Ok(image)
    }

    /// Render the whole photo at full resolution.
    ///
    /// Works in tiles, so the result may be larger than a texture can be.
    pub(crate) fn render_full(
        &self,
        source: &GpuSource,
        plan: &Plan,
    ) -> Result<LinearImage, ImageError> {
        self.render_tiles(source, plan, EXPORT_TILE_SIZE)
    }

    fn render_tiles(
        &self,
        source: &GpuSource,
        plan: &Plan,
        tile_size: u32,
    ) -> Result<LinearImage, ImageError> {
        let [width, height] = plan.geometry.output_size(source.size);
        // All tiles have the same size, so that they can share textures. Tiles
        // at the right and bottom reach beyond the result and are cut off.
        let tile = [width, height].map(|side| side.min(tile_size));
        let mut result = LinearImage::new(width, height);
        for y in (0..height).step_by(tile[1] as usize) {
            for x in (0..width).step_by(tile[0] as usize) {
                let view = View {
                    origin: [x as f32, y as f32],
                    ..View::full(tile)
                };
                let rendered = self.render_to_image(source, plan, view)?;
                result.copy_tile(&rendered, [x, y]);
            }
        }
        Ok(result)
    }

    /// Start counting the tones of an edited photo. Does not wait for the GPU.
    pub(crate) fn start_histogram(
        &self,
        source: &GpuSource,
        plan: &Plan,
        headroom: Option<f32>,
    ) -> Result<GpuHistogram, ImageError> {
        let linear = self.render(
            source,
            plan,
            sample_view(plan.geometry.output_size(source.size)),
        )?;
        let mut pool = self.lock();
        let task = self.catch_errors(|| self.count_tones(&linear, headroom))?;
        pool.textures.push(linear);
        Ok(task)
    }

    fn count_tones(&self, linear: &wgpu::Texture, headroom: Option<f32>) -> GpuHistogram {
        let size = size_of::<Histogram>() as u64;
        let create_buffer = |usage| {
            self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("histogram"),
                size,
                usage,
                mapped_at_creation: false,
            })
        };
        let headroom = [headroom.unwrap_or(0.0), 0.0, 0.0, 0.0];
        let headroom = self.buffer(&[headroom], wgpu::BufferUsages::UNIFORM);
        // New buffers contain zeros.
        let counters = create_buffer(wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC);
        let buffer = create_buffer(wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ);

        let mut encoder = self.device.create_command_encoder(&Default::default());
        dispatch(
            &self.device,
            &mut encoder,
            &self.pipelines().histogram,
            &[
                wgpu::BindingResource::TextureView(&linear.create_view(&Default::default())),
                counters.as_entire_binding(),
                headroom.as_entire_binding(),
            ],
            [linear.width(), linear.height()],
        );
        encoder.copy_buffer_to_buffer(&counters, 0, &buffer, 0, size);
        self.queue.submit([encoder.finish()]);

        let (sender, is_mapped) = mpsc::channel();
        buffer
            .slice(..)
            .map_async(wgpu::MapMode::Read, move |result| {
                // Sending fails only if nobody waits for this histogram any more.
                let _ = sender.send(result);
            });
        GpuHistogram { buffer, is_mapped }
    }

    /// The finished histogram, or the task again if the GPU is still busy.
    pub fn finish_histogram(
        &self,
        task: GpuHistogram,
    ) -> Result<Result<Histogram, GpuHistogram>, ImageError> {
        let _guard = self.lock();
        self.poll(wgpu::PollType::Poll)?;
        match task.is_mapped.try_recv() {
            Err(mpsc::TryRecvError::Empty) => Ok(Err(task)),
            Ok(Ok(())) => {
                let bytes = task.buffer.slice(..).get_mapped_range();
                let bytes = bytes.map_err(|e| ImageError::Gpu(e.to_string()))?;
                Ok(Ok(bytemuck::pod_read_unaligned(&bytes)))
            }
            Ok(Err(e)) => Err(ImageError::Gpu(e.to_string())),
            Err(e) => Err(ImageError::Gpu(e.to_string())),
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Pool> {
        // The pool only holds reusable textures, so it is valid even after a panic.
        self.pool.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn run(
        &self,
        plan: &Plan,
        source: &GpuSource,
        view: View,
        pool: &mut Pool,
    ) -> Result<wgpu::Texture, ImageError> {
        let edited = self.run_edits(plan, source, view, pool)?;
        let Some(glow) = &plan.glow else {
            return Ok(edited);
        };
        // The renderer uses the CPU without it.
        let Some(map) = &glow.map.gpu else {
            return Ok(edited);
        };
        let mut frame = self.frame(plan, source, view, pool)?;
        frame.sampling = Glow::sampling(plan, view, source.size)?;
        let factors = frame.sample_level(map, glow.view(view, source.size));
        let result = frame.brighten(&edited, &factors, glow);
        self.queue.submit([frame.encoder.finish()]);
        for error in &frame.lens_errors {
            self.check_lens_error(error)?;
        }
        pool.textures.extend([edited, factors]);
        Ok(result)
    }

    fn run_edits(
        &self,
        plan: &Plan,
        source: &GpuSource,
        view: View,
        pool: &mut Pool,
    ) -> Result<wgpu::Texture, ImageError> {
        let Some((inner, start, step)) = view.before_filters(plan) else {
            return self.run_steps(plan, source, view, pool);
        };
        let rendered = self.run_steps(plan, source, inner, pool)?;
        let mut frame = self.frame(plan, source, view, pool)?;
        let result = frame.cut_out(&rendered, start, step);
        self.queue.submit([frame.encoder.finish()]);
        for error in &frame.lens_errors {
            self.check_lens_error(error)?;
        }
        pool.textures.push(rendered);
        Ok(result)
    }

    fn frame<'a>(
        &'a self,
        plan: &Plan,
        source: &GpuSource,
        view: View,
        pool: &'a mut Pool,
    ) -> Result<Frame<'a>, ImageError> {
        pool.keep_size(view.output);
        Ok(Frame {
            renderer: self,
            pipelines: self.pipelines(),
            encoder: self.device.create_command_encoder(&Default::default()),
            view,
            sampling: view.sampling(plan, source.size)?,
            image_size: source.size.map(|side| side as f32),
            pool,
            lens_errors: Vec::new(),
        })
    }

    /// Run all steps. Filters give wrong results near the edges, see [`View::before_filters`].
    fn run_steps(
        &self,
        plan: &Plan,
        source: &GpuSource,
        view: View,
        pool: &mut Pool,
    ) -> Result<wgpu::Texture, ImageError> {
        let mut frame = self.frame(plan, source, view, pool)?;

        let original = frame.sample(source);
        let mut current = original.clone();
        let mut backdrops: Vec<wgpu::Texture> = Vec::new();
        let mut sharp: Option<wgpu::Texture> = None;
        // The photo for ranges in masks.
        let mut smoothed: Vec<(Filter, wgpu::Texture)> = Vec::new();

        // Fuse consecutive uniform Gain steps into single passes.
        // N exposure layers with no mask become 1 compute pass instead of N.
        // This is the primary optimization for multi-layer preview latency.
        let fused_steps = fuse_uniform_gains(&plan.steps);

        for step in &fused_steps {
            let (below, operation, combine) = match step {
                Step::BeginGroup => {
                    backdrops.push(current.clone());
                    continue;
                }
                // Filters are left out if they cannot be calculated.
                Step::Filter(_) if view.full_detail => continue,
                Step::AiSharpen(_) if view.full_detail => continue,
                Step::AiSharpen(amount) => {
                    let sharper = plan.sharper.as_ref();
                    let Some(source) = sharper.and_then(|sharper| sharper.photo.gpu.as_ref())
                    else {
                        continue;
                    };
                    let sharp = sharp.get_or_insert_with(|| frame.sample(source));
                    let result = frame.reveal(&current, &original, sharp, *amount);
                    if current != original && !backdrops.contains(&current) {
                        frame.pool.textures.push(current);
                    }
                    current = result;
                    continue;
                }
                // The renderer uses the CPU for these.
                Step::Effect(_) => continue,
                Step::Filter(filter) => {
                    if let Some(result) = frame.filter(&current, filter) {
                        if current != original && !backdrops.contains(&current) {
                            frame.pool.textures.push(current);
                        }
                        current = result;
                    }
                    continue;
                }
                Step::Apply(operation, combine) => (current.clone(), operation, combine),
                Step::EndGroup(combine) => {
                    let Some(below) = backdrops.pop() else {
                        continue;
                    };
                    (below, &Operation::Gain(1.0), combine)
                }
            };
            if let Some(filter) = combine.smoothing.filter(|_| !view.full_detail)
                && !smoothed.iter().any(|(other, _)| *other == filter)
                && let Some(guide) = frame.filter(&original, &filter)
            {
                smoothed.push((filter, guide));
            }
            let guide = smoothed
                .iter()
                .find(|(filter, _)| Some(*filter) == combine.smoothing)
                .map_or(&original, |(_, guide)| guide);
            let result = frame.combine(&below, &current, guide, operation, combine);

            // Reuse textures that no later step reads.
            let mut finished = vec![current];
            if finished[0] != below {
                finished.push(below);
            }
            for texture in finished {
                if texture != original && !backdrops.contains(&texture) {
                    frame.pool.textures.push(texture);
                }
            }
            current = result;
        }

        self.queue.submit([frame.encoder.finish()]);
        for error in &frame.lens_errors {
            self.check_lens_error(error)?;
        }
        let guides = smoothed.into_iter().map(|(_, guide)| guide);
        frame.pool.textures.extend(guides);
        frame.pool.textures.extend(sharp);
        if current != original {
            frame.pool.textures.push(original);
        }
        Ok(current)
    }

    /// Copy a texture to a buffer the CPU can read.
    fn copy_to_buffer(&self, linear: &wgpu::Texture) -> (wgpu::Buffer, u32) {
        let bytes_per_row = (linear.width() * size_of::<Pixel>() as u32)
            .next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("readback"),
            size: u64::from(bytes_per_row) * u64::from(linear.height()),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });

        let mut encoder = self.device.create_command_encoder(&Default::default());
        encoder.copy_texture_to_buffer(
            linear.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(bytes_per_row),
                    rows_per_image: None,
                },
            },
            linear.size(),
        );
        self.queue.submit([encoder.finish()]);
        (buffer, bytes_per_row)
    }

    /// Wait for the GPU and copy the buffer into an image.
    fn read_back(
        &self,
        buffer: &wgpu::Buffer,
        bytes_per_row: u32,
        [width, height]: [u32; 2],
    ) -> Result<LinearImage, ImageError> {
        let (sender, receiver) = mpsc::channel();
        let slice = buffer.slice(..);
        self.catch_errors(|| {
            slice.map_async(wgpu::MapMode::Read, move |result| {
                // Sending fails only if the receiver is gone, and then nobody is waiting.
                let _ = sender.send(result);
            });
        })?;
        self.poll(wgpu::PollType::wait_indefinitely())?;
        receiver
            .recv()
            .map_err(|e| ImageError::Gpu(e.to_string()))?
            .map_err(|e| ImageError::Gpu(e.to_string()))?;

        let mut pixels = Vec::with_capacity(width as usize * height as usize);
        let bytes = slice
            .get_mapped_range()
            .map_err(|e| ImageError::Gpu(e.to_string()))?;
        for row in bytes.chunks(bytes_per_row as usize) {
            let row = &row[..width as usize * size_of::<Pixel>()];
            pixels.extend_from_slice(bytemuck::cast_slice::<u8, Pixel>(row));
        }
        LinearImage::from_pixels(width, height, pixels)
            .ok_or(ImageError::InvalidDimensions { width, height })
    }

    /// Return the actual f32 lens validation result recorded by the compute shader.
    fn check_lens_error(&self, buffer: &wgpu::Buffer) -> Result<(), ImageError> {
        let (sender, receiver) = mpsc::channel();
        let slice = buffer.slice(..);
        self.catch_errors(|| {
            slice.map_async(wgpu::MapMode::Read, move |result| {
                let _ = sender.send(result);
            });
        })?;
        self.poll(wgpu::PollType::wait_indefinitely())?;
        receiver
            .recv()
            .map_err(|e| ImageError::Gpu(e.to_string()))?
            .map_err(|e| ImageError::Gpu(e.to_string()))?;
        let bytes = slice
            .get_mapped_range()
            .map_err(|e| ImageError::Gpu(e.to_string()))?;
        if bytemuck::pod_read_unaligned::<u32>(&bytes) == 0 {
            Ok(())
        } else {
            warn!("Lens correction is outside the supported numeric range on the GPU");
            Err(ImageError::LensCorrection)
        }
    }
}

/// Working textures that no render uses at the moment.
#[derive(Default)]
struct Pool {
    textures: Vec<wgpu::Texture>,
    /// The last sizes used. During a drag, histograms alternate with previews of two sizes,
    /// for which filters need larger textures as well.
    sizes: [[u32; 2]; 5],
}

impl Pool {
    /// Free textures of sizes that were not used recently.
    fn keep_size(&mut self, size: [u32; 2]) {
        // The size moves to the front, and replaces the oldest one if it is new.
        let last = self.sizes.len() - 1;
        let index = self.sizes.iter().position(|other| *other == size);
        let index = index.unwrap_or(last);
        self.sizes[..=index].rotate_right(1);
        self.sizes[0] = size;
        let sizes = self.sizes;
        self.textures
            .retain(|texture| sizes.contains(&[texture.width(), texture.height()]));
    }

    fn take(&mut self, size: [u32; 2]) -> Option<wgpu::Texture> {
        let index = self
            .textures
            .iter()
            .position(|texture| [texture.width(), texture.height()] == size)?;
        Some(self.textures.swap_remove(index))
    }
}

/// A histogram the GPU is still working on.
pub struct GpuHistogram {
    buffer: wgpu::Buffer,
    is_mapped: mpsc::Receiver<Result<(), wgpu::BufferAsyncError>>,
}

/// Commands and textures of one render.
struct Frame<'a> {
    renderer: &'a GpuRenderer,
    pipelines: Arc<Pipelines>,
    encoder: wgpu::CommandEncoder,
    view: View,
    sampling: Sampling,
    image_size: [f32; 2],
    pool: &'a mut Pool,
    /// Readback buffers for actual f32 lens errors in submitted sample passes.
    lens_errors: Vec<wgpu::Buffer>,
}

impl Frame<'_> {
    /// Copy the visible part of the photo at output size.
    fn sample(&mut self, source: &GpuSource) -> wgpu::Texture {
        self.sample_level(source, self.view)
    }

    /// The same, with the mipmap level for another view. `source` covers the whole photo, but
    /// can have fewer pixels.
    fn sample_level(&mut self, source: &GpuSource, view: View) -> wgpu::Texture {
        let level = view.mip_level(source.texture.mip_level_count());
        let at_level = |side: u32| (side >> level).max(1);
        let level_size = source.size.map(at_level);
        let params = SampleParams {
            origin: self.sampling.frame.origin,
            across: self.sampling.frame.across,
            down: self.sampling.frame.down,
            level_scale: [0, 1].map(|axis| level_size[axis] as f32 / self.image_size[axis]),
            level_size,
            tile_size: source.tile_size.map(at_level),
            level,
            columns: source.size[0].div_ceil(source.tile_size[0]),
            is_sharp: self.sampling.is_sharp.into(),
            lens: LensParams::new(self.sampling.warp.as_ref()),
            weight: self.sampling.frame.weight,
            padding: 0,
        };
        self.sample_texture(params, &source.texture)
    }

    /// Read a texture at the positions that `params` describe.
    fn sample_texture(&mut self, params: SampleParams, texture: &wgpu::Texture) -> wgpu::Texture {
        let validate_lens = params.lens.is_used();
        let params = self.buffer(&[params], wgpu::BufferUsages::UNIFORM);
        let tiles = texture.create_view(&wgpu::TextureViewDescriptor {
            dimension: Some(wgpu::TextureViewDimension::D2Array),
            ..Default::default()
        });

        let output = self.working_texture();
        // The binding exists even without a lens because it is part of the shader layout.
        // Only an active lens needs a readback and a wait after submission.
        let lens_error = self.buffer(
            &[0u32],
            wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        );
        let readback = validate_lens.then(|| {
            self.renderer.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("lens error readback"),
                size: size_of::<u32>() as u64,
                usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                mapped_at_creation: false,
            })
        });
        self.dispatch(
            |pipelines| &pipelines.sample,
            &[
                params.as_entire_binding(),
                wgpu::BindingResource::TextureView(&tiles),
                wgpu::BindingResource::TextureView(&output.create_view(&Default::default())),
                lens_error.as_entire_binding(),
            ],
        );
        if let Some(buffer) = readback {
            self.encoder
                .copy_buffer_to_buffer(&lens_error, 0, &buffer, 0, size_of::<u32>() as u64);
            self.lens_errors.push(buffer);
        }
        output
    }

    /// Multiply light with the factors of a gain map.
    fn brighten(
        &mut self,
        photo: &wgpu::Texture,
        factors: &wgpu::Texture,
        glow: &Glow,
    ) -> wgpu::Texture {
        let params = BrightenParams {
            weight: glow.weight,
            is_gray: glow.is_gray.into(),
            padding: [0; 2],
        };
        let params = self.buffer(&[params], wgpu::BufferUsages::UNIFORM);
        let output = self.working_texture();
        let [photo, factors, target] =
            [photo, factors, &output].map(|t| t.create_view(&Default::default()));
        self.dispatch(
            |pipelines| &pipelines.brighten,
            &[
                wgpu::BindingResource::TextureView(&photo),
                wgpu::BindingResource::TextureView(&factors),
                wgpu::BindingResource::TextureView(&target),
                params.as_entire_binding(),
            ],
        );
        output
    }

    /// Use as much as `amount` of the difference between the photo and its sharp version.
    fn reveal(
        &mut self,
        edited: &wgpu::Texture,
        soft: &wgpu::Texture,
        sharp: &wgpu::Texture,
        amount: f32,
    ) -> wgpu::Texture {
        let amount = self.buffer(&[amount], wgpu::BufferUsages::UNIFORM);
        let output = self.working_texture();
        let [edited, soft, sharp, target] =
            [edited, soft, sharp, &output].map(|t| t.create_view(&Default::default()));
        self.dispatch(
            |pipelines| &pipelines.reveal,
            &[
                wgpu::BindingResource::TextureView(&edited),
                wgpu::BindingResource::TextureView(&soft),
                wgpu::BindingResource::TextureView(&sharp),
                wgpu::BindingResource::TextureView(&target),
                amount.as_entire_binding(),
            ],
        );
        output
    }

    /// Apply `operation` to `adjusted`, and blend the result with `below`.
    fn combine(
        &mut self,
        below: &wgpu::Texture,
        adjusted: &wgpu::Texture,
        original: &wgpu::Texture,
        operation: &Operation,
        combine: &Combine,
    ) -> wgpu::Texture {
        let params = CombineParams::new(self.sampling, self.image_size, operation, combine);
        let params = self.buffer(&[params], wgpu::BufferUsages::UNIFORM);
        let shapes = ShapeParams::for_mask(combine.mask.as_ref(), &combine.prepared);
        let shapes = self.buffer(&shapes, wgpu::BufferUsages::STORAGE);
        let (pieces, points) = PieceParams::prepared(&combine.prepared, self.image_size);
        let pieces = self.buffer(&pieces, wgpu::BufferUsages::STORAGE);
        let points = self.buffer(&points, wgpu::BufferUsages::STORAGE);

        let table = table_params(operation);
        let table = self.buffer(&table, wgpu::BufferUsages::STORAGE);

        let output = self.working_texture();
        let [below, adjusted, original, target] =
            [below, adjusted, original, &output].map(|t| t.create_view(&Default::default()));
        self.dispatch(
            |pipelines| &pipelines.combine,
            &[
                params.as_entire_binding(),
                shapes.as_entire_binding(),
                wgpu::BindingResource::TextureView(&below),
                wgpu::BindingResource::TextureView(&adjusted),
                wgpu::BindingResource::TextureView(&original),
                wgpu::BindingResource::TextureView(&target),
                pieces.as_entire_binding(),
                points.as_entire_binding(),
                table.as_entire_binding(),
            ],
        );
        output
    }

    fn dispatch(
        &mut self,
        pipeline: impl FnOnce(&Pipelines) -> &wgpu::ComputePipeline,
        bindings: &[wgpu::BindingResource<'_>],
    ) {
        let pipeline = pipeline(&self.pipelines);
        let device = &self.renderer.device;
        dispatch(
            device,
            &mut self.encoder,
            pipeline,
            bindings,
            self.view.output,
        );
    }

    fn buffer<T: bytemuck::Pod>(&self, data: &[T], usage: wgpu::BufferUsages) -> wgpu::Buffer {
        self.renderer.buffer(data, usage)
    }

    fn working_texture(&mut self) -> wgpu::Texture {
        self.pool
            .take(self.view.output)
            .unwrap_or_else(|| working_texture(&self.renderer.device, self.view.output))
    }
}

fn working_texture(device: &wgpu::Device, [width, height]: [u32; 2]) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some("working"),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: WORKING_FORMAT,
        usage: wgpu::TextureUsages::STORAGE_BINDING
            | wgpu::TextureUsages::TEXTURE_BINDING
            | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    })
}

/// Run a compute shader over `size` pixels. Bindings are numbered in order.
fn dispatch(
    device: &wgpu::Device,
    encoder: &mut wgpu::CommandEncoder,
    pipeline: &wgpu::ComputePipeline,
    bindings: &[wgpu::BindingResource<'_>],
    size: [u32; 2],
) {
    /// Must match `@workgroup_size` in the shaders.
    const WORKGROUP_SIZE: u32 = 8;

    let entries: Vec<_> = (0..)
        .zip(bindings)
        .map(|(binding, resource)| wgpu::BindGroupEntry {
            binding,
            resource: resource.clone(),
        })
        .collect();
    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &pipeline.get_bind_group_layout(0),
        entries: &entries,
    });
    let mut pass = encoder.begin_compute_pass(&Default::default());
    pass.set_pipeline(pipeline);
    pass.set_bind_group(0, &bind_group, &[]);
    let [columns, rows] = size.map(|side| side.div_ceil(WORKGROUP_SIZE));
    pass.dispatch_workgroups(columns, rows, 1);
}

fn check_size([width, height]: [u32; 2]) -> Result<(), ImageError> {
    if width == 0 || height == 0 {
        return Err(ImageError::InvalidDimensions { width, height });
    }
    Ok(())
}

/// Fuse consecutive uniform Gain steps into single steps.
///
/// When multiple layers apply only exposure (Gain) with no mask and Normal
/// blend mode, they can be merged into one compute pass. The combined gain
/// accounts for each layer's opacity:
///
/// ```text
/// effective_multiplier = 1 + (gain - 1) * opacity
/// combined = product of all effective multipliers
/// fused_gain = combined (with opacity 1.0)
/// ```
///
/// This reduces N exposure layers from N compute passes to 1, which is the
/// primary optimization for multi-layer preview latency. Group boundaries
/// (BeginGroup/EndGroup) and non-uniform steps (masks, blend modes) are
/// preserved as-is.
fn fuse_uniform_gains(steps: &[Step]) -> Vec<Step> {
    let mut fused: Vec<Step> = Vec::with_capacity(steps.len());
    let mut pending_gain: Option<f32> = None;

    for step in steps {
        match step {
            Step::Apply(Operation::Gain(gain), combine) if combine.is_uniform() => {
                let multiplier = 1.0 + (gain - 1.0) * combine.opacity;
                pending_gain = Some(pending_gain.map_or(multiplier, |p| p * multiplier));
            }
            _ => {
                // Flush any pending fused gain before this step.
                if let Some(gain) = pending_gain.take() {
                    fused.push(Step::Apply(Operation::Gain(gain), Combine::REPLACE));
                }
                fused.push(step.clone());
            }
        }
    }

    // Flush any remaining pending gain.
    if let Some(gain) = pending_gain {
        fused.push(Step::Apply(Operation::Gain(gain), Combine::REPLACE));
    }

    fused
}

/// Run GPU calls and return their errors, which would otherwise end the app.
///
/// `wgpu` reports most errors to error scopes, but panics in some calls when the
/// device is lost. Both are returned as errors, so that the CPU can take over.
fn catch_errors<T>(
    device: &wgpu::Device,
    is_lost: &AtomicBool,
    work: impl FnOnce() -> T,
) -> Result<T, ImageError> {
    let check_device = || {
        if is_lost.load(Ordering::Acquire) {
            return Err(ImageError::Gpu("graphics device lost".to_string()));
        }
        Ok(())
    };
    check_device()?;

    let out_of_memory = device.push_error_scope(wgpu::ErrorFilter::OutOfMemory);
    let validation = device.push_error_scope(wgpu::ErrorFilter::Validation);
    let result = catch_unwind(AssertUnwindSafe(work));
    // Scopes must be closed in reverse order.
    let errors = [
        pollster::block_on(validation.pop()),
        pollster::block_on(out_of_memory.pop()),
    ];

    let result = match errors.into_iter().flatten().next() {
        Some(error) => Err(ImageError::Gpu(error.to_string())),
        None => result.map_err(|_| ImageError::Gpu("graphics driver call failed".to_string())),
    };
    if result.is_err() {
        // The device may have been lost without calling the callback yet. That
        // happens once earlier work is done. Waiting can panic on a lost device.
        let _ = catch_unwind(AssertUnwindSafe(|| {
            device.poll(wgpu::PollType::wait_indefinitely())
        }));
    }
    check_device()?;
    result
}

#[cfg(test)]
mod fuse_tests {
    use super::*;
    use lumenark_core::BlendMode;

    fn gain_step(gain: f32, opacity: f32) -> Step {
        Step::Apply(
            Operation::Gain(gain),
            Combine::new(BlendMode::Normal, opacity, None),
        )
    }

    #[test]
    fn test_fuse_consecutive_uniform_gains() {
        let steps = vec![
            gain_step(2.0, 1.0), // multiplier: 2.0
            gain_step(0.5, 1.0), // multiplier: 0.5
            gain_step(1.5, 0.5), // multiplier: 1.0 + 0.5*0.5 = 1.25
        ];
        let fused = fuse_uniform_gains(&steps);
        assert_eq!(fused.len(), 1, "3 uniform gains should fuse to 1 step");
        // Combined: 2.0 * 0.5 * 1.25 = 1.25
        if let Step::Apply(Operation::Gain(g), _) = &fused[0] {
            assert!((g - 1.25).abs() < 1e-5, "expected 1.25, got {g}");
        } else {
            panic!("expected Gain step");
        }
    }

    #[test]
    fn test_fuse_preserves_non_uniform_steps() {
        let masked = Step::Apply(
            Operation::Gain(2.0),
            Combine::new(
                BlendMode::Normal,
                1.0,
                Some(lumenark_core::Mask::new(vec![])),
            ),
        );
        let steps = vec![gain_step(2.0, 1.0), masked.clone(), gain_step(0.5, 1.0)];
        let fused = fuse_uniform_gains(&steps);
        assert_eq!(fused.len(), 3, "masked step breaks the fuse chain");
    }

    #[test]
    fn test_fuse_preserves_group_boundaries() {
        let steps = vec![
            gain_step(2.0, 1.0),
            Step::BeginGroup,
            gain_step(0.5, 1.0),
            Step::EndGroup(Combine::REPLACE),
        ];
        let fused = fuse_uniform_gains(&steps);
        assert_eq!(fused.len(), 4, "group boundaries are preserved");
    }

    #[test]
    fn test_fuse_empty_steps() {
        let fused = fuse_uniform_gains(&[]);
        assert!(fused.is_empty());
    }

    #[test]
    fn test_fuse_single_step() {
        let steps = vec![gain_step(2.0, 1.0)];
        let fused = fuse_uniform_gains(&steps);
        assert_eq!(fused.len(), 1);
    }

    #[test]
    fn test_fuse_with_opacity() {
        // gain=3.0, opacity=0.5 → multiplier = 1 + (3-1)*0.5 = 2.0
        // gain=2.0, opacity=1.0 → multiplier = 2.0
        // combined = 2.0 * 2.0 = 4.0
        let steps = vec![gain_step(3.0, 0.5), gain_step(2.0, 1.0)];
        let fused = fuse_uniform_gains(&steps);
        assert_eq!(fused.len(), 1);
        if let Step::Apply(Operation::Gain(g), _) = &fused[0] {
            assert!((g - 4.0).abs() < 1e-5, "expected 4.0, got {g}");
        } else {
            panic!("expected Gain step");
        }
    }
}
