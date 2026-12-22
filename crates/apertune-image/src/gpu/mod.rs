//! GPU renderer. Runs the same plan as the CPU renderer, one shader pass per step.
//!
//! This module knows nothing about the UI. The desktop app passes in the device
//! that draws its window, so that results can be shown without copying them.

mod params;
mod pipelines;
mod source;
#[cfg(test)]
mod tests;

use std::sync::{Mutex, PoisonError, mpsc};

use apertune_core::EditGraph;
use image::RgbaImage;
use wgpu::util::DeviceExt;

use crate::error::ImageError;
use crate::plan::{Combine, Operation, Plan, Step};
use crate::view::View;
use params::{CombineParams, SampleParams, ShapeParams};
use pipelines::{Pipelines, WORKING_FORMAT};

pub use source::GpuSource;

/// Renders edit graphs with compute shaders.
pub struct GpuRenderer {
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipelines: Pipelines,
    /// Working textures kept for the next render.
    ///
    /// The lock is held during all GPU work, because error scopes belong to the
    /// whole device and must not overlap between threads.
    pool: Mutex<Vec<wgpu::Texture>>,
}

impl GpuRenderer {
    /// Use an existing device, for example the one that draws the window.
    pub fn new(device: wgpu::Device, queue: wgpu::Queue) -> Result<Self, ImageError> {
        let pipelines = catch_errors(&device, || Pipelines::new(&device))?;
        Ok(Self {
            device,
            queue,
            pipelines,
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
        .ok_or_else(|| ImageError::Gpu("no graphics adapter found".to_string()))?;
        Self::from_adapter(&adapter)
    }

    fn from_adapter(adapter: &wgpu::Adapter) -> Result<Self, ImageError> {
        let descriptor = wgpu::DeviceDescriptor {
            label: Some("apertune"),
            required_limits: adapter.limits(),
            ..Default::default()
        };
        let (device, queue) = pollster::block_on(adapter.request_device(&descriptor, None))
            .map_err(|e| ImageError::Gpu(e.to_string()))?;
        Self::new(device, queue)
    }

    /// Copy a photo to GPU memory. Needed once per photo.
    pub fn upload(&self, image: &RgbaImage) -> Result<GpuSource, ImageError> {
        check_size([image.width(), image.height()])?;
        let _guard = self.lock();
        catch_errors(&self.device, || {
            GpuSource::upload(&self.device, &self.queue, &self.pipelines, image)
        })
    }

    /// Render part of a photo to a texture in linear light.
    ///
    /// Returns once the work is submitted. The GPU may still be busy with it.
    pub fn render(
        &self,
        source: &GpuSource,
        graph: &EditGraph,
        view: View,
    ) -> Result<wgpu::Texture, ImageError> {
        check_size(view.output)?;
        let plan = Plan::new(graph)?;
        let mut pool = self.lock();
        catch_errors(&self.device, || self.run(&plan, source, view, &mut pool))
    }

    /// Render part of a photo to a texture that `egui` can draw.
    pub fn render_for_display(
        &self,
        source: &GpuSource,
        graph: &EditGraph,
        view: View,
    ) -> Result<wgpu::Texture, ImageError> {
        let linear = self.render(source, graph, view)?;
        let mut pool = self.lock();
        let shown = catch_errors(&self.device, || {
            let output = working_texture(&self.device, view.output);
            let mut encoder = self.device.create_command_encoder(&Default::default());
            dispatch(
                &self.device,
                &mut encoder,
                &self.pipelines.display,
                &[
                    wgpu::BindingResource::TextureView(&linear.create_view(&Default::default())),
                    wgpu::BindingResource::TextureView(&output.create_view(&Default::default())),
                ],
                view.output,
            );
            self.queue.submit([encoder.finish()]);
            output
        })?;
        pool.push(linear);
        Ok(shown)
    }

    /// Render part of a photo and copy the result back as an sRGB image.
    pub fn render_to_image(
        &self,
        source: &GpuSource,
        graph: &EditGraph,
        view: View,
    ) -> Result<RgbaImage, ImageError> {
        let linear = self.render(source, graph, view)?;
        let mut pool = self.lock();
        let (buffer, bytes_per_row) = catch_errors(&self.device, || self.encode(&linear))?;
        let image = self.read_back(&buffer, bytes_per_row, view.output)?;
        pool.push(linear);
        Ok(image)
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Vec<wgpu::Texture>> {
        // The pool only holds reusable textures, so it is valid even after a panic.
        self.pool.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn run(
        &self,
        plan: &Plan,
        source: &GpuSource,
        view: View,
        pool: &mut Vec<wgpu::Texture>,
    ) -> wgpu::Texture {
        pool.retain(|texture| [texture.width(), texture.height()] == view.output);
        let mut frame = Frame {
            renderer: self,
            encoder: self.device.create_command_encoder(&Default::default()),
            view,
            image_size: source.size.map(|side| side as f32),
            unused: std::mem::take(pool),
        };

        let original = frame.sample(source);
        let mut current = original.clone();
        let mut backdrops: Vec<wgpu::Texture> = Vec::new();

        for step in &plan.steps {
            let (below, gain, combine) = match step {
                Step::BeginGroup => {
                    backdrops.push(current.clone());
                    continue;
                }
                Step::Apply(Operation::Gain(gain), combine) => (current.clone(), *gain, combine),
                Step::EndGroup(combine) => {
                    let Some(below) = backdrops.pop() else {
                        continue;
                    };
                    (below, 1.0, combine)
                }
            };
            let result = frame.combine(&below, &current, &original, gain, combine);

            // Reuse textures that no later step reads.
            let mut finished = vec![current];
            if finished[0] != below {
                finished.push(below);
            }
            for texture in finished {
                if texture != original && !backdrops.contains(&texture) {
                    frame.unused.push(texture);
                }
            }
            current = result;
        }

        self.queue.submit([frame.encoder.finish()]);
        *pool = frame.unused;
        if current != original {
            pool.push(original);
        }
        current
    }

    /// Convert a linear texture to sRGB bytes in a buffer the CPU can read.
    fn encode(&self, linear: &wgpu::Texture) -> (wgpu::Buffer, u32) {
        let encoded = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("encoded"),
            size: linear.size(),
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let bytes_per_row =
            (linear.width() * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("readback"),
            size: u64::from(bytes_per_row) * u64::from(linear.height()),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });

        let mut encoder = self.device.create_command_encoder(&Default::default());
        dispatch(
            &self.device,
            &mut encoder,
            &self.pipelines.encode,
            &[
                wgpu::BindingResource::TextureView(&linear.create_view(&Default::default())),
                wgpu::BindingResource::TextureView(&encoded.create_view(&Default::default())),
            ],
            [linear.width(), linear.height()],
        );
        encoder.copy_texture_to_buffer(
            encoded.as_image_copy(),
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
    ) -> Result<RgbaImage, ImageError> {
        let (sender, receiver) = mpsc::channel();
        let slice = buffer.slice(..);
        slice.map_async(wgpu::MapMode::Read, move |result| {
            // Sending fails only if the receiver is gone, and then nobody is waiting.
            let _ = sender.send(result);
        });
        self.device.poll(wgpu::Maintain::Wait);
        receiver
            .recv()
            .map_err(|e| ImageError::Gpu(e.to_string()))?
            .map_err(|e| ImageError::Gpu(e.to_string()))?;

        let mut pixels = Vec::with_capacity(width as usize * height as usize * 4);
        for row in slice.get_mapped_range().chunks(bytes_per_row as usize) {
            pixels.extend_from_slice(&row[..width as usize * 4]);
        }
        RgbaImage::from_raw(width, height, pixels)
            .ok_or(ImageError::InvalidDimensions { width, height })
    }
}

/// Commands and textures of one render.
struct Frame<'a> {
    renderer: &'a GpuRenderer,
    encoder: wgpu::CommandEncoder,
    view: View,
    image_size: [f32; 2],
    unused: Vec<wgpu::Texture>,
}

impl Frame<'_> {
    /// Copy the visible part of the photo at output size.
    fn sample(&mut self, source: &GpuSource) -> wgpu::Texture {
        let level = self.view.mip_level(source.texture.mip_level_count());
        let at_level = |side: u32| (side >> level).max(1);
        let level_size = source.size.map(at_level);
        let params = SampleParams {
            origin: self.view.origin,
            pixel_step: self.view.pixel_step(),
            level_scale: [0, 1].map(|axis| level_size[axis] as f32 / self.image_size[axis]),
            level_size,
            tile_size: source.tile_size.map(at_level),
            level,
            columns: source.size[0].div_ceil(source.tile_size[0]),
        };
        let params = self.buffer(&[params], wgpu::BufferUsages::UNIFORM);
        let tiles = source.texture.create_view(&wgpu::TextureViewDescriptor {
            dimension: Some(wgpu::TextureViewDimension::D2Array),
            ..Default::default()
        });

        let output = self.working_texture();
        let pipeline = &self.renderer.pipelines.sample;
        self.dispatch(
            pipeline,
            &[
                params.as_entire_binding(),
                wgpu::BindingResource::TextureView(&tiles),
                wgpu::BindingResource::TextureView(&output.create_view(&Default::default())),
            ],
        );
        output
    }

    /// Blend `adjusted`, multiplied by `gain`, with `below`.
    fn combine(
        &mut self,
        below: &wgpu::Texture,
        adjusted: &wgpu::Texture,
        original: &wgpu::Texture,
        gain: f32,
        combine: &Combine,
    ) -> wgpu::Texture {
        let params = CombineParams::new(self.view, self.image_size, gain, combine);
        let params = self.buffer(&[params], wgpu::BufferUsages::UNIFORM);
        let shapes = ShapeParams::for_mask(combine.mask.as_ref());
        let shapes = self.buffer(&shapes, wgpu::BufferUsages::STORAGE);

        let output = self.working_texture();
        let [below, adjusted, original, target] =
            [below, adjusted, original, &output].map(|t| t.create_view(&Default::default()));
        let pipeline = &self.renderer.pipelines.combine;
        self.dispatch(
            pipeline,
            &[
                params.as_entire_binding(),
                shapes.as_entire_binding(),
                wgpu::BindingResource::TextureView(&below),
                wgpu::BindingResource::TextureView(&adjusted),
                wgpu::BindingResource::TextureView(&original),
                wgpu::BindingResource::TextureView(&target),
            ],
        );
        output
    }

    fn dispatch(
        &mut self,
        pipeline: &wgpu::ComputePipeline,
        bindings: &[wgpu::BindingResource<'_>],
    ) {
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
        let descriptor = wgpu::util::BufferInitDescriptor {
            label: None,
            contents: bytemuck::cast_slice(data),
            usage,
        };
        self.renderer.device.create_buffer_init(&descriptor)
    }

    fn working_texture(&mut self) -> wgpu::Texture {
        self.unused
            .pop()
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
        usage: wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::TEXTURE_BINDING,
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

/// Run GPU calls and return their errors, which would otherwise end the app.
fn catch_errors<T>(device: &wgpu::Device, work: impl FnOnce() -> T) -> Result<T, ImageError> {
    device.push_error_scope(wgpu::ErrorFilter::OutOfMemory);
    device.push_error_scope(wgpu::ErrorFilter::Validation);
    let result = work();
    let errors = [device.pop_error_scope(), device.pop_error_scope()];
    for error in errors {
        if let Some(error) = pollster::block_on(error) {
            return Err(ImageError::Gpu(error.to_string()));
        }
    }
    Ok(result)
}
