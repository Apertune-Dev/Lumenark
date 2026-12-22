//! Compiled shaders.

/// Format of the uploaded photo, holding sRGB-encoded values.
///
/// The shaders convert to linear light themselves. The built-in conversion of
/// sRGB formats is less exact and differs between drivers.
pub const PHOTO_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
/// Format of intermediate and final results, in linear light.
pub const WORKING_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

const COMMON: &str = include_str!("shaders/common.wgsl");

pub struct Pipelines {
    pub sample: wgpu::ComputePipeline,
    pub combine: wgpu::ComputePipeline,
    pub encode: wgpu::ComputePipeline,
    pub display: wgpu::ComputePipeline,
    pub halve: wgpu::RenderPipeline,
}

impl Pipelines {
    pub fn new(device: &wgpu::Device) -> Self {
        Self {
            sample: compute(device, "sample", include_str!("shaders/sample.wgsl")),
            combine: compute(device, "combine", include_str!("shaders/combine.wgsl")),
            encode: compute(device, "encode", include_str!("shaders/encode.wgsl")),
            display: compute(device, "display", include_str!("shaders/display.wgsl")),
            halve: halve(device),
        }
    }
}

fn shader(device: &wgpu::Device, name: &str, source: &str) -> wgpu::ShaderModule {
    device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some(name),
        source: wgpu::ShaderSource::Wgsl(format!("{COMMON}\n{source}").into()),
    })
}

fn compute(device: &wgpu::Device, name: &str, source: &str) -> wgpu::ComputePipeline {
    device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some(name),
        layout: None,
        module: &shader(device, name, source),
        entry_point: Some("main"),
        compilation_options: Default::default(),
        cache: None,
    })
}

fn halve(device: &wgpu::Device) -> wgpu::RenderPipeline {
    let module = shader(device, "halve", include_str!("shaders/halve.wgsl"));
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
            targets: &[Some(PHOTO_FORMAT.into())],
        }),
        primitive: Default::default(),
        depth_stencil: None,
        multisample: Default::default(),
        multiview: None,
        cache: None,
    })
}
