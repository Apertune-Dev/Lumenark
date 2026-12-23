//! Image resizing for export.

use image::imageops::FilterType;
use lumenark_core::ResizeTarget;

use crate::linear_image::LinearImage;

/// Resize a linear image according to a target.
///
/// Returns the original image if no resize is needed (target is larger than
/// the source, or the target would produce zero-sized dimensions).
///
/// The resize is done in linear light using Lanczos3 resampling, which
/// avoids ringing artifacts around high-contrast edges.
pub fn resize_image(image: &LinearImage, target: ResizeTarget) -> LinearImage {
    let (width, height) = (image.width(), image.height());
    let Some((new_width, new_height)) = target.dimensions(width, height) else {
        return image.clone();
    };

    // Convert to Rgba32F for high-quality resize in linear light.
    let rgba = image.to_rgba32f();
    let resized = image::imageops::resize(&rgba, new_width, new_height, FilterType::Lanczos3);
    LinearImage::from_rgba32f(resized)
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
    fn test_resize_percent() {
        let img = RgbaImage::from_pixel(400, 300, Rgba([0, 0, 255, 255]));
        let linear: LinearImage = img.into();
        let resized = resize_image(&linear, ResizeTarget::Percent(50));
        assert_eq!(resized.width(), 200);
        assert_eq!(resized.height(), 150);
    }
}
