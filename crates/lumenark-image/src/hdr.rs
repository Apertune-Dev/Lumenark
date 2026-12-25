//! Light that is brighter than white, for screens and files with a high dynamic range (ADR-037).

use half::f16;

use crate::color::{Rgb, encode};
use crate::linear_image::{LinearImage, Pixel};

/// Brightness of white in files with a high dynamic range, in candela per square metre (ITU-R
/// BT.2408).
pub(crate) const WHITE: f32 = 203.0;
/// Brightest light in files. Most screens cannot show more.
pub(crate) const FILE_PEAK: f32 = 1000.0;
/// How many times brighter than white files can get.
pub(crate) const FILE_HEADROOM: f32 = FILE_PEAK / WHITE;

/// Reduce light that is brighter than `headroom` times white, without changing its hue. Darker
/// light stays as it is, up to the middle between white and the brightest. Must match
/// `limit_light` in `display.wgsl`.
pub(crate) fn limit(light: Rgb, headroom: f32) -> Rgb {
    let highest = light[0].max(light[1]).max(light[2]);
    let start = (1.0 + headroom) / 2.0;
    if highest <= start {
        return light;
    }
    let rest = headroom - start;
    let limited = if rest > 0.0 {
        start + rest * (1.0 - (-(highest - start) / rest).exp())
    } else {
        start
    };
    light.map(|value| value * (limited / highest))
}

/// Encode like sRGB, which goes on above white. Colors outside of sRGB have negative values.
pub(crate) fn encode_bright(light: f32) -> f32 {
    encode(light.abs()).copysign(light)
}

/// Encoded colors that were multiplied by alpha, for a window with a high dynamic range. Must
/// match `display.wgsl`.
pub(crate) fn for_screen(image: &LinearImage, headroom: f32) -> Vec<Pixel> {
    let mut result = image.clone();
    result.for_each_row(|_, row, _: &mut ()| {
        for pixel in row {
            let [r, g, b, alpha] = pixel.map(f16::to_f32);
            let [r, g, b] =
                limit([r, g, b], headroom).map(|light| f16::from_f32(encode_bright(light) * alpha));
            *pixel = [r, g, b, f16::from_f32(alpha)];
        }
    });
    result.pixels().to_vec()
}

/// Encode brightness in candela per square metre as in HDR10 (SMPTE ST 2084).
pub(crate) fn encode_pq(brightness: f32) -> f32 {
    let power = (brightness / 10_000.0).clamp(0.0, 1.0).powf(0.159_301_76);
    ((0.835_937_5 + 18.851_563 * power) / (1.0 + 18.6875 * power)).powf(78.84375)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_only_very_bright_light_is_limited() {
        for light in [[1.0, 0.5, -0.1], [2.5, 1.0, 0.0]] {
            assert_eq!(limit(light, 4.0), light);
        }
        let mut before = 2.5;
        for light in [2.6, 3.0, 5.0, 10.0] {
            let [red, green, _] = limit([light, light / 2.0, 0.0], 4.0);
            assert!(red > before && red < 4.0, "{light}: {red}");
            assert!((green - red / 2.0).abs() < 1e-5);
            before = red;
        }
        assert!(limit([1000.0; 3], 4.0)[0] <= 4.0);
        // A screen without more than white.
        assert_eq!(limit([3.0, 1.5, 0.0], 1.0), [1.0, 0.5, 0.0]);
    }

    #[test]
    fn test_pq() {
        // From the tables of the ITU.
        for (brightness, expected) in [(0.0, 0.0), (100.0, 0.5081), (203.0, 0.5807), (1e4, 1.0)] {
            assert!((encode_pq(brightness) - expected).abs() < 1e-4);
        }
    }
}
