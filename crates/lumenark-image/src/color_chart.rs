//! Reads a photo of a color chart with 24 patches, such as that of the Calibrite ColorChecker
//! Passport Photo 2, to make a camera profile and to set the white balance (ADR-053).

mod find;
mod fit;
mod solve;

use lumenark_core::LensCorrection;

use crate::color::{Matrix, Rgb, encode, multiply, product};
use crate::error::ImageError;
use crate::hue_table::FROM_WIDE;
use crate::lens::Warp;
use crate::renderer::Photo;
use solve::solve;

pub use fit::ChartProfile;

/// Patches in each direction.
const COLUMNS: usize = 6;
const ROWS: usize = 4;
const COUNT: usize = COLUMNS * ROWS;

/// The part of a patch that is measured in each direction. Edges can have reflections or shadows.
const MEASURED: f64 = 0.5;

/// How different the colors can be from those of the chart. It is about 10 in good photos, and
/// more than 30 if the chart is somewhere else.
const HIGHEST_DIFFERENCE: f32 = 22.0;

/// CIE Lab for D50 of the charts that are made since November 2014, published by the
/// manufacturer. By row, from dark skin to black.
const PATCHES: [[f32; 3]; COUNT] = [
    [37.54, 14.37, 14.92],
    [64.66, 19.27, 17.5],
    [49.32, -3.82, -22.54],
    [43.46, -12.74, 22.72],
    [54.94, 9.61, -24.79],
    [70.48, -32.26, -0.37],
    [62.73, 35.83, 56.5],
    [39.43, 10.75, -45.17],
    [50.57, 48.64, 16.67],
    [30.1, 22.54, -20.87],
    [71.77, -24.13, 58.19],
    [71.51, 18.24, 67.37],
    [28.37, 15.42, -49.8],
    [54.38, -39.72, 32.27],
    [42.43, 51.05, 28.62],
    [81.8, 2.67, 80.41],
    [50.63, 51.28, -14.12],
    [49.57, -29.71, -28.32],
    [95.19, -1.03, 2.93],
    [81.29, -0.57, 0.44],
    [66.89, -0.75, -0.06],
    [50.76, -0.13, 0.14],
    [35.63, -0.46, -0.48],
    [20.64, 0.07, -0.46],
];

/// The first of the grey patches, which is white.
const WHITE_PATCH: usize = 18;
/// Grey patches that are neither close to white nor to black.
const MIDDLE_GREYS: std::ops::Range<usize> = 19..22;

/// The white of the values above, and of camera profiles (D50).
pub(crate) const WHITE: Rgb = [0.9642, 1.0, 0.8249];

/// CIE XYZ with the white above to linear ProPhoto RGB.
pub(crate) const WIDE_FROM_XYZ: Matrix = [
    [1.345_943_3, -0.255_607_5, -0.051_111_8],
    [-0.544_598_9, 1.508_167_3, 0.020_535_1],
    [0.0, 0.0, 1.211_812_8],
];

fn xyz_from_lab([lightness, a, b]: Rgb) -> Rgb {
    let y = (lightness + 16.0) / 116.0;
    let light = |value: f32| {
        if value > 6.0 / 29.0 {
            value.powi(3)
        } else {
            (value - 4.0 / 29.0) * 108.0 / 841.0
        }
    };
    let xyz = [y + a / 500.0, y, y - b / 200.0].map(light);
    std::array::from_fn(|i| xyz[i] * WHITE[i])
}

fn lab_from_xyz(xyz: Rgb) -> Rgb {
    let [x, y, z] = std::array::from_fn(|i| {
        let light = xyz[i] / WHITE[i];
        if light > 216.0 / 24389.0 {
            light.cbrt()
        } else {
            light * 841.0 / 108.0 + 4.0 / 29.0
        }
    });
    [116.0 * y - 16.0, 500.0 * (x - y), 200.0 * (y - z)]
}

fn srgb_from_xyz() -> Matrix {
    product(&FROM_WIDE, &WIDE_FROM_XYZ)
}

/// The patches of the chart in linear sRGB.
fn reference_light() -> [Rgb; COUNT] {
    let matrix = srgb_from_xyz();
    PATCHES.map(|lab| multiply(&matrix, xyz_from_lab(lab)))
}

/// Where a chart is on a photo with a corrected lens.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChartArea {
    /// The outer corners of the patches with dark skin, turquoise, black, and white, as fractions
    /// of the width and height of the photo.
    pub corners: [[f32; 2]; 4],
}

impl ChartArea {
    /// In the middle of a photo, for moving it by hand.
    pub fn in_middle([width, height]: [u32; 2]) -> Self {
        let (width, height) = (width.max(1) as f32, height.max(1) as f32);
        let side = width.min(height) * 0.5;
        let [x, y] = [side / width / 2.0, side / height / 3.0];
        Self {
            corners: [
                [0.5 - x, 0.5 - y],
                [0.5 + x, 0.5 - y],
                [0.5 + x, 0.5 + y],
                [0.5 - x, 0.5 + y],
            ],
        }
    }

    /// The outlines of all patches, or only the part in the middle that is measured. `None` if the
    /// corners do not form an area.
    pub fn outlines(&self, is_measured_part: bool) -> Option<[[[f32; 2]; 4]; COUNT]> {
        let places = Places::for_corners(self.corners)?;
        let half = if is_measured_part {
            MEASURED / 2.0
        } else {
            0.5
        };
        Some(std::array::from_fn(|index| {
            let [x, y] = center(index);
            [(-half, -half), (half, -half), (half, half), (-half, half)]
                .map(|(dx, dy)| places.at([x + dx, y + dy]))
        }))
    }

    /// The colors that the patches should have, encoded as sRGB.
    pub fn colors() -> [[u8; 3]; COUNT] {
        let encoded = |light: f32| (encode(light.clamp(0.0, 1.0)) * 255.0).round() as u8;
        reference_light().map(|color| color.map(encoded))
    }

    /// The same corners, starting with another one.
    fn turned(&self, by: usize) -> Self {
        Self {
            corners: std::array::from_fn(|i| self.corners[(i + by) % 4]),
        }
    }

    /// Whether the corners go around the area in the direction of a clock, without a dent.
    fn is_convex(&self) -> bool {
        (0..4).all(|i| {
            let [a, b, c] = [0, 1, 2].map(|step| self.corners[(i + step) % 4]);
            (b[0] - a[0]) * (c[1] - b[1]) - (b[1] - a[1]) * (c[0] - b[0]) > 1e-7
        })
    }
}

/// The middle of a patch, with a distance of 1 between patches.
fn center(index: usize) -> [f64; 2] {
    [
        (index % COLUMNS) as f64 + 0.5,
        (index / COLUMNS) as f64 + 0.5,
    ]
}

/// A projection from the chart, whose patches have a size of 1, to the photo.
struct Places([f64; 8]);

impl Places {
    fn for_corners(corners: [[f32; 2]; 4]) -> Option<Self> {
        let [width, height] = [COLUMNS as f64, ROWS as f64];
        let from = [[0.0, 0.0], [width, 0.0], [width, height], [0.0, height]];
        Self::fit(from.into_iter().zip(corners))
    }

    /// The best one for at least four points.
    fn fit(points: impl Iterator<Item = ([f64; 2], [f32; 2])>) -> Option<Self> {
        let mut left = [[0.0; 8]; 8];
        let mut right = [0.0; 8];
        for ([x, y], to) in points {
            let [u, v] = to.map(f64::from);
            let rows = [
                ([x, y, 1.0, 0.0, 0.0, 0.0, -u * x, -u * y], u),
                ([0.0, 0.0, 0.0, x, y, 1.0, -v * x, -v * y], v),
            ];
            for (row, value) in rows {
                for i in 0..8 {
                    for k in 0..8 {
                        left[i][k] += row[i] * row[k];
                    }
                    right[i] += row[i] * value;
                }
            }
        }
        solve(left, right).map(Self)
    }

    fn at(&self, [x, y]: [f64; 2]) -> [f32; 2] {
        let [a, b, c, d, e, f, g, h] = self.0;
        let depth = g * x + h * y + 1.0;
        [
            ((a * x + b * y + c) / depth) as f32,
            ((d * x + e * y + f) / depth) as f32,
        ]
    }

    fn area(&self) -> ChartArea {
        let [width, height] = [COLUMNS as f64, ROWS as f64];
        ChartArea {
            corners: [[0.0, 0.0], [width, 0.0], [width, height], [0.0, height]]
                .map(|corner| self.at(corner)),
        }
    }
}

/// How different the colors are from those of the chart, on average. The light of the photo makes
/// no difference.
fn difference(colors: &[Rgb; COUNT], reference: &[Rgb; COUNT]) -> f32 {
    let mut gains = [0.0; 3];
    for (i, gain) in gains.iter_mut().enumerate() {
        let sum = |values: fn(f32, f32) -> f32| -> f32 {
            let greys = WHITE_PATCH..COUNT;
            greys.map(|k| values(colors[k][i], reference[k][i])).sum()
        };
        let squares = sum(|color, _| color * color);
        *gain = sum(|color, expected| color * expected) / squares.max(1e-12);
    }
    if gains.iter().any(|gain| !gain.is_finite() || *gain <= 0.0) {
        return f32::INFINITY;
    }
    let brightness = |color: Rgb| color.map(|light| encode(light.clamp(0.0, 1.0)) * 100.0);
    let differences = colors.iter().zip(reference).map(|(color, expected)| {
        let color = brightness(std::array::from_fn(|i| color[i] * gains[i]));
        let expected = brightness(*expected);
        let squares = (0..3).map(|i| (color[i] - expected[i]).powi(2));
        squares.sum::<f32>().sqrt()
    });
    differences.sum::<f32>() / COUNT as f32
}

/// Why a photo of a chart cannot be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ChartProblem {
    #[error("The chart is not in this place. Move the corners to those of the 24 color patches")]
    NotFound,
    #[error("The white patch is too bright to be measured. Take the photo with less exposure")]
    TooBright,
    #[error("The chart is too dark. Take the photo with more exposure")]
    TooDark,
    #[error("No profile fits to these colors. Take the photo in even light without reflections")]
    Unusable,
}

/// The measured colors of a chart.
#[derive(Debug, Clone, PartialEq)]
pub struct ChartReading {
    /// Where it is, starting at the right corner.
    pub area: ChartArea,
    /// In linear sRGB, as the decoder shows them.
    colors: [Rgb; COUNT],
}

impl ChartReading {
    fn new(area: ChartArea, colors: [Rgb; COUNT]) -> Result<Self, ChartProblem> {
        /// How much light of the white patch the next one has, if both can be measured.
        const HIGHEST_RATIO: f32 = 0.82;
        const LOWEST_LIGHT: f32 = 0.02;

        let light = colors.map(crate::color::luminance);
        if light[WHITE_PATCH] < LOWEST_LIGHT {
            return Err(ChartProblem::TooDark);
        }
        if light[WHITE_PATCH + 1] > light[WHITE_PATCH] * HIGHEST_RATIO {
            return Err(ChartProblem::TooBright);
        }
        Ok(Self { area, colors })
    }
}

impl Photo {
    /// Find a chart. This is slow.
    pub fn find_color_chart(&self, lens: &LensCorrection) -> Result<Option<ChartArea>, ImageError> {
        let image = self.corrected(lens, &[], find::LONGEST)?;
        Ok(find::find(&image))
    }

    /// Measure the colors of a chart, which can start at any corner.
    pub fn read_color_chart(
        &self,
        area: &ChartArea,
        lens: &LensCorrection,
    ) -> Result<Result<ChartReading, ChartProblem>, ImageError> {
        if !area.is_convex() {
            return Ok(Err(ChartProblem::NotFound));
        }
        let reference = reference_light();
        let mut best: Option<(f32, ChartReading)> = None;
        let mut problem = ChartProblem::NotFound;
        for by in 0..4 {
            let area = area.turned(by);
            let Some(colors) = self.patch_colors(&area, lens)? else {
                continue;
            };
            let difference = difference(&colors, &reference);
            if difference > HIGHEST_DIFFERENCE {
                continue;
            }
            match ChartReading::new(area, colors) {
                Ok(reading) if best.as_ref().is_none_or(|(least, _)| difference < *least) => {
                    best = Some((difference, reading));
                }
                Ok(_) => {}
                Err(e) => problem = e,
            }
        }
        Ok(best.map(|(_, reading)| reading).ok_or(problem))
    }

    /// Make a camera profile from the colors of a chart in this photo. `camera` is the name of the
    /// maker and the model.
    pub fn chart_profile(
        &self,
        reading: &ChartReading,
        name: &str,
        camera: Option<&str>,
    ) -> Result<ChartProfile, ChartProblem> {
        let response = self.look().and_then(|look| look.camera.as_ref());
        let response = response.ok_or(ChartProblem::Unusable)?;
        reading.fit(response, name, camera)
    }

    /// `None` if a part of the chart is outside of the photo.
    fn patch_colors(
        &self,
        area: &ChartArea,
        lens: &LensCorrection,
    ) -> Result<Option<[Rgb; COUNT]>, ImageError> {
        /// Pixels that are measured in each direction.
        const STEPS: usize = 32;
        /// Dust and scratches are among the darkest and brightest of them.
        const IGNORED: usize = STEPS * STEPS / 8;

        let Some(places) = Places::for_corners(area.corners) else {
            return Ok(None);
        };
        let size = self.size();
        let warp = Warp::new(lens, size)?;
        let image = self.image();
        let mut colors = [[0.0; 3]; COUNT];
        for (index, color) in colors.iter_mut().enumerate() {
            let [x, y] = center(index);
            let mut pixels = Vec::with_capacity(STEPS * STEPS);
            for step in 0..STEPS * STEPS {
                let part = |step: usize| ((step as f64 + 0.5) / STEPS as f64 - 0.5) * MEASURED;
                let place = places.at([x + part(step % STEPS), y + part(step / STEPS)]);
                let pixel = [0, 1].map(|axis| place[axis] * size[axis] as f32);
                let ([_, pixel, _], gain) = match &warp {
                    Some(warp) => warp.source(pixel)?,
                    None => ([pixel; 3], 1.0),
                };
                let is_inside = |axis: usize| pixel[axis] >= 0.0 && pixel[axis] < size[axis] as f32;
                if !is_inside(0) || !is_inside(1) {
                    return Ok(None);
                }
                let [red, green, blue, _] = image.get(pixel[0] as u32, pixel[1] as u32);
                pixels.push([red, green, blue].map(|light| light * gain));
            }
            let light = |color: &Rgb| crate::color::luminance(*color);
            pixels.sort_by(|a, b| light(a).total_cmp(&light(b)));
            let pixels = &pixels[IGNORED..pixels.len() - IGNORED];
            for pixel in pixels {
                *color = std::array::from_fn(|i| color[i] + pixel[i] / pixels.len() as f32);
            }
        }
        Ok(Some(colors))
    }
}

#[cfg(test)]
mod tests;
