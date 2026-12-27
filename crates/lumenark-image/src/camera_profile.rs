//! Applies camera profiles to RAW photos that are decoded already (ADR-032).
//!
//! The decoder can apply profiles too, but cuts off highlights before. Its colors depend on
//! those of the camera only by a matrix, so this can go back to them.

use flashraw::{CameraProfile as ProfileData, ColorMatrix, FrameInfo, SensorLayout, TableEncoding};
use lumenark_core::CameraProfile;
use std::sync::Arc;

use crate::color::{Matrix, Rgb, inverse, multiply, product};
use crate::color_chart::{WHITE, WIDE_FROM_XYZ};
use crate::highlights::camera_from_srgb;
use crate::hue_table::HueTable;
use crate::look::{Look, TO_WIDE};
use crate::look_files;

/// CIE XYZ to the colors in which eyes adapt to a white (Bradford).
const CONES: Matrix = [
    [0.8951, 0.2664, -0.1614],
    [-0.7502, 1.7135, 0.0367],
    [0.0389, -0.0685, 1.0296],
];

/// How a camera saw a photo.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct CameraResponse {
    /// Linear sRGB to the balanced colors of the camera.
    pub from_srgb: Matrix,
    /// What the camera measures for white.
    pub neutral: Rgb,
    /// CIE XYZ to the colors of the camera without a white balance, as far as they are known.
    pub from_xyz: Option<Matrix>,
    pub embedded: Option<Arc<ProfileData>>,
}

impl CameraResponse {
    /// `None` if the camera does not see red, green, and blue.
    pub fn new(info: &FrameInfo, embedded: Option<ProfileData>) -> Option<Self> {
        let has_other_colors = info
            .cfa
            .is_some_and(|pattern| pattern.four_colour_order().is_some());
        if has_other_colors || info.layout == SensorLayout::Foveon {
            return None;
        }
        let [red, green, blue, _] = info.white_balance.map_or([1.0; 4], |wb| wb.coeffs);
        let neutral = [green / red, 1.0, green / blue];
        let is_usable = neutral
            .iter()
            .all(|value| value.is_finite() && *value > 0.0);
        Some(Self {
            from_srgb: camera_from_srgb(&info.color_matrices)?,
            neutral: if is_usable { neutral } else { [1.0; 3] },
            from_xyz: info.color_matrices.preferred().and_then(rows),
            embedded: embedded.map(Arc::new),
        })
    }

    /// What a profile does before all edits.
    pub fn table(&self, profile: &ProfileData) -> Result<HueTable, String> {
        before_edits(self, profile)
    }

    pub fn has_embedded(&self) -> bool {
        self.embedded.is_some()
    }
}

/// What to do with a RAW photo before and after all edits.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct Development {
    pub before: Option<HueTable>,
    pub after: Option<HueTable>,
    pub curve: Option<Arc<Look>>,
}

impl Development {
    /// Without a profile.
    pub fn standard(look: &Arc<Look>) -> Self {
        Self {
            curve: Some(Arc::clone(look)),
            ..Self::default()
        }
    }

    pub fn new(look: &Arc<Look>, profile: &CameraProfile) -> Result<Self, String> {
        let curve = match profile {
            CameraProfile::Standard => return Ok(Self::standard(look)),
            CameraProfile::Neutral => Some(look.flattened(0.5)),
            CameraProfile::Flat => Some(look.flattened(1.0)),
            CameraProfile::Linear => None,
            CameraProfile::Embedded => {
                let camera = look.camera.as_ref();
                let embedded = camera.and_then(|camera| camera.embedded.as_ref());
                let profile = embedded.ok_or("the photo contains no profile")?;
                return Self::from_profile(look, profile);
            }
            CameraProfile::File { file, .. } => {
                return Self::from_profile(look, &*look_files::profile(file)?);
            }
        };
        Ok(Self {
            curve: curve.map(Arc::new),
            ..Self::default()
        })
    }

    fn from_profile(look: &Arc<Look>, profile: &ProfileData) -> Result<Self, String> {
        let camera = look
            .camera
            .as_ref()
            .ok_or("this camera cannot use profiles")?;
        let before = camera.table(profile)?;
        let after = profile.look_table.as_ref().map(|table| {
            let mut after = HueTable::new(TO_WIDE);
            let values = table.data.iter().copied();
            fill(&mut after, table.dims, values, table.encoding);
            after
        });
        // Profiles without a curve expect the usual one.
        let own = profile.tone_curve.as_deref().and_then(Look::new);
        Ok(Self {
            before: Some(before),
            after,
            curve: Some(own.map_or_else(|| Arc::clone(look), Arc::new)),
        })
    }
}

/// The matrix and the hue table of a profile.
fn before_edits(camera: &CameraResponse, profile: &ProfileData) -> Result<HueTable, String> {
    let temperature = temperature(&profile.color_matrices, camera.neutral);
    let exposure = (profile.baseline_exposure_offset as f32)
        .clamp(-32.0, 32.0)
        .exp2();

    let mut before = HueTable::new(TO_WIDE);
    if let Some(to_xyz) = xyz_from_camera(profile, camera.neutral, temperature)? {
        // White has to stay white in spite of rounded values.
        let matrix = product(&WIDE_FROM_XYZ, &to_xyz);
        let matrix = matrix.map(|row| {
            let sum: f32 = row.iter().sum();
            row.map(|value| value / sum)
        });
        before.matrix = product(&matrix, &camera.from_srgb);
    }
    before.matrix = before.matrix.map(|row| row.map(|value| value * exposure));
    if let Some(map) = &profile.hue_sat_map {
        let calibrations = if profile.color_matrices.len() > 1 {
            &profile.color_matrices
        } else {
            &profile.forward_matrices
        };
        let weight = first_weight(calibrations, temperature);
        let second = map.data2.as_ref().unwrap_or(&map.data);
        let mixed = map.data.iter().zip(second);
        let mixed = mixed.map(|(a, b)| a * weight + b * (1.0 - weight));
        fill(&mut before, map.dims, mixed, map.encoding);
    }
    Ok(before)
}

fn fill(
    table: &mut HueTable,
    steps: [u32; 3],
    values: impl Iterator<Item = f32>,
    encoding: TableEncoding,
) {
    let values: Vec<f32> = values.collect();
    let (entries, _) = values.as_chunks::<3>();
    table.entries = entries
        .iter()
        .map(|[hue, saturation, value]| [*hue, *saturation, *value, 0.0])
        .collect();
    table.steps = steps;
    table.is_encoded = encoding == TableEncoding::Srgb;
}

/// From the balanced colors of the camera to CIE XYZ. `None` if the profile leaves this to the
/// decoder.
fn xyz_from_camera(
    profile: &ProfileData,
    neutral: Rgb,
    temperature: f32,
) -> Result<Option<Matrix>, String> {
    if let Some(forward) = mixed(&profile.forward_matrices, temperature) {
        return Ok(Some(forward));
    }
    let Some(from_xyz) = mixed(&profile.color_matrices, temperature) else {
        return Ok(None);
    };
    let damaged = "its color matrix is damaged";
    let to_xyz = inverse(&from_xyz).ok_or(damaged)?;
    let white = multiply(&to_xyz, neutral);
    if white.iter().any(|value| *value <= 1e-6) {
        return Err(damaged.into());
    }
    // Adapt from the white of the photo to the one of profiles.
    let adapt = adapted(white, WHITE).ok_or(damaged)?;
    let balanced = product(&to_xyz, &diagonal(neutral));
    Ok(Some(product(&adapt, &balanced)))
}

fn diagonal(factors: Rgb) -> Matrix {
    std::array::from_fn(|i| std::array::from_fn(|k| if i == k { factors[i] } else { 0.0 }))
}

/// How colors look with another white, both in CIE XYZ.
pub(crate) fn adapted(from: Rgb, to: Rgb) -> Option<Matrix> {
    let (from, to) = (multiply(&CONES, from), multiply(&CONES, to));
    let factors = std::array::from_fn(|i| to[i] / from[i]);
    let result = product(&inverse(&CONES)?, &product(&diagonal(factors), &CONES));
    let is_finite = result.iter().flatten().all(|value| value.is_finite());
    is_finite.then_some(result)
}

/// The temperature of a light in CIE XYZ (McCamy's approximation). `None` for black.
pub(crate) fn color_temperature(xyz: Rgb) -> Option<f32> {
    let sum: f32 = xyz.iter().sum();
    let [x, y] = [xyz[0] / sum, xyz[1] / sum];
    let n = (x - 0.3320) / (0.1858 - y);
    let temperature = 449.0 * n.powi(3) + 3525.0 * n.powi(2) + 6823.3 * n + 5520.33;
    temperature.is_finite().then_some(temperature)
}

/// The color temperature of the light in a photo, from what the camera measures for white.
fn temperature(matrices: &[ColorMatrix], neutral: Rgb) -> f32 {
    let mut temperature = 5000.0;
    for _ in 0..30 {
        let matrix = mixed(matrices, temperature).and_then(|matrix| inverse(&matrix));
        let Some(matrix) = matrix else { break };
        let Some(next) = color_temperature(multiply(&matrix, neutral)) else {
            break;
        };
        // Averages, because it can otherwise jump back and forth.
        temperature = (temperature + next.clamp(1800.0, 25000.0)) / 2.0;
    }
    temperature
}

/// How much the first of two calibrations counts at a color temperature.
fn first_weight(matrices: &[ColorMatrix], temperature: f32) -> f32 {
    let [first, second, ..] = matrices else {
        return 1.0;
    };
    match (
        first.illuminant.temperature(),
        second.illuminant.temperature(),
    ) {
        (Some(first), Some(second)) if (first - second).abs() > 1.0 => {
            let weight = (1.0 / temperature - 1.0 / second) / (1.0 / first - 1.0 / second);
            weight.clamp(0.0, 1.0)
        }
        _ => 0.5,
    }
}

fn rows(matrix: &ColorMatrix) -> Option<Matrix> {
    let (rows, rest) = matrix.values.as_chunks::<3>();
    rows.try_into().ok().filter(|_| rest.is_empty())
}

/// The matrix between the first two calibrations.
fn mixed(matrices: &[ColorMatrix], temperature: f32) -> Option<Matrix> {
    let first = rows(matrices.first()?)?;
    let Some(second) = matrices.get(1).and_then(rows) else {
        return Some(first);
    };
    let weight = first_weight(matrices, temperature);
    Some(std::array::from_fn(|i| {
        std::array::from_fn(|k| first[i][k] * weight + second[i][k] * (1.0 - weight))
    }))
}

#[cfg(test)]
mod tests {
    use flashraw::{DecodeOptions, FlashRaw, OutputFormat};
    use flashraw::{Illuminant, ProfileTable};

    use super::*;
    use crate::test_support::sample_dng_with_balance;

    fn matrix(illuminant: Illuminant, values: [f32; 9]) -> ColorMatrix {
        ColorMatrix::new(illuminant, 3, values.to_vec()).unwrap()
    }

    fn table(steps: [u32; 3], entry: impl Fn(u32) -> [f32; 3]) -> ProfileTable {
        let entries = (0..steps.iter().product()).flat_map(entry).collect();
        ProfileTable::new(steps, entries, TableEncoding::Linear).unwrap()
    }

    fn color_matrices() -> Vec<ColorMatrix> {
        vec![
            matrix(
                Illuminant(17),
                [0.9, -0.3, -0.05, -0.4, 1.2, 0.2, -0.05, 0.2, 0.6],
            ),
            matrix(
                Illuminant(21),
                [0.7, -0.2, -0.06, -0.45, 1.25, 0.21, -0.1, 0.25, 0.7],
            ),
        ]
    }

    /// Profiles look like the decoder shows them, if nothing is cut off.
    #[test]
    fn test_profiles_match_the_decoder() {
        let hues = |index: u32| {
            [
                (index % 7) as f32 * 3.0 - 9.0,
                1.0 - (index % 3) as f32 * 0.1,
                1.0 + (index % 2) as f32 * 0.1,
            ]
        };
        let mut only_colors = ProfileData::default();
        only_colors.color_matrices = color_matrices();
        let mut complete = only_colors.clone();
        complete.forward_matrices = vec![
            matrix(
                Illuminant(17),
                [0.6, 0.25, 0.1142, 0.25, 0.8, -0.05, 0.02, 0.05, 0.7549],
            ),
            matrix(
                Illuminant(21),
                [0.5, 0.3, 0.1642, 0.2, 0.85, -0.05, 0.01, 0.1, 0.7149],
            ),
        ];
        let mut map = table([6, 4, 1], hues);
        map.data2 = Some(table([6, 4, 1], |i| hues(i + 1)).data);
        complete.hue_sat_map = Some(map);
        complete.look_table = Some(table([8, 3, 5], hues));
        complete.baseline_exposure_offset = -0.3;
        complete.tone_curve = Some(vec![[0.0, 0.0], [1.0, 1.0]]);

        for (name, profile) in [("matrices", only_colors), ("all", complete)] {
            let profile = ProfileData::from_dcp(&profile.to_dcp()).unwrap();
            for mosaic in [
                [20000, 12000, 12000, 5000],
                [4000, 15000, 15000, 9000],
                [6000, 9000, 9000, 20000],
            ] {
                let content = sample_dng_with_balance(64, 48, 1, mosaic, [5, 4, 6]);
                let raw = FlashRaw::open(content).unwrap();
                let decode = |profile: Option<ProfileData>| {
                    let mut options = DecodeOptions::new(OutputFormat::LinearRgbF32);
                    options.camera_profile = profile;
                    let frame = raw.decode(options).unwrap();
                    let pixels = frame.as_f32().unwrap();
                    [pixels[0], pixels[1], pixels[2]]
                };
                let expected = decode(Some(profile.clone()));

                let mut look = Look::new(&[[0.0, 0.0], [1.0, 1.0]]).unwrap();
                look.camera = CameraResponse::new(raw.frame_info(), None).map(Arc::new);
                let steps = Development::from_profile(&Arc::new(look), &profile).unwrap();
                let mut color = steps.before.unwrap().apply(decode(None));
                if let Some(after) = steps.after {
                    color = after.apply(color);
                }
                let is_close = (0..3).all(|i| (color[i] - expected[i]).abs() < 2e-3);
                assert!(is_close, "{name}: {color:?} instead of {expected:?}");
            }
        }
    }

    #[test]
    fn test_built_in_profiles() {
        let points = [
            [0.0, 0.0],
            [0.05, 0.02],
            [0.18, 0.39],
            [0.6, 0.9],
            [1.0, 1.0],
        ];
        let look = Arc::new(Look::new(&points).unwrap());
        let grey = |profile, light: f32| {
            let steps = Development::new(&look, &profile).unwrap();
            assert!(steps.before.is_none() && steps.after.is_none());
            steps
                .curve
                .map_or(light, |curve| curve.apply([light; 3])[0])
        };
        for light in [0.03, 0.1] {
            let standard = grey(CameraProfile::Standard, light);
            let neutral = grey(CameraProfile::Neutral, light);
            assert!(neutral > standard && grey(CameraProfile::Flat, light) > neutral);
        }
        // Dark tones become brighter, but not those in the middle.
        for profile in [CameraProfile::Neutral, CameraProfile::Flat] {
            assert!((grey(profile.clone(), 0.18) - 0.39).abs() < 5e-3);
            assert!((grey(profile, 1.0) - 1.0).abs() < 1e-3);
        }
        assert_eq!(grey(CameraProfile::Linear, 0.3), 0.3);
        assert!(Development::new(&look, &CameraProfile::Embedded).is_err());
    }

    #[test]
    fn test_damaged_profiles() {
        let content = sample_dng_with_balance(64, 48, 1, [9000; 4], [1; 3]);
        let raw = FlashRaw::open(content).unwrap();
        let mut look = Look::new(&[[0.0, 0.0], [1.0, 1.0]]).unwrap();
        look.camera = CameraResponse::new(raw.frame_info(), None).map(Arc::new);
        let mut profile = ProfileData::default();
        profile.color_matrices = vec![matrix(Illuminant(21), [0.0; 9])];
        assert!(Development::from_profile(&Arc::new(look), &profile).is_err());
    }
}
