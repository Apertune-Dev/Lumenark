//! Image resizing for export.

use half::f16;
use lumenark_core::ResizeTarget;

use crate::linear_image::LinearImage;

/// Resize a linear image according to a target.
///
/// Returns the original image if no resize is needed (target is larger than
/// the source, or the target would produce zero-sized dimensions).
pub fn resize_image(image: &LinearImage, target: ResizeTarget) -> LinearImage {
    match target.dimensions(image.width(), image.height()) {
        Some((width, height)) => resize_to(image, width, height),
        None => image.clone(),
    }
}

/// Resize a linear image to exactly this size with Lanczos resampling in linear light.
///
/// Colors outside of sRGB and highlights above white are kept. A large picture needs little more
/// memory than itself and the result.
pub fn resize_to(image: &LinearImage, width: u32, height: u32) -> LinearImage {
    let columns: Vec<_> = (0..width)
        .map(|x| Window::new(x, image.width(), width))
        .collect();
    let mut narrow = LinearImage::new(width, image.height());
    narrow.for_each_row(|y, row, _: &mut ()| {
        let from = image.row(y);
        for (pixel, window) in row.iter_mut().zip(&columns) {
            let mut sum = [0.0; 4];
            for (weight, old) in window.weights.iter().zip(&from[window.first..]) {
                for (sum, value) in sum.iter_mut().zip(old) {
                    *sum += weight * value.to_f32();
                }
            }
            *pixel = sum.map(f16::from_f32);
        }
    });
    let mut result = LinearImage::new(width, height);
    result.for_each_row(|y, row, sums: &mut Vec<[f32; 4]>| {
        let window = Window::new(y, image.height(), height);
        sums.clear();
        sums.resize(row.len(), [0.0; 4]);
        for (weight, line) in window.weights.iter().zip(window.first..) {
            for (sum, old) in sums.iter_mut().zip(narrow.row(line as u32)) {
                for (sum, value) in sum.iter_mut().zip(old) {
                    *sum += weight * value.to_f32();
                }
            }
        }
        for (pixel, sum) in row.iter_mut().zip(sums) {
            *pixel = sum.map(f16::from_f32);
        }
    });
    result
}

/// The old pixels that a new one is made of.
struct Window {
    first: usize,
    weights: Vec<f32>,
}

impl Window {
    fn new(place: u32, old_size: u32, new_size: u32) -> Self {
        /// How many waves the filter has on each side.
        const LOBES: f64 = 3.0;

        let ratio = f64::from(old_size) / f64::from(new_size);
        // Reducing looks at more pixels, so that nothing between them is left out.
        let scale = ratio.max(1.0);
        let middle = (f64::from(place) + 0.5) * ratio;
        let first = (middle - LOBES * scale).floor().max(0.0) as usize;
        let last = ((middle + LOBES * scale).ceil() as usize).min(old_size as usize);
        let weights = (first..last).map(|old| {
            let distance = (old as f64 + 0.5 - middle) / scale;
            if distance.abs() < 1e-9 {
                return 1.0;
            }
            if distance.abs() >= LOBES {
                return 0.0;
            }
            let wave = |x: f64| x.sin() / x;
            let angle = distance * std::f64::consts::PI;
            wave(angle) * wave(angle / LOBES)
        });
        let weights: Vec<f64> = weights.collect();
        let sum: f64 = weights.iter().sum();
        Self {
            first,
            weights: weights.iter().map(|weight| (weight / sum) as f32).collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgba, RgbaImage};

    #[test]
    fn test_resize_long_edge() {
        let img = RgbaImage::from_pixel(400, 300, Rgba([255, 0, 0, 255]));
        let linear: LinearImage = img.into();
        let resized = resize_image(&linear, ResizeTarget::LongEdge(200));
        assert_eq!(resized.width(), 200);
        assert_eq!(resized.height(), 150);
    }

    #[test]
    fn test_resize_noop_when_smaller() {
        let img = RgbaImage::from_pixel(100, 80, Rgba([0, 255, 0, 255]));
        let linear: LinearImage = img.into();
        let resized = resize_image(&linear, ResizeTarget::LongEdge(2048));
        assert_eq!(resized.width(), 100);
        assert_eq!(resized.height(), 80);
    }

    #[test]
    fn test_resize_keeps_colors_outside_of_srgb_and_highlights() {
        let color = [half::f16::from_f32(3.0), half::f16::from_f32(-0.25)];
        let pixel = [color[0], color[1], half::f16::ONE, half::f16::ONE];
        let image = LinearImage::from_pixels(40, 30, vec![pixel; 40 * 30]).unwrap();
        let resized = resize_image(&image, ResizeTarget::Percent(50));
        for (actual, expected) in resized.get(10, 7).iter().zip([3.0, -0.25, 1.0, 1.0]) {
            assert!((actual - expected).abs() < 0.01, "{actual}");
        }
    }

    #[test]
    fn test_resize_keeps_the_place_of_things() {
        // Light that grows evenly in both directions.
        let light = |x: f32, y: f32| 0.1 + x * 0.01 + y * 0.005;
        let pixels = (0..60).flat_map(|y| (0..80).map(move |x| (x as f32, y as f32)));
        let pixels = pixels.map(|(x, y)| [light(x, y), 0.5, 0.5, 1.0].map(half::f16::from_f32));
        let image = LinearImage::from_pixels(80, 60, pixels.collect()).unwrap();
        for (width, height) in [(32, 24), (120, 90)] {
            let resized = resize_to(&image, width, height);
            assert_eq!(resized.dimensions(), (width, height));
            let (x, y) = (width / 2, height / 3);
            let old = |new: u32, size: u32, old: f32| (new as f32 + 0.5) * old / size as f32 - 0.5;
            let expected = light(old(x, width, 80.0), old(y, height, 60.0));
            let [red, green, _, alpha] = resized.get(x, y);
            assert!((red - expected).abs() < 2e-3, "{red} {expected}");
            assert!((green - 0.5).abs() < 1e-3 && (alpha - 1.0).abs() < 1e-3);
        }
    }

    #[test]
    fn test_resize_percent() {
        let img = RgbaImage::from_pixel(400, 300, Rgba([0, 0, 255, 255]));
        let linear: LinearImage = img.into();
        let resized = resize_image(&linear, ResizeTarget::Percent(50));
        assert_eq!(resized.width(), 200);
        assert_eq!(resized.height(), 150);
    }
}
