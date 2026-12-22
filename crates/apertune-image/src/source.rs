//! A decoded photo prepared for rendering at any size.

use image::{Rgba, RgbaImage};

use crate::color::{decode_u8, encode_u8};
use crate::view::View;

/// A photo with successively halved copies (mipmaps) for smooth downscaling.
pub struct Source {
    /// Level 0 is the full image. Each further level has half the size.
    levels: Vec<RgbaImage>,
}

impl Source {
    pub fn new(image: RgbaImage) -> Self {
        let mut levels = vec![image];
        while let Some(last) = levels.last()
            && last.width().max(last.height()) > 1
        {
            let next = halve(last);
            levels.push(next);
        }
        Self { levels }
    }

    /// The full-size photo.
    pub fn image(&self) -> &RgbaImage {
        &self.levels[0]
    }

    /// The mipmap level to sample for a view.
    pub(crate) fn level_for(&self, view: View) -> &RgbaImage {
        &self.levels[view.mip_level(self.levels.len() as u32) as usize]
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
        let sizes: Vec<_> = source.levels.iter().map(RgbaImage::dimensions).collect();
        assert_eq!(sizes, [(9, 4), (4, 2), (2, 1), (1, 1)]);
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
