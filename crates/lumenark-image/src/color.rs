//! Conversion between encoded values and linear light (IEC 61966-2-1), and between the
//! primaries of sRGB and Rec. 2020 (ADR-019).
//!
//! Pixels are stored with the primaries of sRGB, where more saturated colors have
//! negative values. Calculations that need positive ones use Rec. 2020 instead.

/// A color without alpha. Whether it is linear or encoded depends on context.
pub type Rgb = [f32; 3];

/// Decode an sRGB value to linear light.
pub fn decode(value: f32) -> f32 {
    if value <= 0.04045 {
        value / 12.92
    } else {
        ((value + 0.055) / 1.055).powf(2.4)
    }
}

/// Encode linear light as sRGB.
pub fn encode(light: f32) -> f32 {
    if light <= 0.003_130_8 {
        light * 12.92
    } else {
        1.055 * light.powf(1.0 / 2.4) - 0.055
    }
}

/// Red, green, and blue of the result for each channel.
pub type Matrix = [Rgb; 3];

/// Linear sRGB to Rec. 2020 (ITU-R BT.2087). Must match `common.wgsl`.
pub const WIDE_FROM_SRGB: Matrix = [
    [0.627_403_9, 0.329_283_04, 0.043_313_07],
    [0.069_097_29, 0.919_540_4, 0.011_362_32],
    [0.016_391_44, 0.088_013_31, 0.895_595_25],
];

pub const SRGB_FROM_WIDE: Matrix = [
    [1.660_491, -0.587_641_1, -0.072_849_86],
    [-0.124_550_47, 1.132_899_9, -0.008_349_42],
    [-0.018_150_76, -0.100_578_9, 1.118_729_7],
];

pub fn multiply(matrix: &Matrix, color: Rgb) -> Rgb {
    matrix.map(|row| row[0] * color[0] + row[1] * color[1] + row[2] * color[2])
}

/// The matrix that applies `second` first, and then `first`.
pub(crate) fn product(first: &Matrix, second: &Matrix) -> Matrix {
    std::array::from_fn(|row| {
        std::array::from_fn(|column| (0..3).map(|k| first[row][k] * second[k][column]).sum())
    })
}

/// `None` if there is none.
pub(crate) fn inverse(matrix: &Matrix) -> Option<Matrix> {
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

/// Perceived brightness of a color in linear light (Rec. 709).
pub fn luminance([red, green, blue]: Rgb) -> f32 {
    0.2126 * red + 0.7152 * green + 0.0722 * blue
}

/// The same for a color with the primaries of Rec. 2020.
pub fn wide_luminance([red, green, blue]: Rgb) -> f32 {
    0.2627 * red + 0.6780 * green + 0.0593 * blue
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_known_values() {
        for (light, encoded) in [(0.0, 0.0), (0.5, 0.7354), (0.25, 0.5371), (1.0, 1.0)] {
            assert!((encode(light) - encoded).abs() < 1e-3);
            assert!((decode(encoded) - light).abs() < 1e-3);
        }
    }

    #[test]
    fn test_wide_colors() {
        let color = [0.9, 0.2, 0.05];
        let wide = multiply(&WIDE_FROM_SRGB, color);
        assert!((wide_luminance(wide) - luminance(color)).abs() < 1e-3);
        let back = multiply(&SRGB_FROM_WIDE, wide);
        assert!((0..3).all(|i| (back[i] - color[i]).abs() < 1e-5));
    }
}
