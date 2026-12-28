//! The photo as a neural network that removes noise needs it, and the photo without its noise (ADR-057).
//!
//! The network sees encoded colors, and returns what to add to them. So light that is brighter than white, or outside
//! of sRGB, stays as it is, although the network never sees it.

use half::f16;
use half::slice::HalfFloatSliceExt;

use crate::color::{decode, encode};
use crate::linear_image::LinearImage;
use crate::renderer::Photo;

/// The range of colors that the network was trained with.
const LOWEST: f32 = -0.5;
const HIGHEST: f32 = 1.0;

/// Like [`encode`], but mirrored for light below black. Noise has it, and it must not disappear, or
/// shadows become brighter.
pub(crate) fn encode_mirrored(light: f32) -> f32 {
    encode(light.abs()).copysign(light)
}

pub(crate) fn decode_mirrored(value: f32) -> f32 {
    decode(value.abs()).copysign(value)
}

/// What to add to the encoded colors of a photo so that its noise disappears.
pub struct NoiseChange {
    size: [u32; 2],
    colors: Vec<[f16; 3]>,
}

impl NoiseChange {
    /// No change yet, for a photo with this size.
    pub fn new(size: [u32; 2]) -> Self {
        Self {
            size,
            colors: vec![[f16::ZERO; 3]; size[0] as usize * size[1] as usize],
        }
    }

    /// Use the middle of a square from the network, which starts at `start` in the photo. `margin`
    /// is not used on each side. The part outside of the photo is left out.
    ///
    /// `values` has all red values, then all green, and then all blue ones.
    pub fn set_square(&mut self, start: [i32; 2], side: u32, margin: u32, values: &[f32]) {
        let area = (side * side) as usize;
        let inner = margin..side.saturating_sub(margin);
        let place = |start: i32, offset: u32, size: u32| {
            u32::try_from(start + offset as i32)
                .ok()
                .filter(|place| *place < size)
        };
        for row in inner.clone() {
            let Some(y) = place(start[1], row, self.size[1]) else {
                continue;
            };
            for column in inner.clone() {
                let Some(x) = place(start[0], column, self.size[0]) else {
                    continue;
                };
                let from = (row * side + column) as usize;
                self.colors[y as usize * self.size[0] as usize + x as usize] =
                    std::array::from_fn(|channel| f16::from_f32(values[channel * area + from]));
            }
        }
    }
}

/// The closest place inside, as in a mirror at the edge.
fn mirrored(place: i32, size: u32) -> u32 {
    let last = size as i32 - 1;
    if last <= 0 {
        return 0;
    }
    let place = place.rem_euclid(2 * last);
    place.min(2 * last - place) as u32
}

/// A square of an image for a network, with all red values, then all green, and then all blue
/// ones. Outside of the image, it is mirrored.
pub(crate) fn network_square(image: &LinearImage, start: [i32; 2], side: u32) -> Vec<f32> {
    let area = (side * side) as usize;
    let mut values = vec![0.0; area * 3];
    for y in 0..side {
        let row = image.row(mirrored(start[1] + y as i32, image.height()));
        for x in 0..side {
            let pixel = row[mirrored(start[0] + x as i32, image.width()) as usize];
            let to = (y * side + x) as usize;
            for channel in 0..3 {
                let value = encode_mirrored(pixel[channel].to_f32());
                values[channel * area + to] = value.clamp(LOWEST, HIGHEST);
            }
        }
    }
    values
}

impl Photo {
    /// A square of the photo for the network, see [`network_square`].
    pub fn noise_square(&self, start: [i32; 2], side: u32) -> Vec<f32> {
        network_square(self.image(), start, side)
    }

    /// The same photo with less noise. A `strength` of 0 changes nothing, and 1 removes all noise that the
    /// network found. It is not on the graphics card yet.
    pub fn without_noise(&self, change: &NoiseChange, strength: f32) -> Self {
        let image = self.image();
        let mut result = LinearImage::new(image.width(), image.height());
        let width = image.width() as usize;
        result.for_each_row(|y, row, colors: &mut Vec<f32>| {
            let changes = &change.colors[y as usize * width..][..width];
            colors.clear();
            for (pixel, change) in image.row(y).iter().zip(changes) {
                let [r, g, b, alpha] = pixel.map(f16::to_f32);
                let mut color = [r, g, b];
                for (light, change) in color.iter_mut().zip(change) {
                    *light = decode_mirrored(encode_mirrored(*light) + change.to_f32() * strength);
                }
                colors.extend([color[0], color[1], color[2], alpha]);
            }
            row.as_flattened_mut().convert_from_f32_slice(colors);
        });
        self.with_image(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn photo() -> Photo {
        let mut image = LinearImage::new(5, 3);
        let mut value = -0.1;
        for pixel in image.pixels_mut() {
            *pixel = [value, value * 2.0, value * 3.0, 1.0].map(f16::from_f32);
            value += 0.05;
        }
        Photo::new(image, None)
    }

    #[test]
    fn test_squares_are_mirrored_and_limited() {
        let photo = photo();
        let square = photo.noise_square([-2, -1], 8);
        assert_eq!(square.len(), 8 * 8 * 3);
        // Left of the first pixel is the second one, and above the first row is the second row.
        assert_eq!(square[8 + 1], square[8 + 3]);
        assert_eq!(square[2], square[2 * 8 + 2]);
        assert!(
            square
                .iter()
                .all(|value| (LOWEST..=HIGHEST).contains(value))
        );
        assert!(square.iter().any(|value| *value < 0.0));
        assert_eq!(
            [-1, 0, 4, 5, 8, 9].map(|p| mirrored(p, 5)),
            [1, 0, 4, 3, 0, 1]
        );
        assert_eq!(mirrored(7, 1), 0);
    }

    #[test]
    fn test_nothing_is_lost_without_a_change() {
        let photo = photo();
        let result = photo.without_noise(&NoiseChange::new([5, 3]), 1.0);
        for (before, after) in photo.image().pixels().iter().zip(result.image().pixels()) {
            for (before, after) in before.iter().zip(after) {
                assert!((before.to_f32() - after.to_f32()).abs() < 1e-3);
            }
        }
    }

    #[test]
    fn test_changes_follow_the_strength() {
        let photo = photo();
        let mut change = NoiseChange::new([5, 3]);
        let mut values = vec![0.0; 4 * 4 * 3];
        // Green, in the first pixel that is not in the margin.
        values[16 + 4 + 1] = 0.2;
        change.set_square([1, 0], 4, 1, &values);
        let green = |photo: &Photo, x: u32| encode_mirrored(photo.image().get(x, 1)[1]);
        for strength in [0.0, 0.5, 1.0] {
            let result = photo.without_noise(&change, strength);
            let difference = green(&result, 2) - green(&photo, 2);
            assert!((difference - 0.2 * strength).abs() < 2e-3, "{difference}");
            assert!((green(&result, 3) - green(&photo, 3)).abs() < 1e-3);
        }
    }
}
