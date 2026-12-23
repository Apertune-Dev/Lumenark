//! Vignette and grain. They depend on where a pixel is in the crop.
//!
//! All of this must match `effects.wgsl`.

use lumenark_core::{Adjustments, Grain, Vignette};

use crate::color::{Rgb, SRGB_FROM_WIDE, WIDE_FROM_SRGB, decode, encode, multiply, wide_luminance};

/// Stops that a vignette of -100 and 100 changes the corners by.
const DARKEST: f32 = 5.0;
const BRIGHTEST: f32 = 2.0;
/// Distance of the edge from the center for the smallest and largest midpoint. Corners are at 1.
const EDGE: [f32; 2] = [0.4, 1.0];
/// Half of the width of the edge without and with full feather.
const FEATHER: [f32; 2] = [0.01, 0.5];

/// Size of the smallest and largest grain, as a part of the longer side of the photo.
const GRAIN_SIZE: [f32; 2] = [0.000_22, 0.001_2];
/// Encoded brightness that grain of 100 changes middle tones by, for a noise of 1.
const GRAIN_STRENGTH: f32 = 0.4;

/// Where the pixels of a view are in the crop. Lengths are in photo pixels.
#[derive(Debug, Clone, Copy)]
pub struct Place {
    /// The corner of the first pixel.
    pub origin: [f32; 2],
    /// Distance between pixels.
    pub step: [f32; 2],
    /// Width and height of the crop.
    pub crop: [f32; 2],
    /// The longer side of the photo.
    pub photo: f32,
}

impl Place {
    /// The center of a pixel.
    pub fn position(&self, x: u32, y: u32) -> [f32; 2] {
        let pixel = [x, y].map(|at| at as f32 + 0.5);
        [0, 1].map(|axis| self.origin[axis] + pixel[axis] * self.step[axis])
    }
}

/// Settings that do not depend on the photo.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Effects {
    vignette: Vignette,
    grain: Grain,
}

impl Effects {
    /// `None` if they change nothing.
    pub fn new(adjustments: &Adjustments) -> Option<Self> {
        let (vignette, grain) = (adjustments.vignette, adjustments.grain);
        (!vignette.is_neutral() || !grain.is_neutral()).then_some(Self { vignette, grain })
    }

    pub fn at(&self, place: &Place) -> PlacedEffects {
        PlacedEffects::new(self, place)
    }
}

/// Effects for a certain view, in the form that is passed to the shader.
#[derive(Debug, Clone, Copy, Default)]
pub struct PlacedEffects {
    /// Brightness of the corners in stops. 0 without a vignette.
    pub stops: f32,
    /// Distances between which the vignette gets stronger.
    pub start: f32,
    pub end: f32,
    /// 2 for ellipses. Larger ones are more like rectangles.
    pub exponent: f32,
    /// Distances from the center at which the shape reaches the corners.
    pub axes: [f32; 2],
    pub center: [f32; 2],
    /// 0 without grain.
    pub grain: f32,
    /// Size of a grain.
    pub cell: f32,
    /// Strength of larger, irregular grain.
    pub roughness: f32,
}

impl PlacedEffects {
    fn new(Effects { vignette, grain }: &Effects, place: &Place) -> Self {
        let between = |[from, to]: [f32; 2], percent: f32| from + (to - from) * percent / 100.0;

        let strength = vignette.amount / 100.0;
        let edge = between(EDGE, vignette.midpoint);
        let width = between(FEATHER, vignette.feather);
        let round = vignette.roundness / 100.0;
        let exponent = 2.0 * 4.0_f32.powf((-round).max(0.0));
        let half = place.crop.map(|side| (side / 2.0).max(0.5));
        // The circle through the corners would be this large.
        let circle = half[0].hypot(half[1]) * std::f32::consts::FRAC_1_SQRT_2;
        let shape = half.map(|side| side + (circle - side) * round.max(0.0));
        let corner = distance(half, shape, exponent);

        let size = (between(GRAIN_SIZE, grain.size) * place.photo).max(1.0);
        // Smaller pictures show the average of several grains, which is weaker.
        let cell = size.max(place.step[0].min(place.step[1]));
        Self {
            stops: strength * if strength < 0.0 { DARKEST } else { BRIGHTEST },
            start: edge - width,
            end: edge + width,
            exponent,
            axes: shape.map(|axis| axis * corner),
            center: half,
            grain: GRAIN_STRENGTH * grain.amount.max(0.0) / 100.0 * size / cell,
            cell,
            roughness: 1.2 * grain.roughness / 100.0,
        }
    }

    /// Change linear light at a position in the crop.
    pub fn apply(&self, light: Rgb, position: [f32; 2]) -> Rgb {
        let mut light = light;
        if self.stops != 0.0 {
            let offset = [0, 1].map(|axis| position[axis] - self.center[axis]);
            let distance = distance(offset, self.axes, self.exponent);
            let part = ((distance - self.start) / (self.end - self.start)).clamp(0.0, 1.0);
            let gain = (self.stops * part * part * (3.0 - 2.0 * part)).exp2();
            light = light.map(|value| value * gain);
        }
        if self.grain > 0.0 {
            let color = multiply(&WIDE_FROM_SRGB, light).map(encode);
            let brightness = wide_luminance(color).clamp(0.0, 1.0);
            // Strongest in middle tones. Black and white stay clean.
            let change =
                self.grain * 4.0 * brightness * (1.0 - brightness) * self.noise_at(position);
            let color = color.map(|value| decode((value + change).max(0.0)));
            light = multiply(&SRGB_FROM_WIDE, color);
        }
        light
    }

    /// Two turned layers hide the grid of each other. A third one has larger grain.
    fn noise_at(&self, [x, y]: [f32; 2]) -> f32 {
        let (x, y) = (x / self.cell, y / self.cell);
        let fine = noise([x, y], 1) + noise([0.8 * x - 0.6 * y, 0.6 * x + 0.8 * y], 2);
        let coarse = noise([0.21 * x - 0.28 * y, 0.28 * x + 0.21 * y], 3);
        let rough = self.roughness;
        (fine * std::f32::consts::FRAC_1_SQRT_2 + rough * coarse) / (1.0 + rough * rough).sqrt()
    }
}

fn distance(offset: [f32; 2], axes: [f32; 2], exponent: f32) -> f32 {
    let [x, y] = [0, 1].map(|axis| {
        // The shader cannot calculate powers of 0.
        (offset[axis] / axes[axis]).abs().max(1e-6).powf(exponent)
    });
    (x + y).powf(1.0 / exponent)
}

/// Random values at whole positions, from -1 to 1, with smooth transitions.
fn noise([x, y]: [f32; 2], seed: u32) -> f32 {
    let (column, row) = (x.floor() as i32, y.floor() as i32);
    let smooth = |t: f32| t * t * (3.0 - 2.0 * t);
    let (right, down) = (smooth(x - x.floor()), smooth(y - y.floor()));
    let mix = |a: f32, b: f32, part: f32| a + (b - a) * part;
    let in_row = |row: i32| {
        mix(
            random(column, row, seed),
            random(column + 1, row, seed),
            right,
        )
    };
    mix(in_row(row), in_row(row + 1), down)
}

/// The sum of two random numbers, so that values close to 0 are more frequent.
fn random(x: i32, y: i32, seed: u32) -> f32 {
    let mut bits = (x as u32).wrapping_mul(0x9E37_79B1)
        ^ (y as u32).wrapping_mul(0x85EB_CA77)
        ^ seed.wrapping_mul(0xC2B2_AE3D);
    bits = (bits ^ (bits >> 15)).wrapping_mul(0x2C1B_3C6D);
    bits = (bits ^ (bits >> 12)).wrapping_mul(0x297A_2D39);
    bits ^= bits >> 15;
    ((bits & 0xFFFF) + (bits >> 16)) as f32 / 65535.0 - 1.0
}

#[cfg(test)]
mod tests {
    use super::*;

    const CROP: [f32; 2] = [600.0, 400.0];

    fn place(step: f32) -> Place {
        Place {
            origin: [0.0; 2],
            step: [step; 2],
            crop: CROP,
            photo: 6000.0,
        }
    }

    fn vignette(change: impl FnOnce(&mut Vignette)) -> impl Fn([f32; 2]) -> f32 {
        let mut adjustments = Adjustments::default();
        adjustments.vignette.amount = -50.0;
        change(&mut adjustments.vignette);
        let effects = Effects::new(&adjustments).unwrap().at(&place(1.0));
        move |position| effects.apply([1.0; 3], position)[0]
    }

    #[test]
    fn test_vignette_darkens_corners() {
        let light = vignette(|_| ());
        assert_eq!(light([300.0, 200.0]), 1.0);
        assert!((light([0.0, 0.0]) - (-2.5_f32).exp2()).abs() < 1e-3);
        assert!((light([600.0, 0.0]) - light([0.0, 400.0])).abs() < 1e-5);
        let brighter = vignette(|v| v.amount = 100.0);
        assert!((brighter([0.0, 0.0]) - 4.0).abs() < 1e-3);
        // Farther away.
        assert!(vignette(|v| v.midpoint = 90.0)([100.0, 80.0]) > light([100.0, 80.0]));
    }

    #[test]
    fn test_shape_of_the_vignette() {
        // The middles of the sides, which are at different distances from the center.
        let (side, top) = ([0.0, 200.0], [300.0, 0.0]);
        let fitted = vignette(|_| ());
        assert!((fitted(side) - fitted(top)).abs() < 1e-5);
        let circle = vignette(|v| v.roundness = 100.0);
        assert!(circle(side) < circle(top));
        // A rectangle is as strong there as in the corners.
        let rectangle = vignette(|v| v.roundness = -100.0);
        assert!(rectangle(side) < fitted(side));
        assert!((rectangle([0.0, 0.0]) - fitted([0.0, 0.0])).abs() < 1e-3);
    }

    /// Average and standard deviation of the encoded brightness of grey.
    fn grain(grey: f32, step: f32, change: impl FnOnce(&mut Grain)) -> [f32; 2] {
        let mut adjustments = Adjustments::default();
        adjustments.grain.amount = 100.0;
        change(&mut adjustments.grain);
        let place = place(step);
        let effects = Effects::new(&adjustments).unwrap().at(&place);
        let values: Vec<f32> = (0..40_000)
            .map(|i| {
                let position = place.position(i % 200, i / 200);
                encode(effects.apply([decode(grey); 3], position)[0])
            })
            .collect();
        let average = values.iter().sum::<f32>() / values.len() as f32;
        let squares = values.iter().map(|value| (value - average).powi(2));
        [average, (squares.sum::<f32>() / values.len() as f32).sqrt()]
    }

    #[test]
    fn test_grain() {
        let [average, spread] = grain(0.5, 1.0, |_| ());
        assert!((average - 0.5).abs() < 0.01, "{average}");
        assert!((0.06..0.16).contains(&spread), "{spread}");
        assert!(grain(0.5, 1.0, |grain| grain.amount = 50.0)[1] < 0.6 * spread);
        // Weaker in dark tones, and none in black and white.
        assert!(grain(0.1, 1.0, |_| ())[1] < 0.6 * spread);
        for grey in [0.0, 1.0] {
            assert!(grain(grey, 1.0, |_| ())[1] < 1e-3);
        }
        // Weaker in small previews, like in small exports.
        assert!(grain(0.5, 10.0, |_| ())[1] < 0.5 * spread);
    }
}
