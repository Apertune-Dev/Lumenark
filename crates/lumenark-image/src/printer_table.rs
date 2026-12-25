//! Converts colors with the tables in the ICC profile of a printer, for RGB and CMYK.
//!
//! `moxcms` could do this as well, but it first converts every profile to a table with 33 steps
//! for red, green, and blue. That is off by 2 of 255 on average, and by up to 20. It also has no
//! black point compensation.

use half::f16;
use lumenark_core::{ColorSpace, RenderingIntent};
use moxcms::{
    ColorProfile, DataColorSpace, LutDataType, LutMultidimensionalType, LutStore, LutType,
    LutWarehouse, Matrix3d, ToneReprCurve,
};

use crate::black_point::black_point;
use crate::color::{Matrix, Rgb, multiply};
use crate::linear_image::Pixel;
use crate::profile::{at, colorants, icc_profile, inverse, sample, to_single, white_balanced};

/// White of the colors that profiles convert to and from (CIE XYZ).
pub(crate) const D50: Rgb = [0.9642, 1.0, 0.8249];

/// Highest value of CIE XYZ in tables.
const HIGHEST_XYZ: f32 = 1.0 + 32767.0 / 32768.0;

/// Red, green, and blue, or the four inks. The last value is not used for three channels.
pub(crate) type Numbers = [f32; 4];

/// How tables store CIE Lab or CIE XYZ as numbers from 0 to 1.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Encoding {
    Xyz,
    Lab,
    /// White has the number 0xff00 instead of 0xffff.
    OldLab,
}

/// Converts between CIE XYZ and the numbers of a printer, in one direction.
#[derive(Debug, Clone)]
pub(crate) struct ColorTable {
    encoding: Encoding,
    steps: Vec<Step>,
}

#[derive(Debug, Clone)]
enum Step {
    /// Evenly spaced samples for each channel.
    Curves(Vec<Vec<f32>>),
    Matrix(Matrix, Rgb),
    Grid(Grid),
}

/// Colors for evenly spaced numbers.
#[derive(Debug, Clone)]
struct Grid {
    /// Steps in each direction. The last one changes fastest.
    steps: Vec<usize>,
    values: Vec<Numbers>,
}

impl ColorTable {
    /// CIE XYZ to numbers. `None` for tables with an unusual structure.
    pub fn to_printer(profile: &ColorProfile, table: &LutWarehouse) -> Option<Self> {
        Self::new(profile, table, true)
    }

    /// Numbers to CIE XYZ.
    pub fn from_printer(profile: &ColorProfile, table: &LutWarehouse) -> Option<Self> {
        Self::new(profile, table, false)
    }

    fn new(profile: &ColorProfile, table: &LutWarehouse, is_to_printer: bool) -> Option<Self> {
        let inks = channels(profile)?;
        let (inputs, outputs) = if is_to_printer { (3, inks) } else { (inks, 3) };
        let is_lab = match profile.pcs {
            DataColorSpace::Lab => true,
            DataColorSpace::Xyz => false,
            _ => return None,
        };
        let has_channels =
            |from: u8, to: u8| (usize::from(from), usize::from(to)) == (inputs, outputs);
        match table {
            LutWarehouse::Lut(table)
                if has_channels(table.num_input_channels, table.num_output_channels) =>
            {
                Some(Self {
                    encoding: match (is_lab, table.lut_type) {
                        (false, _) => Encoding::Xyz,
                        (true, LutType::Lut16) => Encoding::OldLab,
                        (true, _) => Encoding::Lab,
                    },
                    steps: simple_steps(table, inputs, outputs, is_to_printer && !is_lab)?,
                })
            }
            LutWarehouse::Multidimensional(table)
                if has_channels(table.num_input_channels, table.num_output_channels) =>
            {
                let encoding = if is_lab { Encoding::Lab } else { Encoding::Xyz };
                let steps = steps_with_curves(table, inputs, outputs, is_to_printer)?;
                Some(Self { encoding, steps })
            }
            _ => None,
        }
    }

    pub fn numbers(&self, xyz: Rgb) -> Numbers {
        let [x, y, z] = self.encoding.encode(xyz);
        self.convert([x, y, z, 0.0])
            .map(|number| number.clamp(0.0, 1.0))
    }

    pub fn xyz(&self, numbers: Numbers) -> Rgb {
        let [x, y, z, _] = self.convert(numbers);
        self.encoding.decode([x, y, z])
    }

    fn convert(&self, mut value: Numbers) -> Numbers {
        for step in &self.steps {
            match step {
                Step::Curves(curves) => {
                    for (value, curve) in value.iter_mut().zip(curves) {
                        *value = at(curve, value.clamp(0.0, 1.0));
                    }
                }
                Step::Matrix(matrix, bias) => {
                    let [x, y, z, _] = value;
                    let [x, y, z] = multiply(matrix, [x, y, z]);
                    value = [x + bias[0], y + bias[1], z + bias[2], 0.0];
                }
                Step::Grid(grid) => value = grid.look_up(value),
            }
        }
        value
    }
}

/// How many numbers a color has. `None` for profiles that are neither RGB nor CMYK.
pub(crate) fn channels(profile: &ColorProfile) -> Option<usize> {
    match profile.color_space {
        DataColorSpace::Rgb => Some(3),
        DataColorSpace::Cmyk => Some(4),
        _ => None,
    }
}

/// The types `mft1` and `mft2`. The matrix only counts for CIE XYZ at the start.
fn simple_steps(
    table: &LutDataType,
    inputs: usize,
    outputs: usize,
    has_matrix: bool,
) -> Option<Vec<Step>> {
    let matrix = Step::Matrix(to_matrix(&table.matrix), [0.0; 3]);
    let sizes = vec![usize::from(table.num_clut_grid_points); inputs];
    let mut steps: Vec<_> = has_matrix.then_some(matrix).into_iter().collect();
    steps.push(curves(&table.input_table, inputs)?);
    steps.push(Step::Grid(Grid::new(sizes, outputs, &table.clut_table)?));
    steps.push(curves(&table.output_table, outputs)?);
    Some(steps)
}

/// The types `mBA`, and `mAB`, which has everything in the opposite order.
fn steps_with_curves(
    table: &LutMultidimensionalType,
    inputs: usize,
    outputs: usize,
    is_to_printer: bool,
) -> Option<Vec<Step>> {
    let curves = |curves: &[ToneReprCurve], channels: usize| -> Option<Option<Step>> {
        if curves.is_empty() {
            return Some(None);
        }
        let samples: Option<Vec<_>> = curves.iter().map(sample).collect();
        (curves.len() == channels).then_some(Some(Step::Curves(samples?)))
    };
    let inks = if is_to_printer { outputs } else { inputs };
    let mut steps = vec![curves(&table.b_curves, 3)?];
    let before_grid = curves(&table.m_curves, 3)?;
    // Without these curves, there is no matrix.
    if before_grid.is_some() {
        let bias = table.bias.v.map(|value| value as f32);
        steps.push(Some(Step::Matrix(to_matrix(&table.matrix), bias)));
    }
    steps.push(before_grid);
    if let Some(values) = &table.clut {
        let sizes = table.grid_points.iter().take(inputs);
        let sizes = sizes.map(|size| usize::from(*size)).collect();
        steps.push(Some(Step::Grid(Grid::new(sizes, outputs, values)?)));
        steps.push(curves(&table.a_curves, inks)?);
    } else if inks != 3 {
        return None;
    }
    if !is_to_printer {
        steps.reverse();
    }
    Some(steps.into_iter().flatten().collect())
}

/// Between linear light, as in photos, and CIE XYZ.
#[derive(Debug, Clone)]
pub(crate) struct Light {
    /// To ProPhoto RGB, where impossible colors are cut off.
    to_wide: Matrix,
    wide_to_xyz: Matrix,
    from_xyz: Matrix,
}

impl Light {
    pub fn new() -> Option<Self> {
        let white = D50.map(f64::from);
        let srgb = white_balanced(colorants(&icc_profile(ColorSpace::Srgb)), white);
        let wide = white_balanced(colorants(&icc_profile(ColorSpace::ProPhotoRgb)), white);
        Some(Self {
            to_wide: crate::Profile::of(ColorSpace::ProPhotoRgb).from_linear,
            wide_to_xyz: to_single(wide),
            from_xyz: to_single(inverse(&srgb)?),
        })
    }

    pub fn to_xyz(&self, color: Rgb) -> Rgb {
        // Not `clamp` alone, which keeps NaN.
        let wide = multiply(&self.to_wide, color).map(|light| light.max(0.0).clamp(0.0, 1.0));
        multiply(&self.wide_to_xyz, wide)
    }

    pub fn of_xyz(&self, xyz: Rgb) -> Rgb {
        multiply(&self.from_xyz, xyz)
    }
}

/// Converts linear light to the numbers of a printer.
#[derive(Debug, Clone)]
pub(crate) struct PrinterTable {
    light: Light,
    /// How bright black becomes, compared to white.
    black: f32,
    table: ColorTable,
    is_cmyk: bool,
}

impl PrinterTable {
    /// `None` if there are no usable tables.
    pub fn new(
        profile: &ColorProfile,
        intent: RenderingIntent,
        black_point_compensation: bool,
    ) -> Option<Self> {
        let (table, intent) = table_to_printer(profile, intent)?;
        let table = ColorTable::to_printer(profile, table)?;
        Some(Self {
            light: Light::new()?,
            black: black_point(profile, &table, intent, black_point_compensation),
            table,
            is_cmyk: channels(profile) == Some(4),
        })
    }

    pub fn is_cmyk(&self) -> bool {
        self.is_cmyk
    }

    /// Numbers from 0 to 1 for a row of pixels.
    pub fn encode_row(&self, source: &[Pixel], numbers: &mut Vec<Numbers>) {
        numbers.clear();
        numbers.extend(source.iter().map(|pixel| {
            let [r, g, b, alpha] = pixel.map(f16::to_f32);
            let mut numbers = self.table.numbers(self.wanted([r, g, b]));
            if !self.is_cmyk {
                numbers[3] = alpha.clamp(0.0, 1.0);
            }
            numbers
        }));
    }

    /// The color to print in CIE XYZ, after black point compensation.
    pub fn wanted(&self, color: Rgb) -> Rgb {
        let xyz = self.light.to_xyz(color);
        std::array::from_fn(|i| xyz[i] * (1.0 - self.black) + D50[i] * self.black)
    }
}

/// The table for an intent and what it is for. Many profiles have a table for one intent only.
pub(crate) fn table_to_printer(
    profile: &ColorProfile,
    intent: RenderingIntent,
) -> Option<(&LutWarehouse, RenderingIntent)> {
    let perceptual = profile.lut_b_to_a_perceptual.as_ref();
    let colorimetric = profile.lut_b_to_a_colorimetric.as_ref();
    let perceptual = perceptual.map(|table| (table, RenderingIntent::Perceptual));
    let colorimetric = colorimetric.map(|table| (table, RenderingIntent::RelativeColorimetric));
    match intent {
        RenderingIntent::Perceptual => perceptual.or(colorimetric),
        RenderingIntent::RelativeColorimetric => colorimetric.or(perceptual),
    }
}

/// The table that tells how numbers look on paper. This is measured, so the intent of an export
/// does not matter.
pub(crate) fn table_from_printer(profile: &ColorProfile) -> Option<ColorTable> {
    let table = profile.lut_a_to_b_colorimetric.as_ref();
    let table = table.or(profile.lut_a_to_b_perceptual.as_ref())?;
    ColorTable::from_printer(profile, table)
}

impl Encoding {
    fn encode(self, xyz: Rgb) -> Rgb {
        if self == Self::Xyz {
            return xyz.map(|value| value / HIGHEST_XYZ);
        }
        let [l, a, b] = to_lab(xyz);
        let encoded = [l / 100.0, (a + 128.0) / 255.0, (b + 128.0) / 255.0];
        if self == Self::OldLab {
            encoded.map(|value| value * (65280.0 / 65535.0))
        } else {
            encoded
        }
    }

    fn decode(self, encoded: Rgb) -> Rgb {
        if self == Self::Xyz {
            return encoded.map(|value| value * HIGHEST_XYZ);
        }
        let [l, a, b] = if self == Self::OldLab {
            encoded.map(|value| value * (65535.0 / 65280.0))
        } else {
            encoded
        };
        to_xyz([l * 100.0, a * 255.0 - 128.0, b * 255.0 - 128.0])
    }
}

/// CIE 15.
pub(crate) fn to_lab(xyz: Rgb) -> Rgb {
    let [x, y, z] = std::array::from_fn(|i| {
        let value = xyz[i] / D50[i];
        if value > 216.0 / 24389.0 {
            value.cbrt()
        } else {
            (24389.0 / 27.0 * value + 16.0) / 116.0
        }
    });
    [116.0 * y - 16.0, 500.0 * (x - y), 200.0 * (y - z)]
}

pub(crate) fn to_xyz([l, a, b]: Rgb) -> Rgb {
    let y = (l + 16.0) / 116.0;
    let roots = [y + a / 500.0, y, y - b / 200.0];
    std::array::from_fn(|i| {
        let cube = roots[i].powi(3);
        let value = if cube > 216.0 / 24389.0 {
            cube
        } else {
            (116.0 * roots[i] - 16.0) * 27.0 / 24389.0
        };
        value * D50[i]
    })
}

impl Grid {
    fn new(steps: Vec<usize>, outputs: usize, values: &LutStore) -> Option<Self> {
        let values = to_numbers(values);
        let is_complete = values.len() == steps.iter().product::<usize>() * outputs;
        let is_usable = (3..=4).contains(&steps.len()) && steps.iter().all(|steps| *steps > 1);
        let to_color = |values: &[f32]| {
            let mut color = [0.0; 4];
            for (color, value) in color.iter_mut().zip(values) {
                *color = *value;
            }
            color
        };
        (is_complete && is_usable).then(|| Self {
            steps,
            values: values.chunks_exact(outputs).map(to_color).collect(),
        })
    }

    /// The average of the 8 or 16 values around a color. Grey stays grey, because it changes in
    /// only one direction.
    fn look_up(&self, color: Numbers) -> Numbers {
        // The values around it, of which half are combined for every direction.
        let mut indices = [0; 16];
        let mut parts = [0.0; 4];
        let mut count = 1;
        for (i, steps) in self.steps.iter().enumerate() {
            let position = color[i].clamp(0.0, 1.0) * (steps - 1) as f32;
            let index = (position as usize).min(steps - 2);
            parts[i] = position - index as f32;
            for corner in (0..count).rev() {
                let first = indices[corner] * steps + index;
                indices[corner * 2] = first;
                indices[corner * 2 + 1] = first + 1;
            }
            count *= 2;
        }
        let mut values = [[0.0; 4]; 16];
        for (value, index) in values.iter_mut().zip(&indices[..count]) {
            *value = self.values[*index];
        }
        for part in parts[..self.steps.len()].iter().rev() {
            count /= 2;
            for i in 0..count {
                let (a, b) = (values[i * 2], values[i * 2 + 1]);
                values[i] = std::array::from_fn(|i| a[i] + (b[i] - a[i]) * part);
            }
        }
        values[0]
    }
}

/// One curve after the other.
fn curves(values: &LutStore, channels: usize) -> Option<Step> {
    let values = to_numbers(values);
    let length = values.len() / channels;
    if length < 2 || !values.len().is_multiple_of(channels) {
        return None;
    }
    let curves = values.chunks_exact(length).map(<[f32]>::to_vec);
    Some(Step::Curves(curves.collect()))
}

fn to_numbers(values: &LutStore) -> Vec<f32> {
    match values {
        LutStore::Store8(values) => values.iter().map(|v| f32::from(*v) / 255.0).collect(),
        LutStore::Store16(values) => values.iter().map(|v| f32::from(*v) / 65535.0).collect(),
    }
}

fn to_matrix(matrix: &Matrix3d) -> Matrix {
    matrix.v.map(|row| row.map(|value| value as f32))
}

#[cfg(test)]
mod tests {
    use moxcms::ToneReprCurve;

    use super::*;

    /// Numbers for the corners of a table with two steps that changes nothing.
    fn corners() -> LutStore {
        let corners = (0..8_u16)
            .flat_map(|corner| [4, 2, 1].map(|bit| if corner & bit > 0 { u16::MAX } else { 0 }));
        LutStore::Store16(corners.collect())
    }

    fn table(pcs: DataColorSpace) -> ColorTable {
        let mut profile = ColorProfile::new_srgb();
        profile.pcs = pcs;
        let straight = || vec![ToneReprCurve::Lut(Vec::new()); 3];
        let table = LutMultidimensionalType {
            num_input_channels: 3,
            num_output_channels: 3,
            grid_points: std::array::from_fn(|i| if i < 3 { 2 } else { 0 }),
            clut: Some(corners()),
            b_curves: straight(),
            // The matrix halves everything and adds 0.1.
            matrix: Matrix3d {
                v: [[0.5, 0.0, 0.0], [0.0, 0.5, 0.0], [0.0, 0.0, 0.5]],
            },
            bias: moxcms::Vector3d { v: [0.1; 3] },
            m_curves: straight(),
            // Gamma 2.
            a_curves: vec![ToneReprCurve::Parametric(vec![2.0]); 3],
        };
        ColorTable::to_printer(&profile, &LutWarehouse::Multidimensional(table)).unwrap()
    }

    fn assert_close(actual: [f32; 4], [x, y, z]: Rgb) {
        let is_close = (actual.iter().zip([x, y, z, 0.0])).all(|(a, b)| (a - b).abs() < 1e-3);
        assert!(is_close, "{actual:?} instead of {:?}", [x, y, z]);
    }

    #[test]
    fn test_curves_and_matrix_in_order() {
        let expected = |numbers: Rgb| numbers.map(|number| (number * 0.5 + 0.1).powi(2));
        let neutral = 128.0 / 255.0;
        let lab = table(DataColorSpace::Lab);
        assert_close(lab.numbers(D50), expected([1.0, neutral, neutral]));
        assert_close(lab.numbers([0.0; 3]), expected([0.0, neutral, neutral]));

        let xyz = table(DataColorSpace::Xyz);
        let half = D50.map(|v| v * 0.5);
        assert_close(xyz.numbers(half), expected(half.map(|v| v / HIGHEST_XYZ)));
    }

    #[test]
    fn test_light_without_a_value_is_black() {
        let light = Light::new().unwrap();
        assert_eq!(light.to_xyz([f32::NAN; 3]), [0.0; 3]);
        let [x, y, z] = light.of_xyz(light.to_xyz([0.2, 0.5, 0.1]));
        assert_close([x, y, z, 0.0], [0.2, 0.5, 0.1]);
    }

    #[test]
    fn test_lab_and_back() {
        for lab in [
            [0.0; 3],
            [50.0, 20.0, -30.0],
            [3.0, 1.0, 1.0],
            [100.0, 0.0, 0.0],
        ] {
            for encoding in [Encoding::Xyz, Encoding::Lab, Encoding::OldLab] {
                let [l, a, b] = to_lab(encoding.decode(encoding.encode(to_xyz(lab))));
                let [x, y, z] = lab;
                assert!(
                    [l - x, a - y, b - z].iter().all(|d| d.abs() < 0.01),
                    "{lab:?}"
                );
            }
        }
    }

    #[test]
    fn test_grid_with_four_channels() {
        // Different steps, and values that only depend on their position.
        let steps = vec![2, 3, 4, 5];
        let mut values = Vec::new();
        for i in 0..2 * 3 * 4 * 5 {
            let [k, y, m, c] = [i % 5, i / 5 % 4, i / 20 % 3, i / 60].map(f64::from);
            let sum = c * 0.1 + m / 2.0 * 0.2 + y / 3.0 * 0.3 + k / 4.0 * 0.4;
            values.extend([(sum * 65535.0).round() as u16, 0, u16::MAX]);
        }
        let grid = Grid::new(steps, 3, &LutStore::Store16(values)).unwrap();
        for color in [
            [0.0; 4],
            [1.0; 4],
            [0.3, 0.6, 0.45, 0.8],
            [0.9, 0.1, 0.7, 0.2],
        ] {
            let [c, m, y, k] = color;
            let sum = c * 0.1 + m * 0.2 + y * 0.3 + k * 0.4;
            assert_close(grid.look_up(color), [sum, 0.0, 1.0]);
        }
    }

    #[test]
    fn test_incomplete_tables_are_refused() {
        assert!(Grid::new(vec![2; 3], 3, &corners()).is_some());
        assert!(Grid::new(vec![3; 3], 3, &corners()).is_none());
        assert!(Grid::new(vec![1, 2, 4], 3, &corners()).is_none());
    }
}
