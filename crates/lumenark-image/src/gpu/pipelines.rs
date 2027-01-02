//! Compiled shaders.

use super::shaders::ShaderSources;

/// Format of the uploaded photo and all results, in linear light. Must match
/// [`Pixel`](crate::linear_image::Pixel).
pub const WORKING_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

pub struct Pipelines {
    pub sample: wgpu::ComputePipeline,
    pub combine: wgpu::ComputePipeline,
    pub defringe: wgpu::ComputePipeline,
    pub denoise: wgpu::ComputePipeline,
    pub sharpen: wgpu::ComputePipeline,
    pub reveal: wgpu::ComputePipeline,
    pub brighten: wgpu::ComputePipeline,
    pub display: wgpu::ComputePipeline,
    pub histogram: wgpu::ComputePipeline,
    pub halve: wgpu::RenderPipeline,
}

impl Pipelines {
    pub fn new(device: &wgpu::Device, sources: &ShaderSources) -> Self {
        Self {
            sample: compute(device, sources, "sample"),
            combine: compute(device, sources, "combine"),
            defringe: compute(device, sources, "defringe"),
            denoise: compute(device, sources, "denoise"),
            sharpen: compute(device, sources, "sharpen"),
            reveal: compute(device, sources, "reveal"),
            brighten: compute(device, sources, "brighten"),
            display: compute(device, sources, "display"),
            histogram: compute(device, sources, "histogram"),
            halve: halve(device, sources),
        }
    }
}

fn shader(device: &wgpu::Device, sources: &ShaderSources, name: &str) -> wgpu::ShaderModule {
    device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some(name),
        source: wgpu::ShaderSource::Wgsl(sources.code(name).into()),
    })
}

fn compute(device: &wgpu::Device, sources: &ShaderSources, name: &str) -> wgpu::ComputePipeline {
    device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some(name),
        layout: None,
        module: &shader(device, sources, name),
        entry_point: Some("main"),
        compilation_options: Default::default(),
        cache: None,
    })
}

fn halve(device: &wgpu::Device, sources: &ShaderSources) -> wgpu::RenderPipeline {
    let module = shader(device, sources, "halve");
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("halve"),
        layout: None,
        vertex: wgpu::VertexState {
            module: &module,
            entry_point: Some("vertex"),
            compilation_options: Default::default(),
            buffers: &[],
        },
        fragment: Some(wgpu::FragmentState {
            module: &module,
            entry_point: Some("fragment"),
            compilation_options: Default::default(),
            targets: &[Some(WORKING_FORMAT.into())],
        }),
        primitive: Default::default(),
        depth_stencil: None,
        multisample: Default::default(),
        multiview_mask: None,
        cache: None,
    })
}
