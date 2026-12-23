//! Images and edits shared by the renderer tests.

use image::{Rgba, RgbaImage};
use lumenark_core::{
    BlendMode, EditGraph, ImageId, Layer, Mask, MaskCombine, MaskComponent, MaskShape,
};

pub fn graph(layers: Vec<Layer>) -> EditGraph {
    let mut graph = EditGraph::new(ImageId::new());
    graph.layers = layers;
    graph
}

/// A photo with different values everywhere.
pub fn photo(width: u32, height: u32) -> RgbaImage {
    RgbaImage::from_fn(width, height, |x, y| {
        Rgba([
            (x * 255 / width) as u8,
            (y * 255 / height) as u8,
            ((x * 7 + y * 13) % 256) as u8,
            255,
        ])
    })
}

/// An edit that uses position, color, blending, and nesting.
pub fn complex_graph() -> EditGraph {
    let mut sky = Layer::exposure(-1.5);
    let mut mask = Mask::new(vec![
        MaskComponent {
            combine: MaskCombine::Add,
            shape: MaskShape::LinearGradient {
                start: [0.5, 0.1],
                end: [0.4, 0.8],
            },
        },
        MaskComponent {
            combine: MaskCombine::Subtract,
            shape: MaskShape::RadialGradient {
                center: [0.6, 0.4],
                radius: [0.2, 0.3],
                rotation_degrees: 30.0,
            },
        },
    ]);
    mask.feather = 0.3;
    sky.mask = Some(mask);

    let mut contrast = Layer::exposure(0.5);
    contrast.blend_mode = BlendMode::SoftLight;
    contrast.opacity = 0.7;

    let mut graph = graph(vec![Layer::group("Group", vec![sky, contrast])]);
    graph.base.light.exposure = 0.3;
    graph
}
