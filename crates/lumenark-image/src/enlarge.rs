//! Doubling the size of a picture for a neural network that adds the details (ADR-060).
//!
//! The network sees encoded colors, and returns what to add to a picture that was enlarged with the
//! usual interpolation. So light that is brighter than white, or outside of sRGB, is enlarged as
//! well, although the network never sees it.

use half::f16;

use crate::ai_denoise::{decode_mirrored, encode_mirrored, network_square};
use crate::linear_image::{LinearImage, Pixel};

/// Cubic curves (Catmull-Rom) for a new pixel that is a quarter of a pixel after an old one: the
/// weights of the pixel before, the old one, and the two after it. `train.py` has the same.
const WEIGHTS: [f32; 4] = [-0.070_312_5, 0.867_187_5, 0.226_562_5, -0.023_437_5];

/// A picture for the network, with all red values, then all green, and then all blue ones. Outside
/// of the picture, it is mirrored.
pub fn enlarge_square(image: &LinearImage, start: [i32; 2], side: u32) -> Vec<f32> {
    network_square(image, start, side)
}

/// The pixels around a new one in the order of [`WEIGHTS`]. The edge is repeated.
fn neighbors(place: u32, size: u32) -> [usize; 4] {
    let old = i64::from(place / 2);
    // The first of two new pixels is closer to the old one before.
    let direction = if place % 2 == 0 { -1 } else { 1 };
    let last = i64::from(size) - 1;
    [-1, 0, 1, 2].map(|offset| (old + offset * direction).clamp(0, last) as usize)
}

fn mixed(pixels: [&[f32; 4]; 4]) -> [f32; 4] {
    std::array::from_fn(|channel| {
        let parts = pixels.iter().zip(WEIGHTS);
        parts.map(|(pixel, weight)| pixel[channel] * weight).sum()
    })
}

fn encoded(pixel: &Pixel) -> [f32; 4] {
    let [r, g, b, alpha] = pixel.map(f16::to_f32);
    let [r, g, b] = [r, g, b].map(encode_mirrored);
    [r, g, b, alpha]
}

/// The picture with twice the width and height, without new details.
pub fn enlarge_smoothly(image: &LinearImage) -> LinearImage {
    let (width, height) = image.dimensions();
    let mut result = LinearImage::new(width * 2, height * 2);
    result.for_each_row(|y, row, line: &mut Vec<[f32; 4]>| {
        let rows = neighbors(y, height).map(|old| image.row(old as u32));
        line.clear();
        line.extend((0..width as usize).map(|x| {
            let column = rows.map(|row| encoded(&row[x]));
            mixed(column.each_ref())
        }));
        for (x, pixel) in (0..).zip(row) {
            let [r, g, b, alpha] = mixed(neighbors(x, width).map(|old| &line[old]));
            let [r, g, b] = [r, g, b].map(decode_mirrored);
            *pixel = [r, g, b, alpha.clamp(0.0, 1.0)].map(f16::from_f32);
        }
    });
    result
}

/// Add what the network returned for the square of the small picture that starts at `start`, to the
/// result of [`enlarge_smoothly`]. `margin` is not used on each side, in pixels of the small picture.
///
/// Every place must be added only once.
pub fn add_details(
    large: &mut LinearImage,
    start: [i32; 2],
    side: u32,
    margin: u32,
    values: &[f32],
) {
    let (width, height) = large.dimensions();
    let (side, margin) = (side * 2, margin * 2);
    let area = (side * side) as usize;
    let inner = margin..side.saturating_sub(margin);
    let place = |start: i32, offset: u32, size: u32| {
        u32::try_from(start * 2 + offset as i32)
            .ok()
            .filter(|place| *place < size)
    };
    for row in inner.clone() {
        let Some(y) = place(start[1], row, height) else {
            continue;
        };
        let pixels = &mut large.pixels_mut()[y as usize * width as usize..][..width as usize];
        for column in inner.clone() {
            let Some(x) = place(start[0], column, width) else {
                continue;
            };
            let from = (row * side + column) as usize;
            for (channel, light) in pixels[x as usize][..3].iter_mut().enumerate() {
                let value = encode_mirrored(light.to_f32()) + values[channel * area + from];
                *light = f16::from_f32(decode_mirrored(value));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture(width: u32, height: u32, light: impl Fn(u32, u32) -> [f32; 4]) -> LinearImage {
        let places = (0..height).flat_map(|y| (0..width).map(move |x| (x, y)));
        let pixels = places.map(|(x, y)| light(x, y).map(f16::from_f32));
        LinearImage::from_pixels(width, height, pixels.collect()).unwrap()
    }

    #[test]
    fn test_smooth_picture_stays_smooth() {
        // Encoded values that grow evenly.
        let value = |x: f32, y: f32| 0.2 + x * 0.04 + y * 0.02;
        let small = picture(10, 8, |x, y| {
            let light = decode_mirrored(value(x as f32, y as f32));
            [light, light, light, 1.0]
        });
        let large = enlarge_smoothly(&small);
        assert_eq!(large.dimensions(), (20, 16));
        // Away from the edge, which is repeated.
        for y in 4..12 {
            for x in 4..16 {
                let expected = value((x as f32 - 0.5) / 2.0, (y as f32 - 0.5) / 2.0);
                let [red, .., alpha] = large.get(x, y);
                assert!((encode_mirrored(red) - expected).abs() < 1e-3);
                assert_eq!(alpha, 1.0);
            }
        }
    }

    #[test]
    fn test_unusual_light_stays() {
        let light = [4.0, -0.2, 0.0, 1.0];
        let large = enlarge_smoothly(&picture(3, 1, |_, _| light));
        assert_eq!(large.dimensions(), (6, 2));
        for (actual, expected) in large.get(3, 1).iter().zip(light) {
            assert!((actual - expected).abs() < 0.01, "{actual}");
        }
    }

    #[test]
    fn test_details_are_added_at_their_place() {
        let mut large = enlarge_smoothly(&picture(6, 5, |_, _| [0.2, 0.2, 0.2, 1.0]));
        let before = large.clone();
        // A square of 6 pixels that starts outside. Its result has 12.
        let mut values = vec![0.0; 12 * 12 * 3];
        // Green in the row 3 and column 5.
        values[12 * 12 + 3 * 12 + 5] = 0.1;
        // This is in the margin.
        values[12 * 12 + 1] = 0.5;
        add_details(&mut large, [-1, 0], 6, 1, &values);
        let green = |image: &LinearImage, x, y| encode_mirrored(image.get(x, y)[1]);
        for y in 0..10 {
            for x in 0..12 {
                let expected = if (x, y) == (3, 3) { 0.1 } else { 0.0 };
                let difference = green(&large, x, y) - green(&before, x, y);
                assert!((difference - expected).abs() < 1e-3, "{x} {y} {difference}");
            }
        }
    }
}
