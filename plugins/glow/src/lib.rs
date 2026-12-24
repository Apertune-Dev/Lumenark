//! Lets bright areas shine into what is around them.

use lumenark_plugin_sdk::{Image, decode, luminance, plugin};

plugin!("manifest.json", glow);

/// Several averages after each other look like a smooth blur.
const PASSES: usize = 3;

fn glow(image: &mut Image, values: &[f32]) {
    let [amount, radius, threshold] = [values[0] / 100.0, values[1], values[2] / 100.0];
    if amount <= 0.0 {
        return;
    }
    let threshold = decode(threshold);
    let mut light: Vec<[f32; 4]> = image
        .pixels
        .iter()
        .map(|pixel| {
            // Starts softly, so that areas have no hard border.
            let brightness = luminance(*pixel).max(0.0);
            let strength = ((brightness - threshold) / (threshold + 0.05)).clamp(0.0, 1.0);
            pixel.map(|value| value.max(0.0) * strength)
        })
        .collect();

    // All passes together must not reach further than the manifest says.
    let radius = (radius * image.scale / PASSES as f32).floor() as usize;
    let mut other = light.clone();
    for _ in 0..PASSES {
        average_rows(&light, &mut other, image.width, radius);
        average_columns(&other, &mut light, image.width, radius);
    }
    for (pixel, light) in image.pixels.iter_mut().zip(&light) {
        for (value, light) in pixel[..3].iter_mut().zip(light) {
            // Like two exposures of the same picture, which never gets darker.
            let glow = amount * light;
            *value += glow * (1.0 - value.clamp(0.0, 1.0));
        }
    }
}

fn add(sum: &mut [f32; 4], pixel: [f32; 4], factor: f32) {
    for (sum, value) in sum.iter_mut().zip(pixel) {
        *sum += value * factor;
    }
}

/// Replace each pixel with the average of those up to `radius` to the left and right. The time
/// does not depend on the radius.
fn average_rows(from: &[[f32; 4]], to: &mut [[f32; 4]], width: usize, radius: usize) {
    let factor = 1.0 / (2 * radius + 1) as f32;
    for (from, to) in from.chunks_exact(width).zip(to.chunks_exact_mut(width)) {
        // Outside of the image, the last pixel continues.
        let at = |x: isize| from[x.clamp(0, width as isize - 1) as usize];
        let reach = radius as isize;
        let mut sum = [0.0; 4];
        (-reach..=reach).for_each(|x| add(&mut sum, at(x), factor));
        for (x, pixel) in (0..).zip(to) {
            *pixel = sum;
            add(&mut sum, at(x + reach + 1), factor);
            add(&mut sum, at(x - reach), -factor);
        }
    }
}

/// Like [`average_rows`], up and down. Works on whole rows, which is faster than on columns.
fn average_columns(from: &[[f32; 4]], to: &mut [[f32; 4]], width: usize, radius: usize) {
    let factor = 1.0 / (2 * radius + 1) as f32;
    let height = from.len() / width;
    let row = |y: isize| {
        let y = y.clamp(0, height as isize - 1) as usize;
        &from[y * width..][..width]
    };
    let add_row = |sums: &mut [[f32; 4]], y: isize, factor: f32| {
        for (sum, pixel) in sums.iter_mut().zip(row(y)) {
            add(sum, *pixel, factor);
        }
    };
    let reach = radius as isize;
    let mut sums = vec![[0.0; 4]; width];
    (-reach..=reach).for_each(|y| add_row(&mut sums, y, factor));
    for (y, to) in (0..).zip(to.chunks_exact_mut(width)) {
        to.copy_from_slice(&sums);
        add_row(&mut sums, y + reach + 1, factor);
        add_row(&mut sums, y - reach, -factor);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_light_spreads() {
        let mut pixels = vec![[0.0, 0.0, 0.0, 1.0]; 81 * 81];
        for y in 35..46 {
            pixels[y * 81 + 35..][..11].fill([1.0; 4]);
        }
        let mut image = Image {
            width: 81,
            height: 81,
            pixels: &mut pixels,
            scale: 0.5,
            origin: [0.0; 2],
            photo: [162.0; 2],
        };
        glow(&mut image, &[100.0, 60.0, 40.0]);
        let at = |x: usize, y: usize| pixels[y * 81 + x][0];
        assert_eq!(at(40, 40), 1.0);
        assert!(at(50, 40) > at(60, 40) && at(60, 40) > 0.0);
        assert!((at(50, 40) - at(40, 50)).abs() < 1e-4);
        // Not further than 60 pixels of the photo.
        assert!(at(77, 40).abs() < 1e-4);
    }
}
