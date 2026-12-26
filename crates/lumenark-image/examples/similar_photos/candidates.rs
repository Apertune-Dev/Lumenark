//! The hashes that are compared.

use std::f32::consts::PI;

use lumenark_core::PerceptualHash;
use lumenark_image::{ColorRgb, LinearImage, encode_srgb};

const SIDE: usize = 64;

/// The brightness of a photo that was squeezed into a small square.
#[derive(Clone)]
pub struct Square(Vec<f32>);

/// Whether to swap the sides, and to mirror both directions.
type Turn = [bool; 3];

/// All ways to turn and mirror a photo. The first one changes nothing.
const ORIENTATIONS: [Turn; 8] = [
    [false, false, false],
    [false, true, true],
    [true, false, true],
    [true, true, false],
    [false, true, false],
    [false, false, true],
    [true, false, false],
    [true, true, true],
];

impl Square {
    pub fn new(image: &LinearImage) -> Self {
        let (width, height) = image.dimensions();
        let (columns, rows) = (parts(width), parts(height));
        let mut square = vec![0.0; SIDE * SIDE];
        for (y, row) in square.as_chunks_mut::<SIDE>().0.iter_mut().enumerate() {
            for (value, column) in row.iter_mut().zip(&columns) {
                let mut sum = 0.0;
                for (line, line_part) in &rows[y] {
                    for (x, part) in column {
                        let [red, green, blue, _] = image.get(*x, *line);
                        sum += luminance([red, green, blue]) * part * line_part;
                    }
                }
                *value = encode_srgb(sum.clamp(0.0, 1.0));
            }
        }
        Self(square)
    }

    fn get(&self, x: usize, y: usize) -> f32 {
        self.0[y * SIDE + x]
    }

    pub fn turned(&self, [swaps, mirrors_x, mirrors_y]: Turn) -> Self {
        let position = |index: usize| (index % SIDE, index / SIDE);
        let values = (0..SIDE * SIDE).map(|index| {
            let (mut x, mut y) = position(index);
            if swaps {
                (x, y) = (y, x);
            }
            x = if mirrors_x { SIDE - 1 - x } else { x };
            y = if mirrors_y { SIDE - 1 - y } else { y };
            self.get(x, y)
        });
        Self(values.collect())
    }

    /// Averages of larger parts.
    fn reduced(&self, width: usize, height: usize) -> Vec<f32> {
        let mut result = Vec::with_capacity(width * height);
        for y in 0..height {
            for x in 0..width {
                let mut sum = 0.0;
                for (line, line_part) in &part(y, height, SIDE) {
                    for (column, column_part) in &part(x, width, SIDE) {
                        sum += self.get(*column as usize, *line as usize) * line_part * column_part;
                    }
                }
                result.push(sum);
            }
        }
        result
    }

    /// How strong the waves are that fit into the square, up to `count` for both directions.
    fn waves(&self, count: usize) -> Vec<f32> {
        let wave = |frequency: usize, position: usize| {
            (PI * frequency as f32 * (position as f32 + 0.5) / SIDE as f32).cos()
        };
        let table: Vec<f32> = (0..count * SIDE)
            .map(|i| wave(i / SIDE, i % SIDE))
            .collect();
        let mut rows = vec![0.0; count * SIDE];
        for y in 0..SIDE {
            for u in 0..count {
                rows[y * count + u] = (0..SIDE)
                    .map(|x| self.get(x, y) * table[u * SIDE + x])
                    .sum();
            }
        }
        let mut result = vec![0.0; count * count];
        for v in 0..count {
            for u in 0..count {
                let values = (0..SIDE).map(|y| rows[y * count + u] * table[v * SIDE + y]);
                result[v * count + u] = values.sum();
            }
        }
        result
    }
}

fn luminance([red, green, blue]: ColorRgb) -> f32 {
    0.2126 * red + 0.7152 * green + 0.0722 * blue
}

/// The pixels that each part of the square covers, and how much of the part they are.
fn parts(length: u32) -> Vec<Vec<(u32, f32)>> {
    (0..SIDE)
        .map(|index| part(index, SIDE, length as usize))
        .collect()
}

fn part(index: usize, count: usize, length: usize) -> Vec<(u32, f32)> {
    let size = length as f64 / count as f64;
    let (start, end) = (index as f64 * size, (index + 1) as f64 * size);
    let pixels = start as usize..(end.ceil() as usize).min(length);
    let covered = |pixel: usize| end.min(pixel as f64 + 1.0) - start.max(pixel as f64);
    pixels
        .map(|pixel| (pixel as u32, (covered(pixel) / size) as f32))
        .collect()
}

#[derive(Clone, Copy, Default)]
pub struct Hash([u64; 4]);

impl Hash {
    fn new(bits: impl Iterator<Item = bool>) -> Self {
        let mut hash = Self::default();
        for (index, bit) in bits.enumerate() {
            hash.0[index / 64] |= u64::from(bit) << (index % 64);
        }
        hash
    }

    pub fn distance(&self, other: &Self) -> u32 {
        let differences = self
            .0
            .iter()
            .zip(other.0)
            .map(|(a, b)| (a ^ b).count_ones());
        differences.sum()
    }
}

pub struct Candidate {
    pub name: &'static str,
    pub bits: usize,
    hash: fn(&Square) -> Hash,
}

impl Candidate {
    /// The hashes of a photo in all orientations.
    pub fn hashes(&self, square: &Square) -> [Hash; 8] {
        ORIENTATIONS.map(|turn| (self.hash)(&square.turned(turn)))
    }
}

impl From<PerceptualHash> for Hash {
    fn from(hash: PerceptualHash) -> Self {
        let bytes = hash.to_bytes();
        Self::new((0..256).map(|index| bytes[index / 8] >> (index % 8) & 1 == 1))
    }
}

pub const CANDIDATES: &[Candidate] = &[
    Candidate {
        name: "aHash",
        bits: 64,
        hash: average,
    },
    Candidate {
        name: "dHash",
        bits: 64,
        hash: |square| Hash::new(steps(square, 8).0),
    },
    Candidate {
        name: "dHash, both directions",
        bits: 128,
        hash: |square| both_steps(square, 8),
    },
    Candidate {
        name: "dHash, both directions, large",
        bits: 242,
        hash: |square| both_steps(square, 11),
    },
    Candidate {
        name: "pHash",
        bits: 64,
        hash: median_waves,
    },
    Candidate {
        name: "Signs of 8 × 8 waves",
        bits: 63,
        hash: |square| signs(square, 8, |_, _| true),
    },
    Candidate {
        name: "Signs of 11 × 11 waves",
        bits: 120,
        hash: |square| signs(square, 11, |_, _| true),
    },
    Candidate {
        name: "Signs of a triangle of waves",
        bits: 119,
        hash: |square| signs(square, 15, |u, v| u + v < 15),
    },
    Candidate {
        name: "Signs of 16 × 16 waves",
        bits: 255,
        hash: |square| signs(square, 16, |_, _| true),
    },
];

/// Brighter than the average.
fn average(square: &Square) -> Hash {
    let values = square.reduced(8, 8);
    let average = values.iter().sum::<f32>() / values.len() as f32;
    Hash::new(values.into_iter().map(|value| value > average))
}

/// Whether it gets brighter to the right.
fn steps(square: &Square, count: usize) -> (impl Iterator<Item = bool> + use<>, usize) {
    let values = square.reduced(count + 1, count);
    let bits = (0..count * count).map(move |index| {
        let position = index / count * (count + 1) + index % count;
        values[position + 1] > values[position]
    });
    (bits, count)
}

fn both_steps(square: &Square, count: usize) -> Hash {
    let turned = square.turned([true, false, false]);
    Hash::new(steps(square, count).0.chain(steps(&turned, count).0))
}

/// The usual pHash.
fn median_waves(square: &Square) -> Hash {
    let waves = square.waves(8);
    let mut sorted = waves.clone();
    sorted.sort_by(f32::total_cmp);
    let median = f32::midpoint(sorted[31], sorted[32]);
    Hash::new(waves.into_iter().map(|wave| wave > median))
}

/// Without the first one, which is the average brightness.
fn signs(square: &Square, count: usize, is_used: fn(usize, usize) -> bool) -> Hash {
    let waves = square.waves(count);
    let used = (1..count * count).filter(|index| is_used(index % count, index / count));
    Hash::new(used.map(|index| waves[index] > 0.0))
}
