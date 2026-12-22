//! A decoded photo prepared for rendering at any size.

use std::sync::OnceLock;

use image::{Rgba, RgbaImage};

use crate::color::{decode_u8, encode_u8};
use crate::view::View;

/// A photo with successively halved copies (mipmaps) for smooth downscaling.
///
/// The copies are made on first use, so photos rendered on the GPU skip them.
pub struct Source {
    image: RgbaImage,
    /// Each level has half the size of the one before, starting with half of `image`.
    smaller: OnceLock<Vec<RgbaImage>>,
}

impl Source {
    pub fn new(image: RgbaImage) -> Self {
        Self {
            image,
            smaller: OnceLock::new(),
        }
    }

    /// The full-size photo.
    pub fn image(&self) -> &RgbaImage {
        &self.image
    }

    /// The mipmap level to sample for a view. Level 0 is the full-size photo.
    pub(crate) fn level_for(&self, view: View) -> &RgbaImage {
        let level_count = self.image.width().max(self.image.height()).max(1).ilog2() + 1;
        match view.mip_level(level_count) {
            0 => &self.image,
            level => &self.smaller()[level as usize - 1],
        }
    }

    fn smaller(&self) -> &[RgbaImage] {
        self.smaller.get_or_init(|| {
            let mut levels: Vec<RgbaImage> = Vec::new();
            loop {
                let last = levels.last().unwrap_or(&self.image);
                if last.width().max(last.height()) <= 1 {
                    return levels;
                }
                let next = halve(last);
                levels.push(next);
            }
        })
    }
}

/// Average blocks of 2×2 pixels in linear light.
fn halve(image: &RgbaImage) -> RgbaImage {
    let (width, height) = image.dimensions();
    RgbaImage::from_fn((width / 2).max(1), (height / 2).max(1), |x, y| {
        let (left, top) = (x * 2, y * 2);
        let (right, bottom) = ((left + 1).min(width - 1), (top + 1).min(height - 1));
        let block = [(left, top), (right, top), (left, bottom), (right, bottom)]
            .map(|(x, y)| image.get_pixel(x, y).0);

        let light = |i: usize| block.iter().map(|p| decode_u8(p[i])).sum::<f32>() / 4.0;
        let alpha = block.iter().map(|p| u32::from(p[3])).sum::<u32>();
        Rgba([
            encode_u8(light(0)),
            encode_u8(light(1)),
            encode_u8(light(2)),
            ((alpha + 2) / 4) as u8,
        ])
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_levels_halve_down_to_one_pixel() {
        let source = Source::new(RgbaImage::new(9, 4));
        let sizes: Vec<_> = source.smaller().iter().map(RgbaImage::dimensions).collect();
        assert_eq!(sizes, [(4, 2), (2, 1), (1, 1)]);
    }

    #[test]
    fn test_averages_light_not_encoded_values() {
        let checker = RgbaImage::from_fn(2, 2, |x, y| {
            let value = if (x + y) % 2 == 0 { 255 } else { 0 };
            Rgba([value, value, value, 255])
        });
        assert_eq!(halve(&checker).get_pixel(0, 0), &Rgba([188, 188, 188, 255]));
    }
}
