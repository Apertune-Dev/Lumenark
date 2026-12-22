//! Settings passed to shaders. Layouts must match the structs in `shaders/`.

use bytemuck::{Pod, Zeroable};
use lumenark_core::{BlendMode, Mask, MaskCombine, MaskComponent, MaskShape};

use crate::plan::Combine;
use crate::view::View;

/// `Params` in `sample.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct SampleParams {
    pub origin: [f32; 2],
    pub pixel_step: [f32; 2],
    pub level_scale: [f32; 2],
    pub level_size: [u32; 2],
    pub tile_size: [u32; 2],
    pub level: u32,
    pub columns: u32,
}

/// `Params` in `combine.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct CombineParams {
    origin: [f32; 2],
    pixel_step: [f32; 2],
    image_size: [f32; 2],
    gain: f32,
    opacity: f32,
    blend_mode: u32,
    has_mask: u32,
    inverted: u32,
    component_count: u32,
    feather: f32,
    density: f32,
}

impl CombineParams {
    pub fn new(view: View, image_size: [f32; 2], gain: f32, combine: &Combine) -> Self {
        let mask = combine.mask.as_ref();
        Self {
            origin: view.origin,
            pixel_step: view.pixel_step(),
            image_size,
            gain,
            opacity: combine.opacity,
            blend_mode: blend_mode_code(combine.blend_mode),
            has_mask: mask.is_some().into(),
            inverted: mask.is_some_and(|m| m.inverted).into(),
            component_count: mask.map_or(0, |m| m.components.len() as u32),
            feather: mask.map_or(0.0, |m| m.feather + m.edge_smoothness),
            density: mask.map_or(1.0, |m| m.density),
        }
    }
}

/// `Component` in `combine.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct ShapeParams {
    combine: u32,
    shape: u32,
    padding: [u32; 2],
    a: [f32; 4],
    b: [f32; 4],
}

impl ShapeParams {
    /// Parameters for all shapes of a mask. Never empty, because GPU buffers
    /// cannot be. The shader uses `component_count` instead of the length.
    pub fn for_mask(mask: Option<&Mask>) -> Vec<Self> {
        let mut shapes: Vec<Self> = mask
            .iter()
            .flat_map(|mask| &mask.components)
            .map(Self::new)
            .collect();
        if shapes.is_empty() {
            shapes.push(Self::zeroed());
        }
        shapes
    }

    fn new(component: &MaskComponent) -> Self {
        let (shape, a, b) = match component.shape {
            MaskShape::LinearGradient { start, end } => {
                (0, [start[0], start[1], end[0], end[1]], [0.0; 4])
            }
            MaskShape::RadialGradient {
                center,
                radius,
                rotation_degrees,
            } => {
                let (sin, cos) = rotation_degrees.to_radians().sin_cos();
                let a = [center[0], center[1], radius[0], radius[1]];
                (1, a, [sin, cos, 0.0, 0.0])
            }
            MaskShape::LuminanceRange {
                min,
                max,
                smoothness,
            } => (2, [min, max, smoothness, 0.0], [0.0; 4]),
            MaskShape::ColorRange {
                color: [red, green, blue],
                tolerance,
            } => (3, [red, green, blue, tolerance], [0.0; 4]),
            // Brush and AI masks have no GPU renderer yet (M4).
            // Shape 255 signals the shader to output zero.
            MaskShape::Brush { .. } | MaskShape::AiSubject { .. } | MaskShape::AiSky { .. } => {
                (255, [0.0; 4], [0.0; 4])
            }
        };
        Self {
            combine: match component.combine {
                MaskCombine::Add => 0,
                MaskCombine::Subtract => 1,
                MaskCombine::Intersect => 2,
            },
            shape,
            padding: [0; 2],
            a,
            b,
        }
    }
}

/// Number used for a blend mode in `combine.wgsl`.
fn blend_mode_code(mode: BlendMode) -> u32 {
    match mode {
        BlendMode::Normal => 0,
        BlendMode::Multiply => 1,
        BlendMode::Screen => 2,
        BlendMode::Overlay => 3,
        BlendMode::SoftLight => 4,
        BlendMode::HardLight => 5,
        BlendMode::Color => 6,
        BlendMode::Luminosity => 7,
        BlendMode::Hue => 8,
        BlendMode::Saturation => 9,
        BlendMode::Difference => 10,
        BlendMode::LighterColor => 11,
        BlendMode::DarkerColor => 12,
    }
}
