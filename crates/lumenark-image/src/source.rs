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
    image: Arc<LinearImage>,
    /// Each level has half the size of the one before, starting with half of `image`.
    smaller: OnceLock<Vec<Arc<LinearImage>>>,
}

impl Source {
    pub fn new(image: impl Into<LinearImage>) -> Self {
        Self {
            image: Arc::new(image.into()),
            smaller: OnceLock::new(),
        }
    }

    /// The full-size photo.
    pub fn image(&self) -> &LinearImage {
        &self.image
    }

    /// The same photo. Pixels are copied only when one of the two changes.
    pub fn duplicate(&self) -> Self {
        Self {
            image: Arc::clone(&self.image),
            smaller: self.smaller.clone(),
        }
    }

    /// The same photo with patches, but only for views that need this mipmap level, which
    /// must not be 0. This needs hardly any memory.
    pub fn with_repaired_level(&self, level: u32, patches: &[Arc<Patch>]) -> Self {
        let mut levels = self.smaller().to_vec();
        if let Some(result) = levels.get_mut(level as usize - 1) {
            let result = Arc::make_mut(result);
            for patch in patches {
                self.repair_level(result, level, &patch.area, patches);
            }
        }
        Self {
            image: Arc::clone(&self.image),
            smaller: OnceLock::from(levels),
        }
    }

    /// Calculate a part of a mipmap level again from the full-size photo with patches.
    fn repair_level(
        &self,
        result: &mut LinearImage,
        level: u32,
        area: &Area,
        patches: &[Arc<Patch>],
    ) {
        let block = 1 << level;
        let size: [u32; 2] = self.image.dimensions().into();
        let mut area = Area {
            start: area.start.map(|side| side / block * block),
            end: [0, 1].map(|axis| area.end[axis].next_multiple_of(block).min(size[axis])),
        };
        let mut part = Patched::new(&self.image, patches, &area).copy(&area);
        for level in &self.smaller()[..level as usize] {
            let halved = area.halved(level.dimensions());
            // The last pixel of an odd side has no place in the next level.
            let end = [0, 1].map(|axis| halved.end[axis] - halved.start[axis]);
            if area
                .start
                .iter()
                .zip(halved.start)
                .any(|(old, new)| old / 2 != new)
            {
                return;
            }
            part = halve_area(&part, &Area { start: [0, 0], end });
            area = halved;
        }
        result.copy_tile(&part, area.start);
    }

    /// Show `patches` in some areas. `original` is the photo without patches.
    pub fn repair(&mut self, original: &LinearImage, patches: &[Arc<Patch>], areas: &[Area]) {
        for area in areas {
            let part = Patched::new(original, patches, area).copy(area);
            Arc::make_mut(&mut self.image).copy_tile(&part, area.start);
            let Some(levels) = self.smaller.get_mut() else {
                continue;
            };
            let mut above: &LinearImage = &self.image;
            let mut area = *area;
            for level in levels {
                area = area.halved(level.dimensions());
                Arc::make_mut(level).copy_tile(&halve_area(above, &area), area.start);
                above = level;
            }
        }
    }

    /// The mipmap level to sample for a view. Level 0 is the full-size photo.
    pub(crate) fn level_for(&self, view: View) -> &LinearImage {
        match self.level_number(view) {
            0 => &self.image,
            level => &self.smaller()[level as usize - 1],
        }
    }

    /// The number of the level for a view.
    pub fn level_number(&self, view: View) -> u32 {
        let level_count = self.image.width().max(self.image.height()).max(1).ilog2() + 1;
        view.mip_level(level_count)
    }

    fn smaller(&self) -> &[Arc<LinearImage>] {
        self.smaller.get_or_init(|| {
            let mut levels: Vec<Arc<LinearImage>> = Vec::new();
            loop {
                let last = levels.last().unwrap_or(&self.image);
                if last.width().max(last.height()) <= 1 {
                    return levels;
                }
                let next = halve(last);
                levels.push(Arc::new(next));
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
            .map(|level| level.dimensions())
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
        assert!(*source.image() != photo);
        let expected = Source::new(source.image().clone());
        assert!(source.smaller() == expected.smaller());
        for level in 1..=expected.smaller().len() {
            let small = Source::new(photo.clone()).with_repaired_level(level as u32, &patches);
            assert!(
                small.smaller()[level - 1] == expected.smaller()[level - 1],
                "{level}"
            );
        }
        source.repair(&photo, &[], &areas);
        assert!(*source.image() == photo && source.smaller() == Source::new(photo).smaller());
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
