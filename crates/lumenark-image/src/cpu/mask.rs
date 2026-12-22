//! Mask strength of a single pixel.

use lumenark_core::{Mask, MaskCombine, MaskShape};

use crate::color::{Rgb, encode, luminance};

/// The pixel a mask is evaluated for.
#[derive(Clone, Copy)]
pub struct MaskInput {
    /// Position in pixels of the full image.
    pub position: [f32; 2],
    /// Size of the full image in pixels.
    pub image_size: [f32; 2],
    /// Linear color in the unedited photo.
    pub original: Rgb,
}

/// How strongly the mask selects a pixel (0.0 to 1.0).
pub fn strength(mask: &Mask, input: MaskInput) -> f32 {
    // Edge smoothing widens the transition zone, creating softer edges.
    // It is additive with feather: both control the smoothstep width.
    let effective_feather = mask.feather + mask.edge_smoothness;
    let mut selected = 0.0_f32;
    for component in &mask.components {
        let shape = shape_strength(&component.shape, effective_feather, input);
        selected = match component.combine {
            MaskCombine::Add => selected.max(shape),
            MaskCombine::Subtract => selected * (1.0 - shape),
            MaskCombine::Intersect => selected * shape,
        };
    }
    if mask.inverted {
        selected = 1.0 - selected;
    }
    selected * mask.density
}

fn shape_strength(shape: &MaskShape, feather: f32, input: MaskInput) -> f32 {
    let [width, height] = input.image_size;
    let offset_from = |point: [f32; 2]| {
        [
            input.position[0] - point[0] * width,
            input.position[1] - point[1] * height,
        ]
    };

    match shape {
        MaskShape::LinearGradient { start, end } => {
            let direction = [(end[0] - start[0]) * width, (end[1] - start[1]) * height];
            let length_squared = direction[0].powi(2) + direction[1].powi(2);
            if length_squared == 0.0 {
                return 0.0;
            }
            let [x, y] = offset_from(*start);
            let along = (x * direction[0] + y * direction[1]) / length_squared;
            fade(-feather / 2.0, 1.0 + feather / 2.0, along)
        }
        MaskShape::RadialGradient {
            center,
            radius,
            rotation_degrees,
        } => {
            if radius[0] <= 0.0 || radius[1] <= 0.0 {
                return 0.0;
            }
            let [x, y] = offset_from(*center);
            let (sin, cos) = rotation_degrees.to_radians().sin_cos();
            let across = (x * cos + y * sin) / (radius[0] * width);
            let down = (y * cos - x * sin) / (radius[1] * height);
            fade(1.0 - feather, 1.0 + feather, across.hypot(down))
        }
        MaskShape::LuminanceRange {
            min,
            max,
            smoothness,
        } => {
            let luminance = encode(luminance(input.original));
            let soft = smoothness + feather;
            fade(-min, soft - min, -luminance) * fade(*max, max + soft, luminance)
        }
        MaskShape::ColorRange { color, tolerance } => {
            let distance_squared: f32 = input
                .original
                .iter()
                .zip(color)
                .map(|(channel, target)| (encode(*channel) - target).powi(2))
                .sum();
            let distance = (distance_squared / 3.0).sqrt();
            fade(*tolerance, tolerance + feather, distance)
        }
        // Brush and AI masks have a storage format but no renderer yet.
        // They evaluate to zero (no effect) until the Layers screen (M4).
        MaskShape::Brush { .. } | MaskShape::AiSubject { .. } | MaskShape::AiSky { .. } => 0.0,
    }
}

/// 1.0 up to `from`, 0.0 beyond `to`, with a smooth transition between.
fn fade(from: f32, to: f32, value: f32) -> f32 {
    if value <= from {
        1.0
    } else if value >= to {
        0.0
    } else {
        let t = (value - from) / (to - from);
        1.0 - t * t * (3.0 - 2.0 * t)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lumenark_core::MaskComponent;

    /// Strength at a position given as fractions of a 200×100 image.
    fn at(mask: &Mask, x: f32, y: f32) -> f32 {
        with_color(mask, x, y, [0.0; 3])
    }

    fn with_color(mask: &Mask, x: f32, y: f32, original: Rgb) -> f32 {
        let input = MaskInput {
            position: [x * 200.0, y * 100.0],
            image_size: [200.0, 100.0],
            original,
        };
        strength(mask, input)
    }

    fn mask(shapes: Vec<(MaskCombine, MaskShape)>) -> Mask {
        let components = shapes
            .into_iter()
            .map(|(combine, shape)| MaskComponent { combine, shape })
            .collect();
        Mask::new(components)
    }

    fn circle(center: [f32; 2], radius: [f32; 2], rotation_degrees: f32) -> MaskShape {
        MaskShape::RadialGradient {
            center,
            radius,
            rotation_degrees,
        }
    }

    fn assert_close(actual: f32, expected: f32) {
        assert!((actual - expected).abs() < 1e-3, "{actual} != {expected}");
    }

    #[test]
    fn test_linear_gradient() {
        let shape = MaskShape::LinearGradient {
            start: [0.5, 0.2],
            end: [0.5, 0.6],
        };
        let mut mask = mask(vec![(MaskCombine::Add, shape)]);
        assert_close(at(&mask, 0.1, 0.1), 1.0);
        assert_close(at(&mask, 0.9, 0.4), 0.5);
        assert_close(at(&mask, 0.5, 0.7), 0.0);

        mask.feather = 1.0;
        assert_close(at(&mask, 0.5, 0.4), 0.5);
        assert!(at(&mask, 0.5, 0.7) > 0.0);
    }

    #[test]
    fn test_radial_gradient_rotates_in_pixels() {
        // Half-axes of 80 and 10 pixels, turned upright.
        let mask = mask(vec![(
            MaskCombine::Add,
            circle([0.5, 0.5], [0.4, 0.1], 90.0),
        )]);
        assert_close(at(&mask, 0.5, 0.95), 1.0); // 45 px down
        assert_close(at(&mask, 0.54, 0.5), 1.0); // 8 px right
        assert_close(at(&mask, 0.56, 0.5), 0.0); // 12 px right
    }

    #[test]
    fn test_luminance_range() {
        let range = |min, max, smoothness| {
            let shape = MaskShape::LuminanceRange {
                min,
                max,
                smoothness,
            };
            mask(vec![(MaskCombine::Add, shape)])
        };
        let grey =
            |mask: &Mask, encoded| with_color(mask, 0.5, 0.5, [crate::color::decode(encoded); 3]);
        let hard = range(0.4, 0.8, 0.0);
        assert_close(grey(&hard, 0.3), 0.0);
        assert_close(grey(&hard, 0.6), 1.0);
        assert_close(grey(&hard, 0.9), 0.0);

        let soft = range(0.4, 0.8, 0.2);
        assert_close(grey(&soft, 0.3), 0.5);
        assert_close(grey(&soft, 0.9), 0.5);
    }

    #[test]
    fn test_color_range() {
        let shape = MaskShape::ColorRange {
            color: [1.0, 0.0, 0.0],
            tolerance: 0.1,
        };
        let mask = mask(vec![(MaskCombine::Add, shape)]);
        assert_close(with_color(&mask, 0.5, 0.5, [1.0, 0.0, 0.0]), 1.0);
        assert_close(with_color(&mask, 0.5, 0.5, [0.0, 0.0, 1.0]), 0.0);
    }

    #[test]
    fn test_combining_shapes() {
        let left = circle([0.4, 0.5], [0.2, 0.4], 0.0);
        let right = circle([0.6, 0.5], [0.2, 0.4], 0.0);
        // Points only in the left circle, in both, and only in the right one.
        let sample = |combine| {
            let mask = mask(vec![
                (MaskCombine::Add, left.clone()),
                (combine, right.clone()),
            ]);
            [0.25, 0.5, 0.75].map(|x| at(&mask, x, 0.5))
        };
        assert_eq!(sample(MaskCombine::Add), [1.0, 1.0, 1.0]);
        assert_eq!(sample(MaskCombine::Subtract), [1.0, 0.0, 0.0]);
        assert_eq!(sample(MaskCombine::Intersect), [0.0, 1.0, 0.0]);
    }

    #[test]
    fn test_inversion_and_density() {
        let mut mask = Mask::new(vec![]);
        assert_eq!(at(&mask, 0.5, 0.5), 0.0);
        mask.inverted = true;
        assert_eq!(at(&mask, 0.5, 0.5), 1.0);
        mask.density = 0.4;
        assert_eq!(at(&mask, 0.5, 0.5), 0.4);
    }

    #[test]
    fn test_edge_smoothness_softens_edges() {
        let shape = MaskShape::LinearGradient {
            start: [0.5, 0.2],
            end: [0.5, 0.6],
        };
        let mut mask = mask(vec![(MaskCombine::Add, shape)]);

        // Without smoothing: sharp transition at the gradient boundary.
        let sharp_edge = at(&mask, 0.5, 0.65);
        assert_close(sharp_edge, 0.0);

        // With edge smoothing: the transition zone widens.
        mask.edge_smoothness = 0.5;
        let smooth_edge = at(&mask, 0.5, 0.65);
        assert!(
            smooth_edge > sharp_edge,
            "edge_smoothness should widen the transition: {smooth_edge} > {sharp_edge}"
        );
    }
}
