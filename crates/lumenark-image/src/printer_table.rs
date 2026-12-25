//! Looks up the numbers of a printer in the tables of its ICC profile.
//!
//! `moxcms` could do this as well, but it first converts every profile to a table with 33 steps
//! for red, green, and blue. That is off by 2 of 255 on average, and by up to 20.

use half::f16;
use lumenark_core::ColorSpace;
use moxcms::{
    ColorProfile, DataColorSpace, LutDataType, LutMultidimensionalType, LutStore, LutType,
    LutWarehouse, Matrix3d,
};

use crate::color::{Matrix, Rgb, multiply};
use crate::linear_image::Pixel;
use crate::profile::{at, colorants, icc_profile, sample, to_single, white_balanced};

/// White of the colors that profiles convert to and from (CIE XYZ).
const D50: Rgb = [0.9642, 1.0, 0.8249];

/// Highest value of CIE XYZ in tables.
const HIGHEST_XYZ: f32 = 1.0 + 32767.0 / 32768.0;

/// How tables store CIE Lab or CIE XYZ as numbers from 0 to 1.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Encoding {
    Xyz,
    Lab,
    /// White has the number 0xff00 instead of 0xffff.
    OldLab,
}

/// Converts linear light to the numbers of a printer.
#[derive(Debug, Clone)]
pub(crate) struct PrinterTable {
    /// Linear light to ProPhoto RGB, where impossible colors are cut off.
    to_wide: Matrix,
    /// From there to CIE XYZ.
    to_xyz: Matrix,
    encoding: Encoding,
    /// Applied in this order. Missing curves change nothing.
    before_matrix: Option<Curves>,
    matrix: Option<(Matrix, Rgb)>,
    before_table: Option<Curves>,
    table: Option<Table>,
    after_table: Option<Curves>,
}

/// Evenly spaced samples for each channel.
type Curves = [Vec<f32>; 3];

#[derive(Debug, Clone)]
struct Table {
    /// Steps in each direction. The last one changes fastest.
    steps: [usize; 3],
    values: Vec<Rgb>,
}

impl PrinterTable {
    /// `None` for tables with an unusual structure.
    pub fn new(profile: &ColorProfile, table: &LutWarehouse) -> Option<Self> {
        let is_lab = match profile.pcs {
            DataColorSpace::Lab => true,
            DataColorSpace::Xyz => false,
            _ => return None,
        };
        let wide = crate::Profile::of(ColorSpace::ProPhotoRgb);
        let empty = Self {
            to_wide: wide.from_linear,
            to_xyz: to_single(white_balanced(
                colorants(&icc_profile(ColorSpace::ProPhotoRgb)),
                D50.map(f64::from),
            )),
            encoding: if is_lab { Encoding::Lab } else { Encoding::Xyz },
            before_matrix: None,
            matrix: None,
            before_table: None,
            table: None,
            after_table: None,
        };
        match table {
            LutWarehouse::Lut(table) => empty.with_simple(table),
            LutWarehouse::Multidimensional(table) => empty.with_curves(table),
        }
    }

    /// The types `mft1` and `mft2`.
    fn with_simple(mut self, table: &LutDataType) -> Option<Self> {
        if (table.num_input_channels, table.num_output_channels) != (3, 3) {
            return None;
        }
        if self.encoding == Encoding::Lab {
            if table.lut_type == LutType::Lut16 {
                self.encoding = Encoding::OldLab;
            }
        } else {
            self.matrix = Some((to_matrix(&table.matrix), [0.0; 3]));
        }
        let steps = [usize::from(table.num_clut_grid_points); 3];
        self.before_table = Some(curves(&table.input_table)?);
        self.table = Some(Table::new(steps, &table.clut_table)?);
        self.after_table = Some(curves(&table.output_table)?);
        Some(self)
    }

    /// The type `mBA`.
    fn with_curves(mut self, table: &LutMultidimensionalType) -> Option<Self> {
        if (table.num_input_channels, table.num_output_channels) != (3, 3) {
            return None;
        }
        let curves = |curves: &[moxcms::ToneReprCurve]| -> Option<Option<Curves>> {
            match curves {
                [] => Some(None),
                [a, b, c] => Some(Some([sample(a)?, sample(b)?, sample(c)?])),
                _ => None,
            }
        };
        self.before_matrix = curves(&table.b_curves)?;
        self.before_table = curves(&table.m_curves)?;
        // Without these curves, there is no matrix.
        if self.before_table.is_some() {
            let bias = table.bias.v.map(|value| value as f32);
            self.matrix = Some((to_matrix(&table.matrix), bias));
        }
        if let Some(values) = &table.clut {
            let [x, y, z, ..] = table.grid_points.map(usize::from);
            self.table = Some(Table::new([x, y, z], values)?);
            self.after_table = curves(&table.a_curves)?;
        }
        Some(self)
    }

    /// Numbers from 0 to 1 for a row of pixels.
    pub fn encode_row(&self, source: &[Pixel], numbers: &mut Vec<[f32; 4]>) {
        numbers.clear();
        numbers.extend(source.iter().map(|pixel| {
            let [r, g, b, a] = pixel.map(f16::to_f32);
            let [r, g, b] = self.look_up([r, g, b]);
            [r, g, b, a.clamp(0.0, 1.0)]
        }));
    }

    fn look_up(&self, color: Rgb) -> Rgb {
        // Not `clamp` alone, which keeps NaN.
        let wide = multiply(&self.to_wide, color).map(|light| light.max(0.0).clamp(0.0, 1.0));
        let mut value = self.encoding.encode(multiply(&self.to_xyz, wide));
        value = apply(self.before_matrix.as_ref(), value);
        if let Some((matrix, bias)) = &self.matrix {
            let result = multiply(matrix, value);
            value = std::array::from_fn(|i| result[i] + bias[i]);
        }
        value = apply(self.before_table.as_ref(), value);
        if let Some(table) = &self.table {
            value = table.look_up(value);
        }
        apply(self.after_table.as_ref(), value).map(|number| number.clamp(0.0, 1.0))
    }
}

impl Encoding {
    fn encode(self, xyz: Rgb) -> Rgb {
        let [x, y, z] = xyz;
        if self == Self::Xyz {
            return [x, y, z].map(|value| value / HIGHEST_XYZ);
        }
        let [x, y, z] = [x / D50[0], y / D50[1], z / D50[2]].map(|value| {
            // CIE 15.
            if value > 216.0 / 24389.0 {
                value.cbrt()
            } else {
                (24389.0 / 27.0 * value + 16.0) / 116.0
            }
        });
        let [l, a, b] = [116.0 * y - 16.0, 500.0 * (x - y), 200.0 * (y - z)];
        let encoded = [l / 100.0, (a + 128.0) / 255.0, (b + 128.0) / 255.0];
        if self == Self::OldLab {
            encoded.map(|value| value * (65280.0 / 65535.0))
        } else {
            encoded
        }
    }
}

impl Table {
    fn new(steps: [usize; 3], values: &LutStore) -> Option<Self> {
        let values = to_numbers(values);
        let (values, rest) = values.as_chunks::<3>();
        let is_complete = values.len() == steps.iter().product::<usize>() && rest.is_empty();
        (is_complete && steps.iter().all(|steps| *steps > 1)).then(|| Self {
            steps,
            values: values.to_vec(),
        })
    }

    /// The average of the 8 values around a color. Grey stays grey, because it changes in only one
    /// direction.
    fn look_up(&self, color: Rgb) -> Rgb {
        let mut index = [0; 3];
        let mut part = [0.0; 3];
        for i in 0..3 {
            let position = color[i].clamp(0.0, 1.0) * (self.steps[i] - 1) as f32;
            index[i] = (position as usize).min(self.steps[i] - 2);
            part[i] = position - index[i] as f32;
        }
        let [_, y, z] = self.steps;
        let first = (index[0] * y + index[1]) * z + index[2];
        let mix = |a: Rgb, b: Rgb, part: f32| -> Rgb {
            std::array::from_fn(|i| a[i] + (b[i] - a[i]) * part)
        };
        let line = |start: usize| mix(self.values[start], self.values[start + 1], part[2]);
        let area = |start: usize| mix(line(start), line(start + z), part[1]);
        mix(area(first), area(first + y * z), part[0])
    }
}

fn apply(curves: Option<&Curves>, value: Rgb) -> Rgb {
    match curves {
        Some(curves) => std::array::from_fn(|i| at(&curves[i], value[i].clamp(0.0, 1.0))),
        None => value,
    }
}

/// Three curves after each other.
fn curves(values: &LutStore) -> Option<Curves> {
    let values = to_numbers(values);
    let length = values.len() / 3;
    if length < 2 || values.len() % 3 > 0 {
        return None;
    }
    let mut curves = values.chunks_exact(length).map(<[f32]>::to_vec);
    Some([curves.next()?, curves.next()?, curves.next()?])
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

    fn table(pcs: DataColorSpace) -> PrinterTable {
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
        PrinterTable::new(&profile, &LutWarehouse::Multidimensional(table)).unwrap()
    }

    fn assert_close(actual: Rgb, expected: Rgb) {
        let is_close = (0..3).all(|i| (actual[i] - expected[i]).abs() < 1e-3);
        assert!(is_close, "{actual:?} instead of {expected:?}");
    }

    #[test]
    fn test_curves_and_matrix_in_order() {
        let expected = |numbers: Rgb| numbers.map(|number| (number * 0.5 + 0.1).powi(2));
        let neutral = 128.0 / 255.0;
        let lab = table(DataColorSpace::Lab);
        assert_close(lab.look_up([1.0; 3]), expected([1.0, neutral, neutral]));
        assert_close(lab.look_up([0.0; 3]), expected([0.0, neutral, neutral]));
        assert_close(
            lab.look_up([f32::NAN; 3]),
            expected([0.0, neutral, neutral]),
        );

        let xyz = table(DataColorSpace::Xyz);
        assert_close(
            xyz.look_up([0.5; 3]),
            expected(D50.map(|v| v * 0.5 / HIGHEST_XYZ)),
        );
    }

    #[test]
    fn test_incomplete_tables_are_refused() {
        assert!(Table::new([2; 3], &corners()).is_some());
        assert!(Table::new([3; 3], &corners()).is_none());
        assert!(Table::new([1, 2, 4], &corners()).is_none());
    }
}
