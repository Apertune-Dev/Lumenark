//! Brings back highlights that a RAW decoder cuts off (ADR-018).
//!
//! The channels of a sensor reach their limit at different brightness once they are
//! multiplied for the white balance. Decoders cut all of them at the limit of the
//! first one, which is usually green. Red and blue often have one more stop.

use flashraw::{ColorMatrices, FrameInfo, SensorLayout};

use crate::color::Rgb;

type Matrix = [Rgb; 3];

/// Linear sRGB to CIE XYZ (IEC 61966-2-1).
const XYZ_FROM_SRGB: Matrix = [
    [0.412_456_4, 0.357_576_1, 0.180_437_5],
    [0.212_672_9, 0.715_152_2, 0.072_175],
    [0.019_333_9, 0.119_192, 0.950_304_1],
];

/// Colors change to their recovered values from here up to white.
const NEARLY_WHITE: f32 = 0.9;

/// A lower maximum of a channel means that it never reached its limit.
const LOWEST_LIMIT: f32 = 0.9;

/// How a camera sees colors.
pub struct CameraColors {
    to_srgb: Matrix,
    from_srgb: Matrix,
    /// Factors for red, green, and blue that make grey neutral.
    balance: Rgb,
}

impl CameraColors {
    /// `None` if nothing can be recovered, because the camera balanced the colors
    /// already, or because its colors are not red, green, and blue.
    pub fn new(info: &FrameInfo) -> Option<Self> {
        let is_mosaic = info
            .cfa
            .is_some_and(|pattern| pattern.four_colour_order().is_none());
        if !is_mosaic || info.layout == SensorLayout::Foveon || info.white_balance_applied {
            return None;
        }
        let from_srgb = camera_from_srgb(&info.color_matrices)?;
        let [red, green, blue, _] = info.white_balance.map_or([1.0; 4], |wb| wb.coeffs);
        Some(Self {
            to_srgb: inverse(&from_srgb)?,
            from_srgb,
            balance: [red / green, 1.0, blue / green],
        })
    }

    /// The balanced colors of the camera for a color in linear sRGB.
    pub fn camera_color(&self, srgb: Rgb) -> Rgb {
        multiply(&self.from_srgb, srgb)
    }

    /// Whether a decoder could have cut off this color.
    pub fn is_nearly_white(&self, srgb: Rgb) -> bool {
        highest(self.camera_color(srgb)) >= NEARLY_WHITE
    }

    /// Replace a color that was cut off. `unbalanced` is the same pixel, decoded without a
    /// white balance. `limits` are the highest values of each channel in the photo.
    pub fn recover(&self, balanced: Rgb, unbalanced: Rgb, limits: Rgb) -> Rgb {
        let amount = rise(NEARLY_WHITE, 1.0, highest(self.camera_color(balanced)));
        if amount <= 0.0 {
            return balanced;
        }
        let recovered = self.balance(unbalanced, limits);
        std::array::from_fn(|i| balanced[i] + (recovered[i] - balanced[i]) * amount)
    }

    /// Balance a color that was decoded without a white balance. Channels at their limit
    /// are estimated from the others.
    pub fn balance(&self, unbalanced: Rgb, limits: Rgb) -> Rgb {
        let measured = self.camera_color(unbalanced);
        let clipped: Rgb = std::array::from_fn(|i| {
            if limits[i] < LOWEST_LIMIT {
                return 0.0;
            }
            rise(limits[i] * 0.97, limits[i] * 0.995, measured[i])
        });
        let color: Rgb = std::array::from_fn(|i| measured[i].max(0.0) * self.balance[i]);

        if clipped == [0.0; 3] {
            return multiply(&self.to_srgb, color);
        }

        // Without a limit, a channel is at least as bright as measured. Most highlights have
        // little color, so its best estimate is between the other two.
        let roots = color.map(f32::cbrt);
        let estimated: Rgb = std::array::from_fn(|i| {
            let others = (roots[(i + 1) % 3] + roots[(i + 2) % 3]) / 2.0;
            let estimate = others.powi(3).max(color[i]);
            color[i] + (estimate - color[i]) * clipped[i]
        });
        // Nothing is known about the color if all channels are at their limit.
        let unknown = clipped[0].min(clipped[1]).min(clipped[2]);
        let white = highest(estimated);
        multiply(
            &self.to_srgb,
            estimated.map(|value| value + (white - value) * unknown),
        )
    }
}

/// Each row is scaled so that white stays white.
fn camera_from_srgb(matrices: &ColorMatrices) -> Option<Matrix> {
    let values = &matrices.preferred()?.values;
    let camera_from_xyz: [Rgb; 3] = [
        values.get(0..3)?.try_into().ok()?,
        values.get(3..6)?.try_into().ok()?,
        values.get(6..9)?.try_into().ok()?,
    ];
    let matrix = camera_from_xyz.map(|row| {
        let row: Rgb = std::array::from_fn(|i| (0..3).map(|k| row[k] * XYZ_FROM_SRGB[k][i]).sum());
        let sum: f32 = row.iter().sum();
        row.map(|value| value / sum)
    });
    matrix
        .iter()
        .flatten()
        .all(|v| v.is_finite())
        .then_some(matrix)
}

fn inverse(matrix: &Matrix) -> Option<Matrix> {
    let [a, b, c] = *matrix;
    let cross = |u: Rgb, v: Rgb| -> Rgb {
        std::array::from_fn(|i| {
            let (j, k) = ((i + 1) % 3, (i + 2) % 3);
            u[j] * v[k] - u[k] * v[j]
        })
    };
    let columns = [cross(b, c), cross(c, a), cross(a, b)];
    let determinant: f32 = (0..3).map(|i| a[i] * columns[0][i]).sum();
    if determinant.abs() < 1e-6 {
        return None;
    }
    Some(std::array::from_fn(|row| {
        std::array::from_fn(|column| columns[column][row] / determinant)
    }))
}

fn multiply(matrix: &Matrix, color: Rgb) -> Rgb {
    matrix.map(|row| row[0] * color[0] + row[1] * color[1] + row[2] * color[2])
}

fn highest([red, green, blue]: Rgb) -> f32 {
    red.max(green).max(blue)
}

/// 0 up to `start`, 1 from `end`, with a smooth transition between.
fn rise(start: f32, end: f32, value: f32) -> f32 {
    let t = ((value - start) / (end - start)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_close(actual: Rgb, expected: Rgb) {
        let is_close = (0..3).all(|i| (actual[i] - expected[i]).abs() < 1e-3);
        assert!(is_close, "{actual:?} instead of {expected:?}");
    }

    /// A camera that sees sRGB, with half as much red as green.
    fn colors() -> CameraColors {
        let identity = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        CameraColors {
            to_srgb: identity,
            from_srgb: identity,
            balance: [2.0, 1.0, 1.5],
        }
    }

    #[test]
    fn test_inverse() {
        let inverted = inverse(&XYZ_FROM_SRGB).unwrap();
        for color in [[1.0, 0.0, 0.0], [0.2, 0.7, 0.4]] {
            assert_close(multiply(&inverted, multiply(&XYZ_FROM_SRGB, color)), color);
        }
        assert_eq!(inverse(&[[1.0; 3]; 3]), None);
    }

    #[test]
    fn test_recover() {
        let recover = |unbalanced: Rgb| {
            let cut_off = std::array::from_fn(|i| (unbalanced[i] * colors().balance[i]).min(1.0));
            colors().recover(cut_off, unbalanced, [1.0; 3])
        };
        assert_close(recover([0.2, 0.3, 0.1]), [0.4, 0.3, 0.15]);
        // Red is measured above white.
        assert_close(recover([0.8, 0.5, 0.4]), [1.6, 0.5, 0.6]);
        // Green is missing, so this would be pink without an estimate.
        let [red, green, blue] = recover([0.75, 1.0, 1.0]);
        assert!((red - 1.5).abs() < 1e-3 && (green - 1.5).abs() < 0.01);
        assert!((blue - 1.5).abs() < 0.01);
        // Nothing is left of the color.
        assert_close(recover([1.0; 3]), [2.0; 3]);
        // A bright red light stays red.
        assert_close(recover([1.0, 0.1, 0.1]), [2.0, 0.1, 0.15]);
    }

    #[test]
    fn test_channels_with_a_lower_limit() {
        let neutral = colors().balance([1.0, 0.95, 1.0], [1.0, 0.95, 1.0]);
        assert_close(neutral, [2.0; 3]);
        let dark = colors().balance([0.1, 0.2, 0.1], [0.1, 0.2, 0.1]);
        assert_close(dark, [0.2, 0.2, 0.15]);
    }
}
