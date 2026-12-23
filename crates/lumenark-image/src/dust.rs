//! Finds dust of the camera sensor: small dark round spots on smooth areas.

use std::collections::HashSet;
use std::f32::consts::{PI, TAU};

use crate::color::{encode, luminance};
use crate::linear_image::LinearImage;
use crate::parallel::{for_each_part, for_each_row};

/// Pictures are searched at about this size. Smaller dust is hardly visible.
pub const SIDE: u32 = 2000;
/// Directions in which the surroundings are compared.
const DIRECTIONS: usize = 16;
/// Distances to the surroundings to try, in pixels. The largest dust fits into the last one.
const DISTANCES: [f32; 5] = [4.0, 7.0, 12.0, 19.0, 28.0];

/// A round area. Both values are fractions of the photo.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spot {
    pub center: [f32; 2],
    /// As a fraction of the width.
    pub radius: f32,
}

/// The brightness as it is seen.
struct Brightness {
    width: usize,
    height: usize,
    values: Vec<f32>,
}

impl Brightness {
    fn new(image: &LinearImage) -> Self {
        let (width, height) = image.dimensions();
        let mut values = vec![0.0; width as usize * height as usize];
        for_each_row(&mut values, width, |y, row, _: &mut ()| {
            for (x, value) in (0..).zip(row) {
                let [red, green, blue, _] = image.get(x, y);
                *value = encode(luminance([red, green, blue]).max(0.0));
            }
        });
        Self {
            width: width as usize,
            height: height as usize,
            values,
        }
    }

    /// Average each pixel with its neighbors, against noise.
    fn smoothed(&self) -> Self {
        let mut values = vec![0.0; self.values.len()];
        for_each_row(&mut values, self.width as u32, |y, row, _: &mut ()| {
            for (x, value) in row.iter_mut().enumerate() {
                let rows = (y as usize).saturating_sub(1)..(y as usize + 2).min(self.height);
                let columns = x.saturating_sub(1)..(x + 2).min(self.width);
                let count = (rows.len() * columns.len()) as f32;
                let sum: f32 = rows
                    .flat_map(|y| self.values[y * self.width..][columns.clone()].iter())
                    .sum();
                *value = sum / count;
            }
        });
        Self { values, ..*self }
    }

    fn at(&self, x: f32, y: f32) -> f32 {
        self.values[y as usize * self.width + x as usize]
    }

    /// The values around a position. `None` if some are outside.
    fn ring(&self, [x, y]: [f32; 2], radius: f32) -> Option<[f32; DIRECTIONS]> {
        let is_inside = x >= radius
            && y >= radius
            && x + radius < self.width as f32
            && y + radius < self.height as f32;
        is_inside.then(|| {
            std::array::from_fn(|i| {
                let angle = i as f32 * TAU / DIRECTIONS as f32;
                self.at(x + radius * angle.cos(), y + radius * angle.sin())
            })
        })
    }
}

/// Find dust in a photo that was reduced to about [`SIDE`]. A higher `sensitivity`, from 0 to
/// 1, also finds weaker spots. The clearest ones are first.
pub fn find(image: &LinearImage, sensitivity: f32) -> Vec<Spot> {
    /// More would be structure in the photo, and not dust.
    const MOST: usize = 200;
    /// Darkening that is found with the lowest and highest sensitivity, as a part of the
    /// brightness. Dust takes away a part of the light, so it is weak in dark areas.
    const CONTRAST: [f32; 2] = [0.2, 0.03];

    let part = sensitivity.clamp(0.0, 1.0);
    // Equal steps look equal.
    let least = CONTRAST[0] * (CONTRAST[1] / CONTRAST[0]).powf(part);
    let picture = Brightness::new(image).smoothed();
    let mut found = candidates(image, &picture, least);
    // Large and weak spots are only visible with less noise.
    let smooth = picture.smoothed().smoothed().smoothed();
    found.extend(candidates(image, &smooth, least));

    found.sort_by(|a, b| b.contrast.total_cmp(&a.contrast));

    let mut spots: Vec<Candidate> = Vec::new();
    for new in found {
        let is_new = spots.iter().all(|spot| {
            let [x, y] = [0, 1].map(|axis| spot.center[axis] - new.center[axis]);
            x.hypot(y) > spot.radius + new.radius
        });
        if is_new && spots.len() < MOST {
            spots.push(new);
        }
    }
    let size = [picture.width as f32, picture.height as f32];
    let spot = |found: &Candidate| Spot {
        center: [0, 1].map(|axis| found.center[axis] / size[axis]),
        radius: found.radius / size[0],
    };
    spots.iter().map(spot).collect()
}

fn candidates(image: &LinearImage, picture: &Brightness, least: f32) -> Vec<Candidate> {
    let rows: Vec<usize> = (1..picture.height.saturating_sub(1)).collect();
    for_each_part(&rows, |rows| {
        let positions = rows
            .iter()
            .flat_map(|y| (1..picture.width.saturating_sub(1)).map(move |x| [x, *y]));
        positions
            .filter(|position| is_darkest(picture, *position))
            .filter_map(|position| candidate(image, picture, position, least))
            .collect::<Vec<_>>()
    })
    .concat()
}

/// A spot in pixels.
#[derive(Clone, Copy)]
struct Candidate {
    center: [f32; 2],
    radius: f32,
    /// How much darker it is, as a part of the brightness around it.
    contrast: f32,
}

/// Whether no direct neighbor is darker.
fn is_darkest(picture: &Brightness, [x, y]: [usize; 2]) -> bool {
    let value = picture.values[y * picture.width + x];
    (y - 1..=y + 1).all(|y| {
        let row = &picture.values[y * picture.width..][x - 1..=x + 1];
        row.iter().all(|other| *other >= value)
    })
}

/// The spot around a dark pixel, if it looks like dust.
fn candidate(
    image: &LinearImage,
    picture: &Brightness,
    seed: [usize; 2],
    least: f32,
) -> Option<Candidate> {
    let middle = seed.map(|at| at as f32 + 0.5);
    let darkest = picture.at(middle[0], middle[1]);
    DISTANCES.into_iter().find_map(|distance| {
        let ring = picture.ring(middle, distance)?;
        let mean = ring.iter().sum::<f32>() / DIRECTIONS as f32;
        if mean - darkest < least * mean {
            return None;
        }
        // Much faster than following a large shape. Something else may be near.
        let limit = (mean + darkest) / 2.0;
        if ring.iter().filter(|value| **value < limit).count() > DIRECTIONS / 8 {
            return None;
        }
        let shape = Shape::new(picture, seed, limit, distance)?;
        let around = Surroundings::new(picture, &shape)?;
        let contrast = around.mean - darkest;
        let is_dust = contrast >= least * around.mean
            && around.is_calm(picture, contrast)
            && darkens_evenly(image, &shape);
        is_dust.then_some(Candidate {
            center: shape.center,
            // The shape ends where half of the darkness is left.
            radius: 1.5 * shape.radius + 1.5,
            contrast: contrast / around.mean,
        })
    })
}

/// A dark area, up to where half of its darkness is left.
struct Shape {
    center: [f32; 2],
    /// Of a circle with the same area.
    radius: f32,
}

impl Shape {
    /// All connected pixels below a limit. `None` if they reach further than `distance` or are
    /// not about round.
    fn new(picture: &Brightness, seed: [usize; 2], limit: f32, distance: f32) -> Option<Self> {
        let mut pixels = vec![seed];
        let mut known = HashSet::from([seed]);
        let mut index = 0;
        while let Some(&[x, y]) = pixels.get(index) {
            index += 1;
            let away = (x as f32 - seed[0] as f32).hypot(y as f32 - seed[1] as f32);
            let is_edge = x == 0 || y == 0 || x + 1 == picture.width || y + 1 == picture.height;
            if away >= distance || is_edge {
                return None;
            }
            for next in [[x - 1, y], [x + 1, y], [x, y - 1], [x, y + 1]] {
                if picture.values[next[1] * picture.width + next[0]] < limit && known.insert(next) {
                    pixels.push(next);
                }
            }
        }
        let count = pixels.len() as f32;
        let center = [0, 1].map(|axis| {
            let sum: f32 = pixels.iter().map(|pixel| pixel[axis] as f32 + 0.5).sum();
            sum / count
        });
        let radius = (count / PI).sqrt();
        let is_round = pixels.iter().all(|[x, y]| {
            let away = (*x as f32 + 0.5 - center[0]).hypot(*y as f32 + 0.5 - center[1]);
            away <= 1.3 * radius + 0.7
        });
        is_round.then_some(Self { center, radius })
    }
}

/// The pixels around a dark area. In a sky, their brightness is an even slope.
struct Surroundings {
    /// Positions relative to the center.
    positions: Vec<[f32; 2]>,
    values: Vec<f32>,
    mean: f32,
    slope: [f32; 2],
}

impl Surroundings {
    /// `None` if too much is outside the photo.
    fn new(picture: &Brightness, shape: &Shape) -> Option<Self> {
        let from = 1.7 * shape.radius + 2.0;
        let to = 3.0 * shape.radius + 7.0;
        let [x, y] = shape.center;
        let reach = to as i32;
        let step = 1 + reach as usize / 12;
        let offsets = || (-reach..=reach).step_by(step);
        let mut positions = Vec::new();
        let mut values = Vec::new();
        let mut count = 0;
        for down in offsets() {
            for right in offsets() {
                let offset = [right as f32, down as f32];
                if !(from..=to).contains(&offset[0].hypot(offset[1])) {
                    continue;
                }
                count += 1;
                let [left, top] = [x + offset[0], y + offset[1]];
                let size = [picture.width as f32, picture.height as f32];
                if left >= 0.0 && top >= 0.0 && left < size[0] && top < size[1] {
                    positions.push(offset);
                    values.push(picture.at(left, top));
                }
            }
        }
        if values.len() * 4 < count * 3 {
            return None;
        }
        let mean = values.iter().sum::<f32>() / values.len() as f32;
        let slope = [0, 1].map(|axis| {
            let pairs = positions.iter().zip(&values);
            let sum: f32 = pairs.map(|(at, value)| at[axis] * (value - mean)).sum();
            sum / positions.iter().map(|at| at[axis] * at[axis]).sum::<f32>()
        });
        Some(Self {
            positions,
            values,
            mean,
            slope,
        })
    }

    /// Whether there is hardly any structure, compared with the contrast of the spot.
    fn is_calm(&self, picture: &Brightness, contrast: f32) -> bool {
        /// Dust cannot be seen in darker areas.
        const DARK: f32 = 0.07;
        /// What nearly all pixels may differ, compared with the spot and at most.
        const ROUGHNESS: f32 = 0.3;
        const MOST: f32 = 0.03;
        /// Few pixels may differ more, for example because of a wire.
        const SHARE: f32 = 0.93;

        let limit = (ROUGHNESS * contrast).min(MOST);
        let calm = self
            .positions
            .iter()
            .zip(&self.values)
            .filter(|(at, value)| {
                let expected = self.mean + self.slope[0] * at[0] + self.slope[1] * at[1];
                (*value - expected).abs() <= limit
            });
        let steepest = contrast / picture.width.max(picture.height) as f32 * 100.0;
        self.mean >= DARK
            && calm.count() as f32 >= SHARE * self.values.len() as f32
            && self.slope[0].hypot(self.slope[1]) <= steepest
    }
}

/// Dust takes away a similar part of every color. Colored spots belong to the photo, or are
/// pixels of the sensor that are always bright.
fn darkens_evenly(image: &LinearImage, shape: &Shape) -> bool {
    const DIFFERENCE: f32 = 0.6;

    let average = |positions: &mut dyn Iterator<Item = [f32; 2]>| {
        let mut sum = [0.0; 3];
        for [x, y] in positions {
            let (x, y) = (x.max(0.0) as u32, y.max(0.0) as u32);
            let color = image.get(x.min(image.width() - 1), y.min(image.height() - 1));
            for (sum, value) in sum.iter_mut().zip(color) {
                *sum += value.max(0.0);
            }
        }
        sum
    };
    let step = 0.3 * shape.radius;
    let mut near = (0..25).map(|i| {
        let offset = [i % 5, i / 5].map(|at| (at as f32 - 2.0) * step);
        [shape.center[0] + offset[0], shape.center[1] + offset[1]]
    });
    let inside = average(&mut near).map(|sum| sum / 25.0);
    let distance = 2.0 * shape.radius + 3.0;
    let mut ring = (0..DIRECTIONS).map(|i| {
        let (sin, cos) = (i as f32 * TAU / DIRECTIONS as f32).sin_cos();
        [
            shape.center[0] + distance * cos,
            shape.center[1] + distance * sin,
        ]
    });
    let outside = average(&mut ring).map(|sum| sum / DIRECTIONS as f32);
    let lost: [f32; 3] = std::array::from_fn(|i| 1.0 - inside[i] / outside[i].max(1e-4));
    let most = lost.into_iter().fold(f32::MIN, f32::max);
    let least = lost.into_iter().fold(f32::MAX, f32::min);
    least > 0.0 && most - least <= DIFFERENCE * most
}

#[cfg(test)]
mod tests {
    use image::{Rgba, RgbaImage};

    use super::*;

    /// A sky with noise, dust of different sizes, and things that are no dust.
    fn sky(dust: &[(f32, f32, f32, f32)]) -> LinearImage {
        let mut seed = 7_u32;
        RgbaImage::from_fn(600, 400, |x, y| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let noise = (seed >> 24) as f32 / 255.0 * 6.0 - 3.0;
            let (x, y) = (x as f32, y as f32);
            let mut value = 130.0 + y / 8.0 + noise;
            for (left, top, radius, darkness) in dust {
                let distance = (x - left).hypot(y - top) / radius;
                value -= darkness * (1.5 - distance).clamp(0.0, 1.0);
            }
            // A wire, a pole, a bright star, and a wall of bricks.
            if (y - 300.0 - x / 10.0).abs() < 1.5 || (x - 500.0).abs() < 4.0 {
                value = 40.0;
            }
            if (x - 300.0).hypot(y - 60.0) < 3.0 {
                value = 250.0;
            }
            if y > 370.0 && ((x as u32 / 6) + (y as u32 / 6)).is_multiple_of(2) {
                value -= 50.0;
            }
            // A blue mark, like a pixel of the sensor that is always bright.
            let is_blue = (x - 60.0).hypot(y - 250.0) < 4.0;
            let blue = if is_blue { 220 } else { value as u8 };
            let value = if is_blue { 40 } else { value as u8 };
            Rgba([value, value, blue, 255])
        })
        .into()
    }

    #[test]
    fn test_finds_only_dust() {
        let dust = [
            (100.0, 100.0, 3.0, 60.0),
            (400.0, 150.0, 8.0, 40.0),
            (220.0, 220.0, 5.0, 25.0),
            // So dark that its middle is black and flat.
            (320.0, 200.0, 7.0, 400.0),
        ];
        let found = find(&sky(&dust), 0.5);
        assert_eq!(found.len(), dust.len(), "{found:?}");
        for (left, top, radius, _) in dust {
            let spot = found.iter().find(|spot| {
                (spot.center[0] * 600.0 - left).hypot(spot.center[1] * 400.0 - top) < 3.0
            });
            let covered = spot.unwrap().radius * 600.0;
            assert!(covered > radius && covered < 4.0 * radius, "{covered}");
        }
        assert_eq!(find(&sky(&[]), 1.0), []);
    }

    #[test]
    fn test_dust_is_found_in_dark_skies() {
        // It takes a fifth of the light.
        let sky = RgbaImage::from_fn(400, 300, |x, y| {
            let is_dust = (x as f32 - 200.0).hypot(y as f32 - 150.0) < 8.0;
            Rgba(if is_dust {
                [18, 27, 45, 255]
            } else {
                [20, 30, 50, 255]
            })
        });
        assert_eq!(find(&sky.into(), 0.5).len(), 1);
    }

    #[test]
    fn test_sensitivity() {
        let sky = sky(&[(100.0, 100.0, 4.0, 60.0), (400.0, 150.0, 6.0, 12.0)]);
        assert_eq!(find(&sky, 0.0).len(), 1);
        assert_eq!(find(&sky, 0.8).len(), 2);
        assert_eq!(find(&LinearImage::new(2, 1), 1.0), []);
    }
}
