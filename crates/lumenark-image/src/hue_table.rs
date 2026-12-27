//! The color correction of a camera profile: a matrix, and a table with changes of hue,
//! saturation, and brightness (DNG specification 1.7, chapter 6).

use crate::color::{Matrix, Rgb, decode, encode, multiply};

/// Linear ProPhoto RGB to linear sRGB, the inverse of [`look::TO_WIDE`](crate::look::TO_WIDE).
/// Must match `combine.wgsl`.
pub(crate) const FROM_WIDE: Matrix = [
    [2.034_218, -0.727_536_4, -0.306_681_55],
    [-0.228_798, 1.231_730_3, -0.002_932_24],
    [-0.008_555_5, -0.153_286_5, 1.161_842],
];

/// Changes colors, and keeps light above white.
#[derive(Debug, Clone, PartialEq)]
pub struct HueTable {
    /// From linear sRGB to linear ProPhoto RGB, with the correction.
    pub(crate) matrix: Matrix,
    /// Steps of hue, saturation, and brightness.
    pub(crate) steps: [u32; 3],
    /// A hue shift in degrees, and factors for saturation and brightness. The saturation
    /// changes first, then the hue. Empty if there is only a matrix.
    pub(crate) entries: Vec<[f32; 4]>,
    /// Whether the steps of brightness are evenly spaced for the eye instead of in light.
    pub(crate) is_encoded: bool,
}

impl HueTable {
    /// Only a matrix.
    pub(crate) fn new(matrix: Matrix) -> Self {
        Self {
            matrix,
            steps: [1; 3],
            entries: Vec::new(),
            is_encoded: false,
        }
    }

    /// Apply to linear sRGB. Must match `apply_hue_table` in `combine.wgsl`.
    pub(crate) fn apply(&self, light: Rgb) -> Rgb {
        let mut wide = multiply(&self.matrix, light);
        if !self.entries.is_empty() {
            wide = self.change(wide.map(|value| value.max(0.0)));
        }
        multiply(&FROM_WIDE, wide)
    }

    fn change(&self, color: Rgb) -> Rgb {
        let [hue, saturation, value] = to_hsv(color);
        let brightness = if self.is_encoded {
            encode(value)
        } else {
            value
        };
        let [shift, saturation_factor, factor] = self.look_up([hue, saturation, brightness]);
        let brightness = (brightness * factor).max(0.0);
        let value = if self.is_encoded {
            decode(brightness)
        } else {
            brightness
        };
        let hue = (hue + shift / 60.0).rem_euclid(6.0);
        to_rgb([hue, (saturation * saturation_factor).clamp(0.0, 1.0), value])
    }

    fn look_up(&self, [hue, saturation, brightness]: Rgb) -> Rgb {
        let [hues, saturations, values] = self.steps;
        // The last hue is followed by the first one.
        let position = hue / 6.0 * hues as f32;
        let first = (position as u32).min(hues - 1);
        let hues = [first, (first + 1) % hues];
        let hue_part = position - first as f32;
        let split = |value: f32, steps: u32| {
            let position = value.clamp(0.0, 1.0) * (steps - 1) as f32;
            let first = (position as u32).min(steps.saturating_sub(2));
            let last = (first + 1).min(steps - 1);
            ([first, last], position - first as f32)
        };
        let (saturation, saturation_part) = split(saturation, saturations);
        let (value, value_part) = split(brightness, values);

        let mut result = [0.0; 3];
        for corner in 0..8 {
            let [a, b, c] = [corner & 1, corner >> 1 & 1, corner >> 2 & 1];
            let part = |side: usize, part: f32| if side == 1 { part } else { 1.0 - part };
            let weight = part(a, saturation_part) * part(b, hue_part) * part(c, value_part);
            let index = (value[c] * self.steps[0] + hues[b]) * self.steps[1] + saturation[a];
            let entry = self.entries[index as usize];
            for (sum, value) in result.iter_mut().zip(entry) {
                *sum += weight * value;
            }
        }
        result
    }
}

/// Hue from 0 to 6, saturation from 0 to 1, and the highest channel.
pub(crate) fn to_hsv([red, green, blue]: Rgb) -> Rgb {
    let highest = red.max(green).max(blue);
    let range = highest - red.min(green).min(blue);
    if range <= 0.0 {
        return [0.0, 0.0, highest];
    }
    let hue = if highest == red {
        let hue = (green - blue) / range;
        if hue < 0.0 { hue + 6.0 } else { hue }
    } else if highest == green {
        (blue - red) / range + 2.0
    } else {
        (red - green) / range + 4.0
    };
    [hue, range / highest, highest]
}

fn to_rgb([hue, saturation, value]: Rgb) -> Rgb {
    // How far each channel is from the highest one.
    [5.0, 3.0, 1.0].map(|offset| {
        let k = (offset + hue) % 6.0;
        value - value * saturation * k.min(4.0 - k).clamp(0.0, 1.0)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::look::TO_WIDE;

    fn assert_close(actual: Rgb, expected: Rgb) {
        let is_close = (0..3).all(|i| (actual[i] - expected[i]).abs() < 1e-3);
        assert!(is_close, "{actual:?} instead of {expected:?}");
    }

    #[test]
    fn test_hsv() {
        for color in [
            [0.5, 0.2, 0.1],
            [0.2, 0.5, 0.1],
            [0.1, 0.2, 3.0],
            [0.5, 0.1, 0.3],
            [0.4; 3],
            [0.0; 3],
        ] {
            assert_close(to_rgb(to_hsv(color)), color);
        }
        assert_eq!(to_hsv([1.0, 1.0, 0.0]), [1.0, 1.0, 1.0]);
    }

    #[test]
    fn test_neutral_table_changes_nothing() {
        let mut table = HueTable::new(TO_WIDE);
        let color = [0.7, 0.2, 3.0];
        assert_close(table.apply(color), color);
        table.steps = [6, 2, 3];
        table.entries = vec![[0.0, 1.0, 1.0, 0.0]; 36];
        assert_close(table.apply(color), color);
        table.is_encoded = true;
        assert_close(table.apply(color), color);
    }

    #[test]
    fn test_changes() {
        let mut table = HueTable::new([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
        // Green turns blue, and nothing else changes.
        table.steps = [3, 2, 1];
        table.entries = vec![[0.0, 1.0, 1.0, 0.0]; 6];
        table.entries[2][0] = 120.0;
        table.entries[3][0] = 120.0;
        assert_close(table.change([0.0, 0.5, 0.0]), [0.0, 0.0, 0.5]);
        assert_close(table.change([0.5, 0.0, 0.0]), [0.5, 0.0, 0.0]);
        // Halfway between green and blue, half of the change.
        assert_close(table.change([0.0, 0.5, 0.5]), [0.0, 0.0, 0.5]);
        // Only the saturated half is without color.
        table.entries = [[0.0, 1.0, 1.0, 0.0], [0.0, 0.0, 1.0, 0.0]].repeat(3);
        assert_close(table.change([0.5, 0.0, 0.0]), [0.5; 3]);
        assert_close(table.change([0.4; 3]), [0.4; 3]);
    }
}
