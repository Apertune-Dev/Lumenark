//! Makes a camera profile from the measured colors of a chart.
//!
//! A matrix that keeps white is fitted first. A table with small changes of hue, saturation, and
//! brightness then corrects a part of what is left.

use flashraw::{
    CameraProfile as ProfileData, ColorMatrix, Illuminant, ProfileTable, TableEncoding,
};

use crate::adjust::{Adjust, neutralize};
use crate::camera_profile::{CameraResponse, adapted, color_temperature};
use crate::color::{Matrix, Rgb, inverse, luminance, multiply, product};
use crate::color_chart::solve::solve;
use crate::color_chart::{
    COUNT, ChartProblem, ChartReading, MIDDLE_GREYS, PATCHES, WHITE, WHITE_PATCH, WIDE_FROM_XYZ,
    lab_from_xyz, srgb_from_xyz, xyz_from_lab,
};
use crate::hue_table::to_hsv;
use lumenark_core::{Adjustments, Light, WhiteBalance};

/// Steps of hue and saturation in the table.
const HUES: usize = 36;
const SATURATIONS: usize = 9;
/// How far the correction of a patch reaches, with a saturation of 1 for the purest colors.
const REACH: f32 = 0.16;
/// The largest change of the table: degrees, and factors.
const HIGHEST_SHIFT: f32 = 15.0;
const HIGHEST_FACTOR: f32 = 1.25;
/// A profile with a larger average difference would do more harm than good.
const WORST: f32 = 8.0;
/// How much larger the average difference in the photo can be than that of the profile alone.
const HIGHEST_LOSS: f32 = 1.0;

/// A camera profile that was made from a chart.
#[derive(Debug, Clone, PartialEq)]
pub struct ChartProfile {
    /// The content of a `.dcp` file.
    pub file: Vec<u8>,
    /// The average difference of the patches (CIEDE2000) in this photo without and with the
    /// profile, each after the white balance was corrected.
    pub before: f32,
    pub after: f32,
    /// The same with the profile in a photo with the right white balance from the camera.
    pub best: f32,
    /// Temperature and tint that make the grey patches grey, used together with the profile.
    pub white_balance: Option<[f32; 2]>,
    /// The exposure in stops that gives the grey patches their light, used together with both.
    pub exposure: Option<f32>,
    /// The white balance of the photo is so far from the light of the chart that colors stay less
    /// exact, because it is only corrected after the profile.
    pub has_cast: bool,
}

impl ChartReading {
    /// Make a profile for the camera of the photo. `camera` is the name of the maker and the
    /// model.
    pub(crate) fn fit(
        &self,
        response: &CameraResponse,
        name: &str,
        camera: Option<&str>,
    ) -> Result<ChartProfile, ChartProblem> {
        let unusable = ChartProblem::Unusable;
        let light: [Rgb; COUNT] = self
            .colors
            .map(|color| multiply(&response.from_srgb, color));
        // What the camera measures for a white in the light of the chart.
        let grey = self.average_grey(&light);
        if grey
            .iter()
            .any(|value| !value.is_finite() || *value <= 1e-6)
        {
            return Err(unusable);
        }
        let balanced = light.map(|color| std::array::from_fn(|i| color[i] / grey[i]));

        let forward = fit_matrix(&balanced).ok_or(unusable)?;
        let mut profile = ProfileData::default();
        profile.name = Some(name.to_string());
        profile.unique_camera_model = camera.map(str::to_string);
        let neutral: Rgb =
            std::array::from_fn(|i| response.neutral[i] * grey[i] / grey[1] / response.neutral[1]);
        let (from_xyz, illuminant) =
            calibration(&forward, neutral, response.from_xyz.as_ref()).ok_or(unusable)?;
        let matrix = |values: &Matrix| {
            let values = values.as_flattened().to_vec();
            ColorMatrix::new(illuminant, 3, values).ok_or(unusable)
        };
        profile.color_matrices = vec![matrix(&from_xyz)?];
        profile.forward_matrices = vec![matrix(&forward)?];

        let to_srgb = inverse(&response.from_srgb).ok_or(unusable)?;
        let shown = balanced.map(|color| multiply(&to_srgb, color));
        let standard = average_difference(&shown);
        let develop_all = |profile: &ProfileData| -> Result<f32, ChartProblem> {
            let table = response.table(profile).map_err(|_| unusable)?;
            Ok(average_difference(&shown.map(|color| table.apply(color))))
        };
        let mut best = develop_all(&profile)?;
        let mut with_table = profile.clone();
        with_table.hue_sat_map = hue_table(&balanced, &forward);
        let improved = develop_all(&with_table)?;
        if improved < best {
            (profile, best) = (with_table, improved);
        }
        if !(best < WORST && best <= standard + 0.5) {
            return Err(unusable);
        }

        // What the photo gets: its own white balance comes before the profile, and the one of the
        // user after it.
        let table = response.table(&profile).map_err(|_| unusable)?;
        let (before, ..) = self.corrected(&self.colors);
        let (after, white_balance, light) =
            self.corrected(&self.colors.map(|color| table.apply(color)));
        let stops = -light.log2();
        let (low, high) = Light::EXPOSURE_RANGE.into_inner();
        let has_exposure = white_balance.is_some() && stops.is_finite();
        Ok(ChartProfile {
            file: profile.to_dcp(),
            before,
            after,
            best,
            white_balance,
            exposure: has_exposure.then(|| stops.clamp(low, high)),
            has_cast: after > best + HIGHEST_LOSS,
        })
    }

    /// Make the grey patches grey as the user would. Returns the average difference that is left
    /// with the right brightness, the white balance, and the light of a perfectly white patch.
    fn corrected(&self, colors: &[Rgb; COUNT]) -> (f32, Option<[f32; 2]>, f32) {
        let white = self.average_grey(colors);
        let white_balance = neutralize(white);
        let [temperature, tint] = white_balance.unwrap_or_default();
        let adjust = Adjust::new(&Adjustments {
            white_balance: WhiteBalance { temperature, tint },
            ..Adjustments::default()
        });
        let light = luminance(adjust.apply(white));
        let colors = colors.map(|color| adjust.apply(color).map(|value| value / light));
        (average_difference(&colors), white_balance, light)
    }

    /// The color that a perfectly white patch would have.
    pub(super) fn average_grey(&self, colors: &[Rgb; COUNT]) -> Rgb {
        let count = MIDDLE_GREYS.len() as f32;
        std::array::from_fn(|i| {
            let part = |k: usize| colors[k][i] / xyz_from_lab(PATCHES[k])[1];
            MIDDLE_GREYS.map(part).sum::<f32>() / count
        })
    }
}

/// How different patches are, in linear sRGB.
pub(super) fn average_difference(colors: &[Rgb; COUNT]) -> f32 {
    let Some(to_xyz) = inverse(&srgb_from_xyz()) else {
        return f32::INFINITY;
    };
    let differences = colors
        .iter()
        .zip(PATCHES)
        .map(|(color, expected)| delta_e(lab_from_xyz(multiply(&to_xyz, *color)), expected));
    differences.sum::<f32>() / COUNT as f32
}

/// The matrix from balanced colors of the camera to CIE XYZ that turns white into white.
fn fit_matrix(balanced: &[Rgb; COUNT]) -> Option<Matrix> {
    const STEPS: usize = 40;
    const PARAMETERS: usize = 6;

    // The first two of each row. The third one follows from white.
    let matrix = |values: &[f64; PARAMETERS]| -> Matrix {
        std::array::from_fn(|row| {
            let [a, b] = [values[row * 2] as f32, values[row * 2 + 1] as f32];
            [a, b, WHITE[row] - a - b]
        })
    };
    let errors = |values: &[f64; PARAMETERS]| -> Vec<f64> {
        let matrix = matrix(values);
        balanced
            .iter()
            .zip(PATCHES)
            .flat_map(|(color, expected)| {
                visible_errors(lab_from_xyz(multiply(&matrix, *color)), expected)
            })
            .map(f64::from)
            .collect()
    };
    let total = |errors: &[f64]| errors.iter().map(|error| error * error).sum::<f64>();

    // The best one in light, as a start.
    let mut values = [0.0; PARAMETERS];
    for row in 0..3 {
        let mut left = [[0.0; 2]; 2];
        let mut right = [0.0; 2];
        for (color, expected) in balanced.iter().zip(PATCHES) {
            let color = color.map(f64::from);
            let sides = [color[0] - color[2], color[1] - color[2]];
            let expected = f64::from(xyz_from_lab(expected)[row]);
            let wanted = expected - f64::from(WHITE[row]) * color[2];
            for i in 0..2 {
                for k in 0..2 {
                    left[i][k] += sides[i] * sides[k];
                }
                right[i] += sides[i] * wanted;
            }
        }
        let [a, b] = solve(left, right)?;
        (values[row * 2], values[row * 2 + 1]) = (a, b);
    }

    // The best one for the eye (Levenberg-Marquardt).
    let mut current = errors(&values);
    let mut damping = 1e-2;
    for _ in 0..STEPS {
        const SMALL: f64 = 1e-3;
        let slopes: [Vec<f64>; PARAMETERS] = std::array::from_fn(|i| {
            let mut moved = values;
            moved[i] += SMALL;
            let moved = errors(&moved);
            let pairs = moved.iter().zip(&current);
            pairs.map(|(a, b)| (a - b) / SMALL).collect()
        });
        let sum = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(a, b)| a * b).sum::<f64>();
        let right: [f64; PARAMETERS] = std::array::from_fn(|i| -sum(&slopes[i], &current));
        let left = std::array::from_fn(|i| {
            std::array::from_fn(|k| {
                let extra = if i == k { 1.0 + damping } else { 1.0 };
                sum(&slopes[i], &slopes[k]) * extra
            })
        });
        let Some(change) = solve(left, right) else {
            break;
        };
        let next = std::array::from_fn(|i| values[i] + change[i]);
        let next_errors = errors(&next);
        if total(&next_errors) < total(&current) {
            (values, current) = (next, next_errors);
            damping = (damping * 0.3).max(1e-9);
        } else {
            damping *= 10.0;
        }
    }
    values
        .iter()
        .all(|value| value.is_finite())
        .then(|| matrix(&values))
}

/// Differences of lightness, chroma, and hue. Those of saturated colors are less visible (CIE94).
fn visible_errors(color: Rgb, expected: Rgb) -> Rgb {
    let chroma = |[_, a, b]: Rgb| a.hypot(b);
    let of = chroma(expected);
    let more = chroma(color) - of;
    let sides = (color[1] - expected[1]).hypot(color[2] - expected[2]);
    let hue = (sides * sides - more * more).max(0.0).sqrt();
    [
        color[0] - expected[0],
        more / (1.0 + 0.045 * of),
        hue / (1.0 + 0.015 * of),
    ]
}

/// The matrix from CIE XYZ to the colors of the camera without a white balance, and the light
/// that it is for. Other applications need them to show the temperature of the light.
fn calibration(
    forward: &Matrix,
    neutral: Rgb,
    from_xyz: Option<&Matrix>,
) -> Option<(Matrix, Illuminant)> {
    /// Code and temperature of the kinds of light that profiles know.
    const LIGHTS: [(u16, f32); 5] = [
        (17, 2856.0),
        (23, 5003.0),
        (20, 5500.0),
        (21, 6500.0),
        (22, 7500.0),
    ];

    // The light, as far as the decoder knows the camera.
    let white = from_xyz.and_then(inverse).and_then(|to_xyz| {
        let xyz = multiply(&to_xyz, neutral);
        let is_light = xyz
            .iter()
            .all(|value| value.is_finite() && *value > 0.05 * xyz[1]);
        let temperature = color_temperature(xyz)?;
        let is_usual = is_light && (1800.0..25000.0).contains(&temperature);
        is_usual.then(|| (xyz.map(|value| value / xyz[1]), temperature))
    });
    let (white, temperature) = white.unwrap_or((WHITE, 5003.0));
    let distance = |known: f32| (1.0 / known - 1.0 / temperature).abs();
    let light = LIGHTS
        .into_iter()
        .min_by(|a, b| distance(a.1).total_cmp(&distance(b.1)))?;
    let balanced = product(&inverse(forward)?, &adapted(white, WHITE)?);
    let matrix = std::array::from_fn(|i| balanced[i].map(|value| value * neutral[i]));
    Some((matrix, Illuminant(light.0)))
}

/// Hue in degrees, saturation, and brightness of a balanced color, where profiles change them.
fn wide_hsv(xyz: Rgb) -> Rgb {
    let wide = multiply(&WIDE_FROM_XYZ, xyz).map(|value| value.max(0.0));
    let [hue, saturation, value] = to_hsv(wide);
    [hue * 60.0, saturation, value]
}

/// A correction for what the matrix leaves. It is smooth, and small where no patch is near, so
/// that gradients stay gradients.
fn hue_table(balanced: &[Rgb; COUNT], forward: &Matrix) -> Option<ProfileTable> {
    /// How much no change counts everywhere.
    const REST: f32 = 0.35;

    let place = |hue: f32, saturation: f32| {
        let angle = hue.to_radians();
        [saturation * angle.cos(), saturation * angle.sin()]
    };
    let changes: Vec<([f32; 2], Rgb)> = balanced
        .iter()
        .zip(PATCHES)
        .take(WHITE_PATCH)
        .map(|(color, expected)| {
            let [hue, saturation, value] = wide_hsv(multiply(forward, *color));
            let [to_hue, to_saturation, to_value] = wide_hsv(xyz_from_lab(expected));
            let shift = (to_hue - hue + 540.0).rem_euclid(360.0) - 180.0;
            let factor = |to: f32, from: f32| {
                let factor = to / from.max(1e-3);
                factor.clamp(1.0 / HIGHEST_FACTOR, HIGHEST_FACTOR)
            };
            let change = [
                shift.clamp(-HIGHEST_SHIFT, HIGHEST_SHIFT),
                factor(to_saturation, saturation) - 1.0,
                factor(to_value, value) - 1.0,
            ];
            (place(hue, saturation), change)
        })
        .collect();

    // Brightness comes last, then hue.
    let mut entries = Vec::with_capacity(HUES * SATURATIONS * 3);
    for hue in 0..HUES {
        for step in 0..SATURATIONS {
            let saturation = step as f32 / (SATURATIONS - 1) as f32;
            let [x, y] = place(hue as f32 * 360.0 / HUES as f32, saturation);
            // Grey has to stay as it is.
            let grey = (-(saturation / REACH).powi(2)).exp();
            let mut weights = REST + grey * 3.0;
            let mut sums = [0.0; 3];
            for ([px, py], change) in &changes {
                let distance = (x - px).hypot(y - py) / REACH;
                let weight = (-distance * distance).exp();
                weights += weight;
                sums = std::array::from_fn(|i| sums[i] + change[i] * weight);
            }
            let [shift, saturation_change, value_change] = if step == 0 {
                [0.0; 3]
            } else {
                sums.map(|sum| sum / weights)
            };
            entries.extend([shift, 1.0 + saturation_change, 1.0 + value_change]);
        }
    }
    let steps = [HUES as u32, SATURATIONS as u32, 1];
    ProfileTable::new(steps, entries, TableEncoding::Linear)
}

/// How different two colors in CIE Lab look (CIEDE2000).
fn delta_e([l1, a1, b1]: Rgb, [l2, a2, b2]: Rgb) -> f32 {
    let seventh = |chroma: f32| {
        let power = chroma.powi(7);
        (power / (power + 25f32.powi(7))).sqrt()
    };
    let greater = 1.5 - 0.5 * seventh((a1.hypot(b1) + a2.hypot(b2)) / 2.0);
    let (a1, a2) = (a1 * greater, a2 * greater);
    let (c1, c2) = (a1.hypot(b1), a2.hypot(b2));
    let hue = |a: f32, b: f32| b.atan2(a).to_degrees().rem_euclid(360.0);
    let (h1, h2) = (hue(a1, b1), hue(a2, b2));
    let is_grey = c1 * c2 == 0.0;
    let step = match h2 - h1 {
        _ if is_grey => 0.0,
        step if step > 180.0 => step - 360.0,
        step if step < -180.0 => step + 360.0,
        step => step,
    };
    let middle = match h1 + h2 {
        sum if is_grey => sum,
        sum if (h1 - h2).abs() <= 180.0 => sum / 2.0,
        sum if sum < 360.0 => (sum + 360.0) / 2.0,
        sum => (sum - 360.0) / 2.0,
    };
    let lightness = (l1 + l2) / 2.0;
    let chroma = (c1 + c2) / 2.0;
    let wave = |factor: f32, offset: f32| (middle * factor + offset).to_radians().cos();
    let t = 1.0 - 0.17 * wave(1.0, -30.0) + 0.24 * wave(2.0, 0.0) + 0.32 * wave(3.0, 6.0)
        - 0.20 * wave(4.0, -63.0);
    let square = (lightness - 50.0).powi(2);
    let light = (l2 - l1) / (1.0 + 0.015 * square / (20.0 + square).sqrt());
    let colorful = (c2 - c1) / (1.0 + 0.045 * chroma);
    let turn =
        2.0 * (c1 * c2).sqrt() * (step / 2.0).to_radians().sin() / (1.0 + 0.015 * chroma * t);
    let blue = 60.0 * (-((middle - 275.0) / 25.0).powi(2)).exp();
    let rotation = -2.0 * seventh(chroma) * blue.to_radians().sin();
    (light * light + colorful * colorful + turn * turn + rotation * colorful * turn)
        .max(0.0)
        .sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Pairs from "The CIEDE2000 Color-Difference Formula" by Sharma, Wu, and Dalal.
    #[test]
    fn test_known_differences() {
        for (a, b, expected) in [
            ([50.0, 2.6772, -79.7751], [50.0, 0.0, -82.7485], 2.0425),
            ([50.0, 0.0, 0.0], [50.0, -1.0, 2.0], 2.3669),
            ([50.0, 2.5, 0.0], [73.0, 25.0, -18.0], 27.1492),
            (
                [60.2574, -34.0099, 36.2677],
                [60.4626, -34.1751, 39.4387],
                1.2644,
            ),
            (
                [22.7233, 20.0904, -46.694],
                [23.0331, 14.973, -42.5619],
                2.0373,
            ),
            (
                [90.8027, -2.0831, 1.441],
                [91.1528, -1.6435, 0.0447],
                1.4441,
            ),
        ] {
            let difference = delta_e(a, b);
            assert!(
                (difference - expected).abs() < 2e-3,
                "{difference}, not {expected}"
            );
        }
    }
}
