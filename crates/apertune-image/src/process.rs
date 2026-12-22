//! Image processing operations.
//!
//! In Milestone 1, processing is CPU-based using simple pixel operations.
//! GPU compute shaders (wgpu) arrive in Milestone 2.

use image::RgbaImage;
use tracing::debug;

/// Apply an exposure adjustment to an image.
///
/// Exposure is measured in EV (stops). The formula is:
/// ```text
/// factor = 2^ev
/// output = clamp(input * factor, 0, 255)
/// ```
///
/// # Arguments
/// * `image` - The source image (modified in place)
/// * `ev` - Exposure value in stops (-2.0 to +2.0 typical)
pub fn apply_exposure(image: &mut RgbaImage, ev: f32) {
    if ev.abs() < f32::EPSILON {
        return; // No-op for zero exposure
    }

    debug!(ev = ev, "Applying exposure adjustment");

    let factor = 2.0_f32.powf(ev);

    for pixel in image.pixels_mut() {
        for channel in &mut pixel.0[..3] {
            // Skip alpha channel (index 3)
            let adjusted = (*channel as f32) * factor;
            *channel = adjusted.clamp(0.0, 255.0) as u8;
        }
    }
}

/// Apply the total exposure from an edit graph to an image.
///
/// This is a convenience function that extracts the total EV from the
/// edit graph and applies it. In future milestones, this will evaluate
/// the full layer stack through the GPU pipeline.
pub fn apply_edit_graph(image: &mut RgbaImage, graph: &apertune_core::EditGraph) {
    let total_ev = graph.total_exposure_ev();
    if total_ev.abs() > f32::EPSILON {
        apply_exposure(image, total_ev);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use apertune_core::{EditGraph, ImageId, Layer};
    use image::{Rgba, RgbaImage};

    #[test]
    fn test_exposure_zero_is_identity() {
        let mut img = RgbaImage::from_pixel(10, 10, Rgba([100, 150, 200, 255]));
        let original = img.clone();

        apply_exposure(&mut img, 0.0);

        assert_eq!(img, original);
    }

    #[test]
    fn test_exposure_plus_one_doubles() {
        let mut img = RgbaImage::from_pixel(1, 1, Rgba([100, 50, 25, 255]));

        apply_exposure(&mut img, 1.0);

        let pixel = img.get_pixel(0, 0);
        assert_eq!(pixel[0], 200); // 100 * 2^1 = 200
        assert_eq!(pixel[1], 100); // 50 * 2^1 = 100
        assert_eq!(pixel[2], 50); // 25 * 2^1 = 50
        assert_eq!(pixel[3], 255); // Alpha unchanged
    }

    #[test]
    fn test_exposure_minus_one_halves() {
        let mut img = RgbaImage::from_pixel(1, 1, Rgba([200, 100, 50, 255]));

        apply_exposure(&mut img, -1.0);

        let pixel = img.get_pixel(0, 0);
        assert_eq!(pixel[0], 100); // 200 * 2^-1 = 100
        assert_eq!(pixel[1], 50); // 100 * 2^-1 = 50
        assert_eq!(pixel[2], 25); // 50 * 2^-1 = 25
    }

    #[test]
    fn test_exposure_clamping_high() {
        let mut img = RgbaImage::from_pixel(1, 1, Rgba([200, 200, 200, 255]));

        apply_exposure(&mut img, 2.0); // 4x multiplier

        let pixel = img.get_pixel(0, 0);
        assert_eq!(pixel[0], 255); // Clamped from 800
        assert_eq!(pixel[1], 255);
        assert_eq!(pixel[2], 255);
    }

    #[test]
    fn test_exposure_clamping_low() {
        let mut img = RgbaImage::from_pixel(1, 1, Rgba([10, 10, 10, 255]));

        apply_exposure(&mut img, -3.0); // 1/8 multiplier

        let pixel = img.get_pixel(0, 0);
        // 10 * 0.125 = 1.25, truncates to 1
        assert!(pixel[0] <= 2);
    }

    #[test]
    fn test_exposure_alpha_unchanged() {
        let mut img = RgbaImage::from_pixel(1, 1, Rgba([100, 100, 100, 128]));

        apply_exposure(&mut img, 1.0);

        let pixel = img.get_pixel(0, 0);
        assert_eq!(pixel[3], 128); // Alpha must not change
    }

    #[test]
    fn test_apply_edit_graph() {
        let image_id = ImageId::new();
        let mut graph = EditGraph::new(image_id);
        graph.add_layer(Layer::exposure(1.0));

        let mut img = RgbaImage::from_pixel(1, 1, Rgba([100, 100, 100, 255]));
        apply_edit_graph(&mut img, &graph);

        let pixel = img.get_pixel(0, 0);
        assert_eq!(pixel[0], 200);
    }

    #[test]
    fn test_apply_edit_graph_empty() {
        let image_id = ImageId::new();
        let graph = EditGraph::new(image_id);

        let mut img = RgbaImage::from_pixel(1, 1, Rgba([100, 100, 100, 255]));
        let original = img.clone();
        apply_edit_graph(&mut img, &graph);

        assert_eq!(img, original);
    }

    #[test]
    fn test_apply_edit_graph_disabled_layer() {
        let image_id = ImageId::new();
        let mut graph = EditGraph::new(image_id);
        let mut layer = Layer::exposure(2.0);
        layer.enabled = false;
        graph.add_layer(layer);

        let mut img = RgbaImage::from_pixel(1, 1, Rgba([100, 100, 100, 255]));
        let original = img.clone();
        apply_edit_graph(&mut img, &graph);

        assert_eq!(img, original); // Disabled layer = no change
    }

    #[test]
    fn test_exposure_half_stop() {
        let mut img = RgbaImage::from_pixel(1, 1, Rgba([100, 100, 100, 255]));

        apply_exposure(&mut img, 0.5); // 2^0.5 ≈ 1.414

        let pixel = img.get_pixel(0, 0);
        // 100 * 1.414 ≈ 141
        assert!((pixel[0] as i32 - 141).abs() <= 1);
    }
}
