//! The small previews that cameras send before a photo is transferred.

use image::{RgbaImage, imageops};

/// Width to height of photos, or the other way round. Cameras fit them into a preview of 160 × 120
/// pixels, and fill the rest with black.
const SHAPES: [f32; 5] = [16.0 / 9.0, 3.0 / 2.0, 4.0 / 3.0, 5.0 / 4.0, 1.0];
/// Compression makes black a little brighter.
const BLACK: u8 = 16;

/// Remove the black bars around a photo. All photos of a camera have them in the same place, so they
/// would look more similar than they are.
pub fn without_bars(image: &RgbaImage) -> RgbaImage {
    let (width, height) = image.dimensions();
    let is_black = |x, y| {
        image.get_pixel(x, y).0[..3]
            .iter()
            .all(|value| *value <= BLACK)
    };
    let mut bars = [0, 0];
    for shape in SHAPES.into_iter().flat_map(|shape| [shape, 1.0 / shape]) {
        let bar = |length: u32, photo: f32| {
            let bar = (length as f32 - photo) / 2.0;
            if bar >= 2.0 { bar as u32 } else { 0 }
        };
        // At the top and bottom, or at the sides. The last line next to the photo is often mixed.
        let top = bar(height, width as f32 / shape);
        if top > bars[1]
            && (0..top - 1)
                .all(|y| (0..width).all(|x| is_black(x, y) && is_black(x, height - 1 - y)))
        {
            bars = [0, top];
        }
        let left = bar(width, height as f32 * shape);
        if left > bars[0].max(bars[1])
            && (0..left - 1)
                .all(|x| (0..height).all(|y| is_black(x, y) && is_black(width - 1 - x, y)))
        {
            bars = [left, 0];
        }
    }
    let [left, top] = bars.map(|bar| if bar > 0 { bar + 1 } else { 0 });
    let size = [width - 2 * left, height - 2 * top];
    imageops::crop_imm(image, left, top, size[0], size[1]).to_image()
}

#[cfg(test)]
mod tests {
    use image::Rgba;

    use super::*;

    /// A bright photo of this size in the middle of a preview.
    fn preview([width, height]: [u32; 2], black: u8) -> RgbaImage {
        let mut preview = RgbaImage::from_pixel(160, 120, Rgba([black, black, black, 255]));
        let photo = RgbaImage::from_pixel(width, height, Rgba([200, 180, 90, 255]));
        let [x, y] = [(160 - width) / 2, (120 - height) / 2].map(i64::from);
        imageops::overlay(&mut preview, &photo, x, y);
        preview
    }

    #[test]
    fn test_bars_are_removed() {
        for photo in [[160, 107], [160, 90], [120, 120], [80, 120], [68, 120]] {
            let cropped = without_bars(&preview(photo, 9));
            let (width, height) = cropped.dimensions();
            let is_bright = cropped.pixels().all(|pixel| pixel.0[0] > 100);
            assert!(is_bright, "{photo:?}: {width} x {height}");
            let [lost_width, lost_height] = [photo[0] - width, photo[1] - height];
            assert!(
                lost_width <= 3 && lost_height <= 3,
                "{photo:?}: {width} x {height}"
            );
        }
    }

    #[test]
    fn test_photos_without_bars_stay() {
        let size = |image: &RgbaImage| without_bars(image).dimensions();
        assert_eq!(size(&preview([160, 120], 0)), (160, 120));
        // A dark photo, but not black.
        assert_eq!(size(&preview([160, 107], 40)), (160, 120));
        // Too small for any bars.
        assert_eq!(size(&RgbaImage::new(1, 1)), (1, 1));
        assert_eq!(size(&RgbaImage::new(0, 0)), (0, 0));
    }
}
