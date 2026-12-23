//! Finds straight edges in a photo.
//!
//! Neighboring pixels whose brightness changes in about the same direction belong together. If
//! they form something long and thin, it is a line.

use std::f32::consts::FRAC_1_SQRT_2;

use crate::brightness::Brightness;

/// A straight edge, in pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Line {
    pub ends: [[f32; 2]; 2],
}

impl Line {
    pub fn length(&self) -> f32 {
        let [from, to] = self.ends;
        (to[0] - from[0]).hypot(to[1] - from[1])
    }
}

/// How the brightness changes, for every pixel.
struct Changes {
    width: usize,
    height: usize,
    /// Direction with a length of 1, and strength.
    values: Vec<([f32; 2], f32)>,
}

impl Changes {
    fn new(picture: &Brightness) -> Self {
        let (width, height) = (picture.width, picture.height);
        let mut values = vec![([0.0; 2], 0.0); width * height];
        for y in 1..height.saturating_sub(1) {
            for x in 1..width.saturating_sub(1) {
                let at = y * width + x;
                let across = picture.values[at + 1] - picture.values[at - 1];
                let down = picture.values[at + width] - picture.values[at - width];
                let strength = across.hypot(down);
                if strength > 0.0 {
                    values[at] = ([across / strength, down / strength], strength);
                }
            }
        }
        Self {
            width,
            height,
            values,
        }
    }

    /// Take all connected pixels with a similar direction.
    #[allow(clippy::needless_range_loop)]
    // Neighbor indices are computed from the current position in a flood-fill;
    // iterator-based loops cannot express this graph traversal.
    fn take(&mut self, seed: usize, least: f32) -> Vec<(usize, f32)> {
        /// The cosine of the largest difference: 22.5 degrees.
        const SIMILAR: f32 = 0.924;

        let (mut sum, strength) = self.values[seed];
        self.values[seed].1 = 0.0;
        let mut pixels = vec![(seed, strength)];
        let mut next = 0;
        while let Some(&(at, _)) = pixels.get(next) {
            next += 1;
            let length = sum[0].hypot(sum[1]);
            // The outermost pixels have no strength, so there always are neighbors.
            for row in [at - self.width, at, at + self.width] {
                for neighbor in row - 1..=row + 1 {
                    let (direction, strength) = self.values[neighbor];
                    let same = direction[0] * sum[0] + direction[1] * sum[1];
                    if strength >= least && same >= SIMILAR * length {
                        self.values[neighbor].1 = 0.0;
                        sum = [sum[0] + direction[0], sum[1] + direction[1]];
                        pixels.push((neighbor, strength));
                    }
                }
            }
        }
        pixels
    }
}

/// Find lines in a smoothed picture that are at least `shortest` pixels long, the longest first.
pub fn find(picture: &Brightness, shortest: f32) -> Vec<Line> {
    /// Weaker changes are noise or soft shadows.
    const LEAST: f32 = 0.025;

    let mut changes = Changes::new(picture);
    let mut seeds: Vec<(usize, f32)> = changes
        .values
        .iter()
        .enumerate()
        .filter_map(|(at, (_, strength))| (*strength >= LEAST).then_some((at, *strength)))
        .collect();
    seeds.sort_by(|a, b| b.1.total_cmp(&a.1));
    let mut lines = Vec::new();
    for (seed, _) in seeds {
        // Not part of an earlier line.
        if changes.values[seed].1 > 0.0 {
            let pixels = changes.take(seed, LEAST);
            if pixels.len() as f32 >= shortest {
                lines.extend(fit(&pixels, picture.width, shortest));
            }
        }
    }
    debug_assert!(changes.values.len() == changes.width * changes.height);
    lines.sort_by(|a, b| b.length().total_cmp(&a.length()));
    lines
}

/// The line through pixels with weights, if they are close to one.
fn fit(pixels: &[(usize, f32)], width: usize, shortest: f32) -> Option<Line> {
    /// The average distance from the line. Edges are a few pixels wide.
    const THICKEST: f32 = 1.6;

    let position = |at: usize| [(at % width) as f32 + 0.5, (at / width) as f32 + 0.5];
    let total: f32 = pixels.iter().map(|(_, weight)| weight).sum();
    let average = |value: &dyn Fn([f32; 2]) -> f32| {
        let values = pixels
            .iter()
            .map(|(at, weight)| value(position(*at)) * weight);
        values.sum::<f32>() / total
    };
    let center = [average(&|p| p[0]), average(&|p| p[1])];
    let spread = |a: usize, b: usize| average(&|p| (p[a] - center[a]) * (p[b] - center[b]));
    let (xx, xy, yy) = (spread(0, 0), spread(0, 1), spread(1, 1));
    // The direction in which the pixels are spread the most, and the spread across it.
    let half = (xx - yy) / 2.0;
    let root = half.hypot(xy);
    let across = ((xx + yy) / 2.0 - root).max(0.0).sqrt();
    let angle = xy.atan2(half) / 2.0;
    let (sin, cos) = angle.sin_cos();
    let along = pixels.iter().map(|(at, _)| {
        let [x, y] = position(*at);
        (x - center[0]) * cos + (y - center[1]) * sin
    });
    let from = along.clone().fold(f32::MAX, f32::min);
    let to = along.fold(f32::MIN, f32::max);
    let is_line = to - from >= shortest
        && across <= THICKEST
        // Diagonal lines have fewer pixels for their length.
        && pixels.len() as f32 >= FRAC_1_SQRT_2 * (to - from);
    is_line.then(|| Line {
        ends: [from, to].map(|at| [center[0] + at * cos, center[1] + at * sin]),
    })
}

#[cfg(test)]
mod tests {
    use image::{Rgba, RgbaImage};

    use super::*;

    #[test]
    fn test_finds_the_sides_of_a_shape() {
        // A slanted wall with noise, and a disk.
        let mut seed = 5_u32;
        let picture = RgbaImage::from_fn(300, 200, |x, y| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let noise = (seed >> 24) as u8 / 40;
            let left = 60.0 + y as f32 * 0.1;
            // Pixels on the slanted side are partly covered.
            let wall = (x as f32 - left).clamp(0.0, 1.0);
            let is_wall = x < 160 && (30..170).contains(&y);
            let disk = 30.0 - (x as f32 - 230.0).hypot(y as f32 - 100.0);
            let covered = if is_wall { wall } else { disk.clamp(0.0, 1.0) };
            let value = (180.0 - 120.0 * covered) as u8 + noise;
            Rgba([value, value, value, 255])
        });
        let lines = find(
            &Brightness::new(&picture.into()).smoothed().smoothed(),
            40.0,
        );
        assert_eq!(lines.len(), 4, "{lines:?}");
        let slanted = lines.iter().find(|line| {
            let [from, to] = line.ends;
            let slope = (to[0] - from[0]) / (to[1] - from[1]);
            (slope - 0.1).abs() < 0.01
        });
        assert!(slanted.unwrap().length() > 125.0);
    }
}
