//! A decoded photo prepared for rendering at any size.

use std::sync::{Arc, OnceLock};

use half::f16;

use crate::linear_image::LinearImage;
use crate::repair::{Area, Patch, Patched};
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

    /// A copy without any patches.
    pub fn duplicate(&self) -> Self {
        Self::new(self.image.clone())
    }

    /// Show `patches` in some areas. `original` is the photo without patches.
    pub fn repair(&mut self, original: &LinearImage, patches: &[Arc<Patch>], areas: &[Area]) {
        for area in areas {
            let part = Patched::new(original, patches, area).copy(area);
            self.image.copy_tile(&part, area.start);
            let Some(levels) = self.smaller.get_mut() else {
                continue;
            };
            let mut above = &self.image;
            let mut area = *area;
            for level in levels {
                area = area.halved(level.dimensions());
                level.copy_tile(&halve_area(above, &area), area.start);
                above = level;
            }
        }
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

/// Average blocks of 2×2 pixels.
fn halve(image: &LinearImage) -> LinearImage {
    let (width, height) = image.dimensions();
    halve_area(
        image,
        &Area::whole(((width / 2).max(1), (height / 2).max(1))),
    )
}

/// A part of the result of [`halve`]. Must match `halve.wgsl`.
fn halve_area(image: &LinearImage, area: &Area) -> LinearImage {
    let (width, height) = image.dimensions();
    let size = area.size();
    let mut result = LinearImage::new(size[0], size[1]);
    result.for_each_row(|y, row, _: &mut ()| {
        let y = area.start[1] + y;
        let (top, bottom) = (y * 2, (y * 2 + 1).min(height - 1));
        for (x, pixel) in (area.start[0]..).zip(row) {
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
    fn test_repairs_also_change_the_levels() {
        use crate::repair::PatchCache;
        use lumenark_core::{Repair, RepairKind};

        let photo = RgbaImage::from_fn(151, 97, |x, y| Rgba([x as u8, y as u8, 90, 255]));
        let photo = LinearImage::from(photo);
        let repair = Repair {
            kind: RepairKind::Clone,
            points: vec![[0.99, 0.98]],
            radius: 0.06,
            softness: 0.0,
            offset: [-0.5, -0.4],
        };
        let patches = PatchCache::default().patches(&photo, &[repair]);
        let areas: Vec<_> = patches.iter().map(|patch| patch.area).collect();
        let mut source = Source::new(photo.clone());
        source.smaller();
        source.repair(&photo, &patches, &areas);
        assert!(source.image != photo);
        let expected = Source::new(source.image.clone());
        assert!(source.smaller() == expected.smaller());
        source.repair(&photo, &[], &areas);
        assert!(source.image == photo && source.smaller() == Source::new(photo).smaller());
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
