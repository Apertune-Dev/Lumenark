//! Image processing operations.
//!
//! Processing runs on the CPU until the GPU pipeline arrives in Milestone 2.
//! Tonal adjustments work in linear light (ADR-012).

use apertune_core::{BlendMode, EditGraph, Layer, LayerType};
use image::RgbaImage;
use tracing::debug;

use crate::error::ImageError;

/// Apply an exposure adjustment in EV (stops) to an sRGB image.
///
/// One stop doubles or halves the amount of light. Alpha is unchanged.
pub fn apply_exposure(image: &mut RgbaImage, ev: f32) {
    apply_gain(image, ev.exp2());
}

/// Render an edit graph onto an image.
///
/// Fails without changing the image if the graph contains something this
/// renderer does not support, so edits are never silently ignored.
pub fn apply_edit_graph(image: &mut RgbaImage, graph: &EditGraph) -> Result<(), ImageError> {
    let gain = graph.base.exposure.exp2() * stack_gain(&graph.layers)?;
    apply_gain(image, gain);
    Ok(())
}

/// Combined light gain of a layer stack.
///
/// Every supported layer multiplies light by a constant, so a stack does too.
fn stack_gain(layers: &[Layer]) -> Result<f32, ImageError> {
    let mut total = 1.0;
    for layer in layers.iter().filter(|layer| layer.enabled) {
        if layer.mask.is_some() {
            return Err(unsupported(layer, "masks"));
        }
        if layer.blend_mode != BlendMode::Normal {
            return Err(unsupported(layer, "blend modes"));
        }
        let gain = match &layer.layer_type {
            LayerType::Exposure { ev } => ev.exp2(),
            LayerType::Group { layers } => stack_gain(layers)?,
        };
        total *= 1.0 + (gain - 1.0) * layer.opacity;
    }
    Ok(total)
}

fn unsupported(layer: &Layer, feature: &str) -> ImageError {
    ImageError::UnsupportedEdit(format!("{feature} (layer \"{}\")", layer.name))
}

/// Multiply the light of every pixel by `gain`.
fn apply_gain(image: &mut RgbaImage, gain: f32) {
    if gain == 1.0 {
        return;
    }
    debug!(gain, "Applying exposure");

    // Only 256 input values exist, so compute each result once.
    let table: [u8; 256] = std::array::from_fn(|value| {
        let light = srgb_to_linear(value as f32 / 255.0) * gain;
        (linear_to_srgb(light.clamp(0.0, 1.0)) * 255.0).round() as u8
    });

    for pixel in image.pixels_mut() {
        for channel in &mut pixel.0[..3] {
            *channel = table[usize::from(*channel)];
        }
    }
}

/// Decode an sRGB value (0.0 to 1.0) to linear light, per IEC 61966-2-1.
fn srgb_to_linear(value: f32) -> f32 {
    if value <= 0.04045 {
        value / 12.92
    } else {
        ((value + 0.055) / 1.055).powf(2.4)
    }
}

/// Encode linear light (0.0 to 1.0) as sRGB, per IEC 61966-2-1.
fn linear_to_srgb(light: f32) -> f32 {
    if light <= 0.003_130_8 {
        light * 12.92
    } else {
        1.055 * light.powf(1.0 / 2.4) - 0.055
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use apertune_core::{ImageId, Mask};
    use image::Rgba;

    fn exposed(value: u8, ev: f32) -> u8 {
        let mut img = RgbaImage::from_pixel(1, 1, Rgba([value, value, value, 128]));
        apply_exposure(&mut img, ev);
        let pixel = img.get_pixel(0, 0);
        assert_eq!(pixel[3], 128, "alpha must not change");
        pixel[0]
    }

    fn rendered(graph: &EditGraph) -> u8 {
        let mut img = RgbaImage::from_pixel(1, 1, Rgba([255, 255, 255, 255]));
        apply_edit_graph(&mut img, graph).unwrap();
        img.get_pixel(0, 0)[0]
    }

    #[test]
    fn test_exposure_is_measured_in_light() {
        // Known sRGB values: 50% light is 188, 25% is 137.
        assert_eq!(exposed(255, -1.0), 188);
        assert_eq!(exposed(255, -2.0), 137);
        assert_eq!(exposed(137, 1.0), 188);
    }

    #[test]
    fn test_exposure_limits() {
        assert_eq!(exposed(0, 4.0), 0);
        assert_eq!(exposed(200, 4.0), 255);
    }

    #[test]
    fn test_zero_exposure_changes_nothing() {
        for value in 0..=255 {
            assert_eq!(exposed(value, 0.0), value);
        }
    }

    #[test]
    fn test_base_and_layers_stack() {
        let mut graph = EditGraph::new(ImageId::new());
        assert_eq!(rendered(&graph), 255);

        graph.base.exposure = -1.0;
        assert_eq!(rendered(&graph), 188);

        graph.add_layer(Layer::group("Group", vec![Layer::exposure(-1.0)]));
        assert_eq!(rendered(&graph), 137);

        graph.layers[0].enabled = false;
        assert_eq!(rendered(&graph), 188);
    }

    #[test]
    fn test_opacity_blends_light() {
        // Half of (100% light and 0.0625 light) is 53%, which is 193 in sRGB.
        let mut graph = EditGraph::new(ImageId::new());
        let mut layer = Layer::exposure(-4.0);
        layer.opacity = 0.5;
        graph.add_layer(layer);
        assert_eq!(rendered(&graph), 193);
    }

    #[test]
    fn test_unsupported_edits_are_reported() {
        let mut masked = Layer::exposure(1.0);
        masked.mask = Some(Mask::new(vec![]));
        let mut blended = Layer::exposure(1.0);
        blended.blend_mode = BlendMode::Multiply;

        for layer in [masked, blended] {
            let mut graph = EditGraph::new(ImageId::new());
            graph.base.exposure = -1.0;
            graph.add_layer(layer);

            let mut img = RgbaImage::from_pixel(1, 1, Rgba([255, 255, 255, 255]));
            let result = apply_edit_graph(&mut img, &graph);
            assert!(matches!(result, Err(ImageError::UnsupportedEdit(_))));
            assert_eq!(img.get_pixel(0, 0)[0], 255);
        }
    }
}
