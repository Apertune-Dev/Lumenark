//! A decoded photo prepared for rendering at any size.

use std::sync::OnceLock;

use half::f16;

use crate::linear_image::LinearImage;
use crate::view::View;

/// A photo with successively halved copies (mipmaps) for smooth downscaling.
///
/// The copies are made on first use, so photos rendered on the GPU skip them.
pub struct Source {
    image: LinearImage,
    /// Each level has half the size of the one before, starting with half of `image`.
    smaller: OnceLock<Vec<LinearImage>>,
}

impl Source {
    pub fn new(image: impl Into<LinearImage>) -> Self {
        Self {
            image: image.into(),
            smaller: OnceLock::new(),
        }
    }

    /// The full-size photo.
    pub fn image(&self) -> &LinearImage {
        &self.image
    }

    /// The mipmap level to sample for a view. Level 0 is the full-size photo.
    pub(crate) fn level_for(&self, view: View) -> &LinearImage {
        let level_count = self.image.width().max(self.image.height()).max(1).ilog2() + 1;
        match view.mip_level(level_count) {
            0 => &self.image,
            level => &self.smaller()[level as usize - 1],
        }
    }

    fn smaller(&self) -> &[LinearImage] {
        self.smaller.get_or_init(|| {
            let mut levels: Vec<LinearImage> = Vec::new();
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

/// Average blocks of 2×2 pixels. Must match `halve.wgsl`.
fn halve(image: &LinearImage) -> LinearImage {
    let (width, height) = image.dimensions();
    let mut result = LinearImage::new((width / 2).max(1), (height / 2).max(1));
    result.for_each_row(|y, row, _: &mut ()| {
        let (top, bottom) = (y * 2, (y * 2 + 1).min(height - 1));
        for (x, pixel) in (0..).zip(row) {
            let (left, right) = (x * 2, (x * 2 + 1).min(width - 1));
            let block = [(left, top), (right, top), (left, bottom), (right, bottom)]
                .map(|(x, y)| image.get(x, y));
            *pixel = std::array::from_fn(|i| {
                f16::from_f32(block.iter().map(|values| values[i]).sum::<f32>() / 4.0)
            });
        }
    });
    result
}

#[cfg(test)]
mod tests {
    use image::{Rgba, RgbaImage};

    use super::*;

    #[test]
    fn test_levels_halve_down_to_one_pixel() {
        let source = Source::new(LinearImage::new(9, 4));
        let sizes: Vec<_> = source
            .smaller()
            .iter()
            .map(LinearImage::dimensions)
            .collect();
        assert_eq!(sizes, [(4, 2), (2, 1), (1, 1)]);
    }

    #[test]
    fn test_averages_light_not_encoded_values() {
        let checker = RgbaImage::from_fn(2, 2, |x, y| {
            let value = if (x + y) % 2 == 0 { 255 } else { 0 };
            Rgba([value, value, value, 255])
        });
        let halved = halve(&checker.into());
        assert_eq!(halved.get(0, 0), [0.5, 0.5, 0.5, 1.0]);
    }
}
