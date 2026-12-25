//! What a RAW photo itself says about its lens (ADR-042).
//!
//! Cameras store it in different forms. All of them are brought into the form of the lens
//! database, so that everything else works the same for both.

use flashraw::FlashRaw;
use flashraw::lens::{LensCorrectionOptions, LensPolicy, LensStep, Warp};
use lumenark_core::{Fringes, LensProfile};

use super::Shot;

/// Distances from the center to compare, in each direction.
const STEPS: u8 = 40;
/// Largest difference to the original data, as a part of half the diagonal. This cannot be seen.
const MAX_BEND_ERROR: f64 = 0.001;
/// The same for colors compared to each other, where less is visible.
const MAX_FRINGE_ERROR: f64 = 0.000_12;
/// Largest difference in brightness.
const MAX_LIGHT_ERROR: f64 = 0.02;

/// How to correct the lens, if the photo contains it and it is known how to read it.
pub(crate) fn embedded_profile(raw: &FlashRaw, shot: &Shot) -> Option<LensProfile> {
    let mut options = LensCorrectionOptions::default();
    let steps = raw.lens_corrections(&options).model.steps;
    if steps.is_empty() {
        return None;
    }
    // DNG files can require a correction, which decoding already does.
    options.policy = LensPolicy::Off;
    if !raw.lens_corrections(&options).model.steps.is_empty() {
        return None;
    }
    let info = raw.frame_info();
    let (area, crop) = (info.active_area, info.crop);
    let frame = Frame {
        // Steps count from the corner of the active area, and from the center of its first pixel.
        center: [
            f64::from(crop.x) - f64::from(area.x) + (f64::from(crop.width) - 1.0) / 2.0,
            f64::from(crop.y) - f64::from(area.y) + (f64::from(crop.height) - 1.0) / 2.0,
        ],
        half: [f64::from(crop.width) / 2.0, f64::from(crop.height) / 2.0],
    };
    let shape = Shape::new(&steps, &frame)?;
    Some(LensProfile {
        lens: shot.lens.clone().unwrap_or_default(),
        is_embedded: true,
        focal_length: shot.focal_length.unwrap_or_default(),
        aperture: shot.aperture,
        distortion: shape.distortion,
        fringes: shape.fringes,
        vignetting: shape.vignetting,
    })
}

/// The part of the sensor that belongs to the photo, in pixels.
struct Frame {
    center: [f64; 2],
    half: [f64; 2],
}

impl Frame {
    fn radius(&self) -> f64 {
        self.half[0].hypot(self.half[1])
    }

    /// Positions from the center to the corners and the middle of all sides.
    fn positions(&self) -> impl Iterator<Item = [f64; 2]> {
        const DIRECTIONS: [[f64; 2]; 8] = [
            [1.0, 1.0],
            [-1.0, 1.0],
            [1.0, -1.0],
            [-1.0, -1.0],
            [1.0, 0.0],
            [-1.0, 0.0],
            [0.0, 1.0],
            [0.0, -1.0],
        ];
        DIRECTIONS.into_iter().flat_map(move |direction| {
            (1..=STEPS).map(move |step| {
                let part = f64::from(step) / f64::from(STEPS);
                [0, 1].map(|axis| self.center[axis] + direction[axis] * self.half[axis] * part)
            })
        })
    }

    /// Distance from the center. Corners are at 1.
    fn distance(&self, position: [f64; 2]) -> f64 {
        let [x, y] = [0, 1].map(|axis| position[axis] - self.center[axis]);
        x.hypot(y) / self.radius()
    }

    /// How far apart two positions are.
    fn gap(&self, a: [f64; 2], b: [f64; 2]) -> f64 {
        (a[0] - b[0]).hypot(a[1] - b[1]) / self.radius()
    }

    /// Move a position away from the center.
    fn resized(&self, position: [f64; 2], factor: f64) -> [f64; 2] {
        [0, 1].map(|axis| self.center[axis] + (position[axis] - self.center[axis]) * factor)
    }
}

/// The formulas of [`LensProfile`]. Those that cannot describe the data are left out.
struct Shape {
    distortion: Option<[f32; 4]>,
    fringes: Option<Fringes>,
    vignetting: Option<[f32; 3]>,
}

impl Shape {
    fn new(steps: &[LensStep], frame: &Frame) -> Option<Self> {
        let warps = steps.iter().filter_map(|step| match step {
            LensStep::Warp(warp) => Some(warp),
            _ => None,
        });
        let warps: Vec<&Warp> = warps.collect();
        let shape = match warps[..] {
            [] => Self {
                distortion: None,
                fringes: None,
                vignetting: fit_light(steps, None, frame),
            },
            [warp] => Self {
                distortion: Some(fit_distortion(warp, frame)?),
                fringes: fit_fringes(warp, frame),
                vignetting: fit_light(steps, Some(warp), frame),
            },
            // Several corrections one after the other are not known from any camera.
            _ => return None,
        };
        let shape = Self {
            distortion: shape.distortion.filter(|_| warps[0].distorts()),
            ..shape
        };
        let is_empty =
            shape.distortion.is_none() && shape.fringes.is_none() && shape.vignetting.is_none();
        (!is_empty).then_some(shape)
    }
}

/// `None` if the result would be visibly different, for example because the center is elsewhere.
fn fit_distortion(warp: &Warp, frame: &Frame) -> Option<[f32; 4]> {
    let positions = || frame.positions().map(|to| (to, warp.source(1, to)));
    let factors = fit::<5>(positions().map(|(to, from)| {
        let r = frame.distance(to);
        (
            [1, 2, 3, 4, 5].map(|power| r.powi(power)),
            frame.distance(from),
        )
    }))?;
    let is_close = positions().all(|(to, from)| {
        let r = frame.distance(to);
        let factor = factors
            .iter()
            .rev()
            .fold(0.0, |sum, factor| sum * r + factor);
        frame.gap(frame.resized(to, factor), from) <= MAX_BEND_ERROR
    });
    // The size of the center does not change in a profile. What is shown is chosen later.
    let [size, a, b, c, d] = factors;
    (is_close && size > 0.0).then(|| {
        let mut step = size;
        [a, b, c, d].map(|factor| {
            step *= size;
            (factor / step) as f32
        })
    })
}

fn fit_fringes(warp: &Warp, frame: &Frame) -> Option<Fringes> {
    let channel = |channel: usize| {
        let positions = || {
            let sources = |to| (warp.source(1, to), warp.source(channel, to));
            frame.positions().map(sources)
        };
        let factors = fit::<3>(positions().map(|(green, own)| {
            let r = frame.distance(green);
            ([1, 2, 3].map(|power| r.powi(power)), frame.distance(own))
        }))?;
        let [a, b, c] = factors;
        let is_close = positions().all(|(green, own)| {
            let r = frame.distance(green);
            let factor = a + r * (b + r * c);
            frame.gap(frame.resized(green, factor), own) <= MAX_FRINGE_ERROR
        });
        is_close.then(|| factors.map(|factor| factor as f32))
    };
    if !warp.has_aberration() {
        return None;
    }
    Some(Fringes {
        red: channel(0)?,
        blue: channel(2)?,
    })
}

fn fit_light(steps: &[LensStep], warp: Option<&Warp>, frame: &Frame) -> Option<[f32; 3]> {
    // How much of the light arrives, at a position in the corrected photo.
    let light = |to: [f64; 2]| {
        let from = warp.map_or(to, |warp| warp.source(1, to));
        let mut gain = 1.0;
        let mut is_moved = false;
        for step in steps {
            match step {
                LensStep::Warp(_) => is_moved = true,
                LensStep::Gain(step) => gain *= step.at(if is_moved { to } else { from }),
                _ => {}
            }
        }
        (frame.distance(from), 1.0 / gain)
    };
    if !steps.iter().any(|step| matches!(step, LensStep::Gain(_))) {
        return None;
    }
    let (_, center) = light(frame.center);
    let positions = || {
        let relative = |(r, light): (f64, f64)| (r, light / center - 1.0);
        frame.positions().map(light).map(relative)
    };
    let factors = fit::<3>(positions().map(|(r, light)| ([2, 4, 6].map(|n| r.powi(n)), light)))?;
    let is_close = positions().all(|(r, light)| {
        let square = r * r;
        let [a, b, c] = factors;
        (square * (a + square * (b + square * c)) - light).abs() <= MAX_LIGHT_ERROR
    });
    is_close.then(|| factors.map(|factor| factor as f32))
}

/// Factors for the inputs whose sum is closest to the outputs (least squares).
fn fit<const N: usize>(samples: impl Iterator<Item = ([f64; N], f64)>) -> Option<[f64; N]> {
    let mut matrix = [[0.0; N]; N];
    let mut result = [0.0; N];
    for (inputs, output) in samples {
        for row in 0..N {
            for column in 0..N {
                matrix[row][column] += inputs[row] * inputs[column];
            }
            result[row] += inputs[row] * output;
        }
    }
    for pivot in 0..N {
        let best = (pivot..N).max_by(|a, b| {
            let size = |row: &usize| matrix[*row][pivot].abs();
            size(a).total_cmp(&size(b))
        })?;
        matrix.swap(pivot, best);
        result.swap(pivot, best);
        let pivot_row = matrix[pivot];
        for row in (0..N).filter(|row| *row != pivot) {
            let factor = matrix[row][pivot] / pivot_row[pivot];
            for column in 0..N {
                matrix[row][column] -= factor * pivot_row[column];
            }
            result[row] -= factor * result[pivot];
        }
    }
    for (row, value) in result.iter_mut().enumerate() {
        *value /= matrix[row][row];
    }
    result
        .iter()
        .all(|value| value.is_finite())
        .then_some(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::decode::{decode_image, photo_info};
    use crate::test_support::sample_dng_with_lens;

    const SIZE: [u32; 2] = [120, 80];
    /// Factors for 1, r², r⁴, and r⁶, for red, green, and blue.
    const WARP: [[f64; 4]; 3] = [
        [0.98, 0.0301, 0.004, 0.0],
        [0.98, 0.03, 0.004, 0.0],
        [0.98, 0.0298, 0.004, 0.0],
    ];

    fn profile(file: &[u8]) -> Option<LensProfile> {
        let raw = FlashRaw::open(file).unwrap();
        embedded_profile(&raw, &Shot::default())
    }

    fn close(actual: f64, expected: f64, tolerance: f64) {
        assert!((actual - expected).abs() < tolerance, "{actual} {expected}");
    }

    #[test]
    fn test_formulas_describe_the_same_as_the_file() {
        // Corners get 1 + 0.3 + 0.1 times the light.
        let light = Some([0.3, 0.1]);
        let file = sample_dng_with_lens(SIZE, true, [0.5; 2], WARP, light);
        let profile = profile(&file).unwrap();
        assert!(profile.is_embedded);
        let [a, b, c, d] = profile.distortion.unwrap().map(f64::from);
        let fringes = profile.fringes.unwrap();
        let [e, f, g] = profile.vignetting.unwrap().map(f64::from);
        // Positions count from the middle of the pixel in the corner, not from its border.
        let part = 60f64.hypot(40.0) / 59.5f64.hypot(39.5);
        for step in 1..=10 {
            let r = f64::from(step) / 10.0;
            let q = r * part;
            let source = |[k0, k1, k2, _]: [f64; 4]| r * (k0 + k1 * q * q + k2 * q.powi(4));
            // The size of the center is not part of a profile.
            let x = r * WARP[1][0];
            let green = x * (1.0 + x * (a + x * (b + x * (c + x * d))));
            close(green, source(WARP[1]), 1e-5);
            for (channel, factors) in [(0, fringes.red), (2, fringes.blue)] {
                let [a, b, c] = factors.map(f64::from);
                let factor = a + green * (b + green * c);
                close(factor, source(WARP[channel]) / source(WARP[1]), 1e-5);
            }
            let square = r * r;
            let gain = 1.0 + 0.3 * square + 0.1 * square * square;
            // Measured in the photo before the correction.
            let from = green * green;
            let light = 1.0 + from * (e + from * (f + from * g));
            close(light, 1.0 / gain, 0.005);
        }
    }

    #[test]
    fn test_photos_that_are_corrected_already_have_no_profile() {
        // Decoding does what a file requires.
        let file = sample_dng_with_lens(SIZE, false, [0.5; 2], WARP, None);
        assert_eq!(profile(&file), None);
        let nothing = [[1.0, 0.0, 0.0, 0.0]; 3];
        let file = sample_dng_with_lens(SIZE, true, [0.5; 2], nothing, None);
        assert_eq!(profile(&file), None);
        // The formulas cannot describe another center.
        let strong = [[1.0, 0.3, 0.0, 0.0]; 3];
        let file = sample_dng_with_lens(SIZE, true, [0.3, 0.5], strong, None);
        assert_eq!(profile(&file), None);
    }

    #[test]
    fn test_reading_a_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.dng");
        let file = sample_dng_with_lens(SIZE, true, [0.5; 2], WARP, None);
        std::fs::write(&path, file).unwrap();
        let decoded = decode_image(&path).unwrap();
        let profile = decoded.metadata.lens_profile().unwrap();
        assert!(profile.distortion.is_some() && profile.vignetting.is_none());
        assert_eq!(
            photo_info(&path).unwrap().lens_profile.as_ref(),
            Some(profile)
        );
    }
}
