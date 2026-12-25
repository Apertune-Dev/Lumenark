//! Light that is brighter than white, for screens and files with a high dynamic range (ADR-037).

use half::f16;
use image::DynamicImage;
use lumenark_heif::Cicp;

use crate::color::{Matrix, Rgb, encode, multiply, wide_luminance};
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

/// The reverse of [`encode_pq`].
pub(crate) fn decode_pq(value: f32) -> f32 {
    let power = value.clamp(0.0, 1.0).powf(1.0 / 78.84375);
    let above = (power - 0.835_937_5).max(0.0);
    (above / (18.851_563 - 18.6875 * power)).powf(1.0 / 0.159_301_76) * 10_000.0
}

/// Curves of files whose light can be brighter than white (ITU-R BT.2100).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HighRange {
    /// The one of HDR10, for light on the screen.
    Pq,
    /// Hybrid log-gamma, for light in the scene.
    Hlg,
}

impl HighRange {
    /// `None` for ordinary curves.
    pub fn of(cicp: Cicp) -> Option<Self> {
        match cicp.transfer {
            16 => Some(Self::Pq),
            18 => Some(Self::Hlg),
            _ => None,
        }
    }

    /// Light compared to white, on a screen that is as bright as the brightest light in files.
    pub fn decode(self, image: DynamicImage, to_linear: &Matrix) -> LinearImage {
        let image = image.into_rgba16();
        let (width, height) = image.dimensions();
        let table: Vec<f32> = (0..=u16::MAX)
            .map(|number| {
                let value = f32::from(number) / f32::from(u16::MAX);
                match self {
                    Self::Pq => decode_pq(value) / WHITE,
                    Self::Hlg => decode_hlg(value),
                }
            })
            .collect();
        let (pixels, _) = image.as_raw().as_chunks::<4>();
        let mut result = LinearImage::new(width, height);
        result.for_each_row(|y, row, _: &mut ()| {
            let source = &pixels[y as usize * width as usize..];
            for (result, &[r, g, b, alpha]) in row.iter_mut().zip(source) {
                let mut light = [r, g, b].map(|number| table[usize::from(number)]);
                if self == Self::Hlg {
                    // Screens increase the contrast.
                    let factor = wide_luminance(light).max(0.0).powf(0.2) * FILE_HEADROOM;
                    light = light.map(|value| value * factor);
                }
                let [r, g, b] = multiply(to_linear, light);
                let alpha = f32::from(alpha) / f32::from(u16::MAX);
                *result = [r, g, b, alpha].map(f16::from_f32);
            }
        });
        result
    }
}

/// Light in the scene, from 0 to 1.
fn decode_hlg(value: f32) -> f32 {
    if value <= 0.5 {
        value * value / 3.0
    } else {
        (((value - 0.559_910_7) / 0.178_832_77).exp() + 0.284_668_92) / 12.0
    }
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

    #[test]
    fn test_curves_of_files() {
        for brightness in [0.1, 5.0, WHITE, 1000.0, 9000.0] {
            let actual = decode_pq(encode_pq(brightness));
            assert!((actual / brightness - 1.0).abs() < 0.005, "{actual}");
        }
        assert_eq!(decode_pq(0.0), 0.0);
        // White is at 75 % (ITU-R BT.2408).
        let light = |value: f32| {
            let scene = decode_hlg(value);
            scene * scene.powf(0.2) * FILE_HEADROOM
        };
        assert!((light(0.75) - 1.0).abs() < 0.01, "{}", light(0.75));
        assert!((light(1.0) - FILE_HEADROOM).abs() < 0.01);
    }
}
