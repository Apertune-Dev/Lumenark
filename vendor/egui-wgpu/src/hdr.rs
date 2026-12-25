//! Lumenark: windows with a high dynamic range. Not part of the original crate.
//!
//! `egui` draws into a texture with floating point numbers, encoded like sRGB, which goes on above
//! white and outside of sRGB. A last pass turns this into what the window expects.

use std::sync::Arc;
use std::time::{Duration, Instant};

use egui::{ViewportId, ViewportIdMap};
use epaint::mutex::Mutex;
use wgpu::{SurfaceColorSpace, SurfaceColorSpaces, TextureFormat};

/// What `egui` draws into.
pub const TARGET_FORMAT: TextureFormat = TextureFormat::Rgba16Float;
/// The user can change the settings of the system, or move the window.
const TIME_BETWEEN_CHECKS: Duration = Duration::from_secs(1);

/// What a window with a high dynamic range contains.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum HdrOutput {
    /// Brightness as in HDR10. `white` is that of the user interface, in candela per square metre.
    Pq { white: f32 },
    /// Linear light with the primaries of sRGB. `white` is the number for white.
    Linear { white: f32 },
}

impl HdrOutput {
    fn format(self) -> (TextureFormat, SurfaceColorSpace) {
        match self {
            Self::Pq { .. } => (TextureFormat::Rgb10a2Unorm, SurfaceColorSpace::Bt2100Pq),
            Self::Linear { .. } => (
                TextureFormat::Rgba16Float,
                SurfaceColorSpace::ExtendedSrgbLinear,
            ),
        }
    }
}

/// What is possible for a window.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HdrSupport {
    pub pq: bool,
    pub linear: bool,
    /// What the graphics library knows about the screen, which is nothing on Linux.
    pub screen: wgpu::DisplayHdrInfo,
}

impl HdrSupport {
    fn of(surface: &wgpu::Surface<'_>, adapter: &wgpu::Adapter) -> Self {
        let capabilities = surface.get_capabilities(adapter);
        let supports = |format, color_space| {
            let color_spaces = capabilities.color_spaces(format);
            color_spaces.contains(color_space)
        };
        Self {
            pq: supports(TextureFormat::Rgb10a2Unorm, SurfaceColorSpaces::BT2100_PQ),
            linear: supports(
                TextureFormat::Rgba16Float,
                SurfaceColorSpaces::EXTENDED_SRGB_LINEAR,
            ),
            screen: surface.display_hdr_info(adapter),
        }
    }

    fn allows(&self, output: HdrOutput) -> bool {
        match output {
            HdrOutput::Pq { .. } => self.pq,
            HdrOutput::Linear { .. } => self.linear,
        }
    }
}

#[derive(Default)]
struct Window {
    support: HdrSupport,
    wanted: Option<HdrOutput>,
}

/// Lets the app and the painter exchange what each window supports and should do.
#[derive(Clone, Default)]
pub struct HdrWindows(Arc<Mutex<ViewportIdMap<Window>>>);

impl HdrWindows {
    /// `None` before the first frame of the window.
    pub fn support(&self, window: ViewportId) -> Option<HdrSupport> {
        self.0.lock().get(&window).map(|window| window.support.clone())
    }

    /// Change what the window contains, from its next frame on. `None` is the usual range. Does
    /// nothing if the window does not support it.
    pub fn set(&self, window: ViewportId, output: Option<HdrOutput>) {
        self.0.lock().entry(window).or_default().wanted = output;
    }

    pub(crate) fn retain(&self, windows: &egui::ViewportIdSet) {
        self.0.lock().retain(|id, _| windows.contains(id));
    }
}

/// The part of the painter for one window.
#[derive(Default)]
pub(crate) struct HdrState {
    checked_at: Option<Instant>,
    support: HdrSupport,
    output: Option<HdrOutput>,
    pass: Option<Pass>,
}

impl HdrState {
    /// Whether the surface has to be configured again.
    pub fn update(
        &mut self,
        window: ViewportId,
        surface: &wgpu::Surface<'_>,
        state: &crate::RenderState,
    ) -> bool {
        let is_old = |time: Instant| time.elapsed() >= TIME_BETWEEN_CHECKS;
        let is_checked = self.checked_at.is_none_or(is_old);
        if is_checked {
            self.checked_at = Some(Instant::now());
            self.support = HdrSupport::of(surface, &state.adapter);
        }
        let wanted = {
            let mut windows = state.hdr.0.lock();
            let entry = windows.entry(window).or_default();
            if is_checked {
                entry.support = self.support.clone();
            }
            entry.wanted.filter(|output| self.support.allows(*output))
        };
        if wanted == self.output {
            return false;
        }
        let format = |output: Option<HdrOutput>| output.map(HdrOutput::format);
        let is_same_format = format(wanted) == format(self.output);
        self.output = wanted;
        self.pass = None;
        !is_same_format
    }

    /// Format and color space of the surface. `None` for the usual range.
    pub fn format(&self) -> Option<(TextureFormat, SurfaceColorSpace)> {
        self.output.map(HdrOutput::format)
    }

    /// What `egui` has to draw into instead of the surface. `None` for the usual range.
    pub fn target(&mut self, device: &wgpu::Device, size: [u32; 2]) -> Option<wgpu::TextureView> {
        let output = self.output?;
        if self.pass.as_ref().is_none_or(|pass| pass.size != size) {
            self.pass = Some(Pass::new(device, output, size));
        }
        self.pass.as_ref().map(|pass| pass.view.clone())
    }

    /// Fill the surface with what `egui` has drawn.
    pub fn finish(&self, encoder: &mut wgpu::CommandEncoder, surface: &wgpu::TextureView) {
        let Some(pass) = &self.pass else {
            return;
        };
        let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("egui_hdr"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: surface,
                resolve_target: None,
                ops: wgpu::Operations::default(),
                depth_slice: None,
            })],
            ..Default::default()
        });
        render_pass.set_pipeline(&pass.pipeline);
        render_pass.set_bind_group(0, &pass.bind_group, &[]);
        render_pass.draw(0..3, 0..1);
    }
}

struct Pass {
    size: [u32; 2],
    view: wgpu::TextureView,
    pipeline: wgpu::RenderPipeline,
    bind_group: wgpu::BindGroup,
}

impl Pass {
    fn new(device: &wgpu::Device, output: HdrOutput, [width, height]: [u32; 2]) -> Self {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("egui_hdr_target"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: TARGET_FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let view = texture.create_view(&Default::default());
        let (entry_point, white) = match output {
            HdrOutput::Pq { white } => ("fs_pq", white),
            HdrOutput::Linear { white } => ("fs_linear", white),
        };
        let module = device.create_shader_module(wgpu::include_wgsl!("hdr.wgsl"));
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("egui_hdr"),
            layout: None,
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some(entry_point),
                compilation_options: wgpu::PipelineCompilationOptions {
                    constants: &[("white", f64::from(white))],
                    ..Default::default()
                },
                targets: &[Some(output.format().0.into())],
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("egui_hdr"),
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&view),
            }],
        });
        Self {
            size: [width, height],
            view,
            pipeline,
            bind_group,
        }
    }
}
