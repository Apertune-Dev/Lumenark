//! Compares how sharp photos of the same scene are.
//!
//! Each photo is divided into regions. In each one, the finest details are measured next to slightly larger
//! ones: blur removes the finest details first, while light and contrast change both alike. Only the same
//! regions of two photos are compared, because a photo of grass has more details than one of a wall.

use half::slice::HalfFloatSliceExt;

use crate::color::luminance;
use crate::linear_image::LinearImage;

/// Longer sides are reduced to less than this. Blur that is not visible then does not count.
const MAX_SIDE: u32 = 2048;
/// Regions from top to bottom, and from left to right.
const REGIONS: [usize; 2] = [12, 16];
/// Side of the squares that noise is estimated from.
const SQUARE: usize = 16;
/// Photos are smaller than this if they cannot be compared.
const MIN_SIDE: u32 = 256;
/// Noise depends on the brightness, so it is estimated for this many levels.
const LEVELS: usize = 8;
/// The part of the squares of a level that only have noise.
const FLAT_PART: f32 = 0.05;
/// Regions with less structure say nothing about sharpness.
const MIN_STRUCTURE: f32 = 1e-5;
/// Structure must be this much stronger than the noise.
const MIN_OVER_NOISE: f32 = 4.0;
/// Fewer regions do not tell enough about two photos.
const MIN_REGIONS: usize = 12;
/// Something else is visible in a region if its structure changed by more than this many powers of two.
const MAX_CHANGE: f32 = 2.0;
/// How different width and height can be, like for photos that were cropped a little.
const MAX_SIZE_DIFFERENCE: f32 = 0.05;

/// Details of a photo in each of its regions.
#[derive(Debug, Clone, PartialEq)]
pub struct Sharpness {
    size: [u32; 2],
    regions: Vec<Region>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Region {
    /// The finest details, without noise.
    fine: f32,
    /// Larger details, without noise.
    coarse: f32,
    has_structure: bool,
}

impl Sharpness {
    /// From this difference on, one photo is clearly sharper than the other.
    pub const CLEAR_DIFFERENCE: f32 = 0.35;

    /// Measure a photo, which should not have any edits. `None` if it is too small.
    pub fn new(image: &LinearImage) -> Option<Self> {
        let (width, height) = image.dimensions();
        let light = Plane::of(image);
        if light.width.min(light.height) < MIN_SIDE as usize {
            return None;
        }
        // Differences between these are details of a certain size.
        let small = light.blurred(1);
        let medium = small.blurred(1);
        let large = medium.blurred(2).blurred(2);
        let fine = small.squared_difference(&medium);
        let coarse = medium.squared_difference(&large);
        let noise = Noise::new(&light, &fine);
        let regions = (0..REGIONS[0] * REGIONS[1]).map(|index| {
            let part = |position: usize, count: usize, length: usize| {
                position * length / count..(position + 1) * length / count
            };
            let lines = part(index / REGIONS[1], REGIONS[0], light.height);
            let columns = part(index % REGIONS[1], REGIONS[1], light.width);
            let mean = |plane: &Plane| plane.mean(lines.clone(), columns.clone());
            let noise = noise.at(mean(&light));
            let structure = mean(&coarse) - noise;
            // Never nothing, because even strong blur leaves a little.
            let least = 0.03 * structure.max(1e-8) + 1e-8;
            Region {
                fine: (mean(&fine) - noise).max(least),
                coarse: structure.max(1e-8),
                has_structure: structure > MIN_STRUCTURE.max(MIN_OVER_NOISE * noise),
            }
        });
        Some(Self {
            size: [width, height],
            regions: regions.collect(),
        })
    }

    /// How much sharper this photo is than another one of the same scene, or negative if the other one
    /// is sharper. `None` if they cannot be compared.
    pub fn compared_to(&self, other: &Self) -> Option<f32> {
        let is_other_size = self.size.iter().zip(other.size).any(|(a, b)| {
            let (a, b) = (*a as f32, b as f32);
            (a - b).abs() > MAX_SIZE_DIFFERENCE * a.max(b)
        });
        if is_other_size {
            return None;
        }
        let pairs = self.regions.iter().zip(&other.regions);
        let pairs: Vec<_> = pairs
            .filter(|(a, b)| a.has_structure && b.has_structure)
            .collect();
        let change = |a: &Region, b: &Region| (a.coarse / b.coarse).log2();
        let mut changes: Vec<_> = pairs.iter().map(|(a, b)| change(a, b)).collect();
        changes.sort_by(f32::total_cmp);
        // Light changes all regions alike.
        let usual = *changes.get(changes.len() / 2)?;
        let (mut sum, mut weights, mut count) = (0.0, 0.0, 0);
        for (a, b) in pairs {
            if (change(a, b) - usual).abs() < MAX_CHANGE {
                let weight = (a.coarse * b.coarse).sqrt();
                let difference = (a.fine / a.coarse).log2() - (b.fine / b.coarse).log2();
                sum += weight * difference;
                weights += weight;
                count += 1;
            }
        }
        (count >= MIN_REGIONS).then_some(sum / weights)
    }
}

/// The noise in the finest details, by the brightness.
struct Noise {
    /// Brightness and noise of each level, the darkest one first.
    levels: Vec<[f32; 2]>,
}

impl Noise {
    fn new(light: &Plane, fine: &Plane) -> Self {
        let mut squares = Vec::new();
        for y in 0..light.height / SQUARE {
            for x in 0..light.width / SQUARE {
                let lines = y * SQUARE..(y + 1) * SQUARE;
                let columns = x * SQUARE..(x + 1) * SQUARE;
                squares.push([
                    light.mean(lines.clone(), columns.clone()),
                    fine.mean(lines, columns),
                ]);
            }
        }
        squares.sort_by(|a, b| a[0].total_cmp(&b[0]));
        let count = squares.len().div_ceil(LEVELS);
        let levels = squares.chunks_mut(count);
        let levels = levels.map(|level| {
            let brightness = level[level.len() / 2][0];
            level.sort_by(|a, b| a[1].total_cmp(&b[1]));
            [
                brightness,
                level[(level.len() as f32 * FLAT_PART) as usize][1],
            ]
        });
        Self {
            levels: levels.collect(),
        }
    }

    fn at(&self, brightness: f32) -> f32 {
        let next = self.levels.partition_point(|level| level[0] < brightness);
        let below = self.levels[next.saturating_sub(1)];
        let above = self.levels[next.min(self.levels.len() - 1)];
        let distance = above[0] - below[0];
        if distance <= 0.0 {
            return below[1];
        }
        let part = (brightness - below[0]) / distance;
        below[1] + part * (above[1] - below[1])
    }
}

/// One number for each pixel.
struct Plane {
    width: usize,
    height: usize,
    values: Vec<f32>,
}

impl Plane {
    /// The brightness as seen by humans. Whole pixels are averaged, so that all of them lose the same.
    fn of(image: &LinearImage) -> Self {
        let (width, height) = image.dimensions();
        let step = width.max(height).div_ceil(MAX_SIDE).max(1);
        let [width, height] = [width / step, height / step];
        let [width, height, step] = [width, height, step].map(|length| length as usize);
        let mut values = vec![0.0; width * height];
        let mut pixels = vec![[0.0; 4]; image.width() as usize];
        for (y, row) in values.chunks_exact_mut(width).enumerate() {
            for line in y * step..(y + 1) * step {
                // Converting all pixels of a row at once is much faster.
                let line = image.row(line as u32).as_flattened();
                line.convert_to_f32_slice(pixels.as_flattened_mut());
                for (sum, pixels) in row.iter_mut().zip(pixels.chunks_exact(step)) {
                    for [red, green, blue, _] in pixels {
                        *sum += luminance([*red, *green, *blue]).clamp(0.0, 1.0);
                    }
                }
            }
            for value in row {
                // Nearly the curve of sRGB, but much faster.
                *value = (*value / (step * step) as f32).sqrt();
            }
        }
        Self {
            width,
            height,
            values,
        }
    }

    /// The average of each square with this many pixels on each side of its center.
    fn blurred(&self, radius: usize) -> Self {
        let part = 1.0 / (2 * radius + 1) as f32;
        let mut rows = vec![0.0; self.values.len()];
        let mut wide = vec![0.0; self.width + 2 * radius];
        let lines = self.values.chunks_exact(self.width);
        for (from, to) in lines.zip(rows.chunks_exact_mut(self.width)) {
            // The pixels at the edges are repeated.
            wide[..radius].fill(from[0]);
            wide[radius..radius + self.width].copy_from_slice(from);
            wide[radius + self.width..].fill(from[self.width - 1]);
            for step in 0..=2 * radius {
                add(to, &wide[step..], part);
            }
        }
        let mut values = vec![0.0; self.values.len()];
        for (y, to) in values.chunks_exact_mut(self.width).enumerate() {
            for step in 0..=2 * radius {
                let line = (y + step).saturating_sub(radius).min(self.height - 1);
                add(to, &rows[line * self.width..], part);
            }
        }
        Self {
            values,
            width: self.width,
            height: self.height,
        }
    }

    fn squared_difference(&self, other: &Self) -> Self {
        let values = self.values.iter().zip(&other.values);
        Self {
            values: values.map(|(a, b)| (a - b).powi(2)).collect(),
            width: self.width,
            height: self.height,
        }
    }

    fn mean(&self, lines: std::ops::Range<usize>, columns: std::ops::Range<usize>) -> f32 {
        let count = lines.len() * columns.len();
        let row = |line: usize| &self.values[line * self.width..][columns.clone()];
        lines.map(|line| row(line).iter().sum::<f32>()).sum::<f32>() / count as f32
    }
}

/// Add a part of other numbers, which can be more than needed.
fn add(to: &mut [f32], from: &[f32], part: f32) {
    for (value, from) in to.iter_mut().zip(from) {
        *value += part * from;
    }
}

#[cfg(test)]
mod tests;
