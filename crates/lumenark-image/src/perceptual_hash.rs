//! Calculates what a photo looks like, to find similar photos.

use std::f64::consts::PI;
use std::sync::LazyLock;

use lumenark_core::PerceptualHash;

use crate::color::{encode, luminance};
use crate::linear_image::LinearImage;

/// The photo is squeezed into a square with this many parts in each direction.
const SIDE: usize = 64;
const WAVES: usize = PerceptualHash::SIDE;
/// The brightness of white. Calculating with integers gives the same hash on all computers.
const WHITE: f32 = 4095.0;
/// The height of a wave.
const HEIGHT: f64 = 16384.0;

/// Weaker waves can come from noise and rounding. This is a part of 0.0002 of the strongest possible
/// wave.
const STRONG_WAVE: i64 = (0.0002 * (SIDE * SIDE) as f64 * WHITE as f64 * HEIGHT * HEIGHT) as i64;
/// Fewer strong waves do not tell enough about a photo. Real photos have more than 110, a clear sky or
/// a color gradient about 20.
const MIN_STRONG_WAVES: usize = 96;

/// All waves, one after the other.
static WAVE_TABLE: LazyLock<[[i64; SIDE]; WAVES]> = LazyLock::new(|| {
    std::array::from_fn(|wave| {
        std::array::from_fn(|position| {
            let angle = PI * wave as f64 * (position as f64 + 0.5) / SIDE as f64;
            (angle.cos() * HEIGHT).round() as i64
        })
    })
});

/// Calculate the hash of a photo, which should not have any edits. A small version of the photo has
/// nearly the same hash.
///
/// `None` if there is too little to see, like in a photo of a clear sky. Such photos would be similar
/// to many others.
pub fn perceptual_hash(image: &LinearImage) -> Option<PerceptualHash> {
    let waves = waves(&brightness(image));
    // The first one is the average brightness.
    let strong = waves.as_flattened()[1..]
        .iter()
        .filter(|wave| wave.abs() >= STRONG_WAVE);
    (strong.count() >= MIN_STRONG_WAVES).then(|| PerceptualHash::from_waves(|x, y| waves[y][x] > 0))
}

/// The brightness as seen by humans, averaged for each part of the square.
fn brightness(image: &LinearImage) -> [[i64; SIDE]; SIDE] {
    let (width, height) = image.dimensions();
    let columns: [_; SIDE] = std::array::from_fn(|index| covered_pixels(index, width));
    std::array::from_fn(|y| {
        let lines = covered_pixels(y, height);
        std::array::from_fn(|x| {
            let mut sum = 0.0;
            for (line, line_part) in &lines {
                for (column, column_part) in &columns[x] {
                    let [red, green, blue, alpha] = image.get(*column, *line);
                    let light = luminance([red, green, blue]).clamp(0.0, 1.0) * alpha;
                    sum += light * line_part * column_part;
                }
            }
            (encode(sum) * WHITE).round() as i64
        })
    })
}

/// The pixels in one part of the square, and how much of the part each one fills.
fn covered_pixels(index: usize, length: u32) -> Vec<(u32, f32)> {
    let size = f64::from(length) / SIDE as f64;
    let (start, end) = (index as f64 * size, (index + 1) as f64 * size);
    let pixels = start as u32..(end.ceil() as u32).min(length);
    let part = |pixel: u32| {
        let pixel = f64::from(pixel);
        (end.min(pixel + 1.0) - start.max(pixel)) / size
    };
    pixels.map(|pixel| (pixel, part(pixel) as f32)).collect()
}

/// How strong each wave is, first by its number from top to bottom.
fn waves(square: &[[i64; SIDE]; SIDE]) -> [[i64; WAVES]; WAVES] {
    let sum = |a: &[i64; SIDE], b: &[i64; SIDE]| a.iter().zip(b).map(|(a, b)| a * b).sum::<i64>();
    let rows = square.map(|row| WAVE_TABLE.each_ref().map(|wave| sum(&row, wave)));
    WAVE_TABLE
        .each_ref()
        .map(|wave| std::array::from_fn(|x| sum(&std::array::from_fn(|y| rows[y][x]), wave)))
}

#[cfg(test)]
mod tests;
