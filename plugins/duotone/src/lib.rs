//! Replaces all colors with two.

use lumenark_plugin_sdk::{Image, decode, encode, luminance, plugin};

plugin!("manifest.json", duotone);

/// Shadows and highlights in sRGB, in the order of the manifest.
const COLORS: [[[f32; 3]; 2]; 4] = [
    [[0.05, 0.10, 0.28], [0.99, 0.95, 0.84]],
    [[0.20, 0.04, 0.32], [1.00, 0.72, 0.35]],
    [[0.00, 0.22, 0.25], [1.00, 0.78, 0.82]],
    [[0.03, 0.20, 0.10], [0.98, 0.95, 0.55]],
];

fn duotone(image: &mut Image, values: &[f32]) {
    let [mut shadows, mut highlights] = COLORS[values[0] as usize];
    let amount = values[1] / 100.0;
    let gamma = (-values[2] / 100.0).exp2();
    if values[3] != 0.0 {
        std::mem::swap(&mut shadows, &mut highlights);
    }
    for pixel in image.pixels.iter_mut() {
        let brightness = encode(luminance(*pixel).clamp(0.0, 1.0)).powf(gamma);
        for (index, value) in pixel[..3].iter_mut().enumerate() {
            let color = shadows[index] + (highlights[index] - shadows[index]) * brightness;
            *value += (decode(color) - *value) * amount;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(values: [f32; 4]) -> Vec<[f32; 3]> {
        let mut pixels = [[0.0, 0.0, 0.0, 1.0], [1.0, 1.0, 1.0, 1.0]];
        let mut image = Image {
            width: 2,
            height: 1,
            pixels: &mut pixels,
            scale: 1.0,
            origin: [0.0; 2],
            photo: [2.0, 1.0],
        };
        duotone(&mut image, &values);
        let encoded = pixels.map(|[r, g, b, _]| [r, g, b].map(encode));
        encoded.to_vec()
    }

    #[test]
    fn test_black_and_white_become_both_colors() {
        for (index, [shadows, highlights]) in COLORS.into_iter().enumerate() {
            let close = |a: [f32; 3], b: [f32; 3]| (0..3).all(|i| (a[i] - b[i]).abs() < 1e-4);
            let result = run([index as f32, 100.0, 30.0, 0.0]);
            assert!(close(result[0], shadows) && close(result[1], highlights));
            let swapped = run([index as f32, 100.0, 0.0, 1.0]);
            assert!(close(swapped[0], highlights) && close(swapped[1], shadows));
        }
        let unchanged = run([0.0, 0.0, 0.0, 0.0]);
        assert!(unchanged[0] == [0.0; 3] && unchanged[1].iter().all(|value| *value > 0.999));
    }
}
