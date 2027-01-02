//! Adjustments to color and tone, for the whole image or for a layer.

use std::ops::RangeInclusive;

use crate::color_grade::{BlackWhite, ColorGrading, ColorMixer};
use crate::effects::{Grain, Vignette};
use serde::{Deserialize, Serialize};

/// Range of most values. They are neutral at 0.
pub const ADJUSTMENT_RANGE: RangeInclusive<f32> = -100.0..=100.0;

/// All adjustments. The background and every layer have their own.
///
/// They are applied in the order of the fields.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Adjustments {
    pub noise_reduction: NoiseReduction,
    /// Like others with a default, missing in presets that were saved before it existed.
    #[serde(default)]
    pub skin: SkinSmoothing,
    pub white_balance: WhiteBalance,
    pub light: Light,
    pub curves: ToneCurves,
    #[serde(default)]
    pub mixer: ColorMixer,
    #[serde(default)]
    pub black_white: BlackWhite,
    pub color: ColorStrength,
    #[serde(default)]
    pub grading: ColorGrading,
    pub sharpening: Sharpening,
    #[serde(default)]
    pub vignette: Vignette,
    #[serde(default)]
    pub grain: Grain,
}

impl Adjustments {
    /// Change only the exposure.
    pub fn with_exposure(ev: f32) -> Self {
        Self {
            light: Light::with_exposure(ev),
            ..Self::default()
        }
    }

    /// Whether everything except exposure is neutral.
    pub fn is_only_exposure(&self) -> bool {
        *self == Self::with_exposure(self.light.exposure)
    }

    /// Which categories have non-neutral values.
    pub fn non_neutral_categories(&self) -> Vec<AdjustmentKind> {
        AdjustmentKind::ALL
            .into_iter()
            .filter(|kind| !self.category_is_neutral(*kind))
            .collect()
    }

    /// Whether one category is at its neutral (default) value.
    pub fn category_is_neutral(&self, kind: AdjustmentKind) -> bool {
        match kind {
            AdjustmentKind::NoiseReduction => self.noise_reduction.is_neutral(),
            AdjustmentKind::Skin => self.skin.is_neutral(),
            AdjustmentKind::WhiteBalance => self.white_balance.is_neutral(),
            AdjustmentKind::Light => self.light.is_neutral(),
            AdjustmentKind::Curves => self.curves.is_neutral(),
            AdjustmentKind::Mixer => self.mixer.is_neutral(),
            AdjustmentKind::BlackWhite => self.black_white.is_neutral(),
            AdjustmentKind::Color => self.color.is_neutral(),
            AdjustmentKind::Grading => self.grading.is_neutral(),
            AdjustmentKind::Sharpening => self.sharpening.is_neutral(),
            AdjustmentKind::Vignette => self.vignette.is_neutral(),
            AdjustmentKind::Grain => self.grain.is_neutral(),
        }
    }

    /// A copy containing only the given categories. Other categories are
    /// at their default (neutral) values.
    pub fn selective_copy(&self, categories: &[AdjustmentKind]) -> Self {
        let mut result = Self::default();
        result.apply_selective(self, categories);
        result
    }

    /// Overwrite only the given categories from `source`. Categories not
    /// in the list are left unchanged.
    pub fn apply_selective(&mut self, source: &Self, categories: &[AdjustmentKind]) {
        for kind in categories {
            match kind {
                AdjustmentKind::NoiseReduction => {
                    self.noise_reduction = source.noise_reduction;
                }
                AdjustmentKind::Skin => self.skin = source.skin,
                AdjustmentKind::WhiteBalance => self.white_balance = source.white_balance,
                AdjustmentKind::Light => self.light = source.light,
                AdjustmentKind::Curves => self.curves = source.curves.clone(),
                AdjustmentKind::Mixer => self.mixer = source.mixer,
                AdjustmentKind::BlackWhite => self.black_white = source.black_white,
                AdjustmentKind::Color => self.color = source.color,
                AdjustmentKind::Grading => self.grading = source.grading,
                AdjustmentKind::Sharpening => self.sharpening = source.sharpening,
                AdjustmentKind::Vignette => self.vignette = source.vignette,
                AdjustmentKind::Grain => self.grain = source.grain,
            }
        }
    }
}

/// A group of settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AdjustmentKind {
    NoiseReduction,
    Skin,
    WhiteBalance,
    Light,
    Curves,
    Mixer,
    BlackWhite,
    Color,
    Grading,
    Sharpening,
    Vignette,
    Grain,
}

impl AdjustmentKind {
    /// In the order in which they are applied.
    pub const ALL: [Self; 12] = [
        Self::NoiseReduction,
        Self::Skin,
        Self::WhiteBalance,
        Self::Light,
        Self::Curves,
        Self::Mixer,
        Self::BlackWhite,
        Self::Color,
        Self::Grading,
        Self::Sharpening,
        Self::Vignette,
        Self::Grain,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::NoiseReduction => "Noise reduction",
            Self::Skin => "Skin",
            Self::WhiteBalance => "White balance",
            Self::Light => "Light",
            Self::Curves => "Curves",
            Self::Mixer => "Color mixer",
            Self::BlackWhite => "Black & white",
            Self::Color => "Color",
            Self::Grading => "Color grading",
            Self::Sharpening => "Sharpening",
            Self::Vignette => "Vignette",
            Self::Grain => "Grain",
        }
    }
}

/// Range of settings that cannot be negative.
pub const STRENGTH_RANGE: RangeInclusive<f32> = 0.0..=100.0;

/// Removes noise. See [`STRENGTH_RANGE`] for all values.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct NoiseReduction {
    /// How strong differences in brightness can be and still count as noise.
    pub luminance: f32,
    /// How carefully structures are kept that are hardly stronger than noise.
    pub detail: f32,
    /// How strong differences in color can be and still count as noise.
    pub color: f32,
}

impl Default for NoiseReduction {
    fn default() -> Self {
        Self {
            luminance: 0.0,
            detail: 50.0,
            color: 0.0,
        }
    }
}

impl NoiseReduction {
    /// Whether this changes nothing.
    pub fn is_neutral(&self) -> bool {
        self.luminance <= 0.0 && self.color <= 0.0
    }
}

/// Makes skin more even, but keeps its pores and the shape of the face. For the area of a layer
/// that selects skin.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SkinSmoothing {
    /// How strong differences in brightness can be and still become weaker. See
    /// [`STRENGTH_RANGE`].
    pub amount: f32,
    /// The same for differences in color, such as red spots. See [`STRENGTH_RANGE`].
    pub color: f32,
    /// How much of the finest structure stays, such as pores. See [`STRENGTH_RANGE`].
    pub texture: f32,
    /// Size of the largest structures that become weaker, in photo pixels. Larger ones are the
    /// shape of the face. See [`SIZE_RANGE`](Self::SIZE_RANGE).
    pub size: f32,
}

impl Default for SkinSmoothing {
    fn default() -> Self {
        Self {
            amount: 0.0,
            color: 0.0,
            texture: 60.0,
            size: 24.0,
        }
    }
}

impl SkinSmoothing {
    pub const SIZE_RANGE: RangeInclusive<f32> = 4.0..=64.0;

    /// Whether this changes nothing.
    pub fn is_neutral(&self) -> bool {
        self.amount <= 0.0 && self.color <= 0.0
    }
}

/// Makes edges steeper.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Sharpening {
    /// See [`STRENGTH_RANGE`].
    pub amount: f32,
    /// Size of the details in photo pixels. See [`RADIUS_RANGE`](Self::RADIUS_RANGE).
    pub radius: f32,
    /// Leaves out areas with less contrast. See [`STRENGTH_RANGE`].
    pub threshold: f32,
    /// Details that a neural network finds in a photo that is too soft. Does not depend on the other values.
    pub ai: Option<AiSharpening>,
}

/// Sharpening by a neural network (ADR-073). The result is not stored, because the same network always
/// finds the same.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct AiSharpening {
    /// How much of the blur disappears. See [`STRENGTH_RANGE`].
    pub amount: f32,
    /// Which network does it. Photos keep theirs when the app gets a better one. Assistants can leave it out for the
    /// latest one, and saved edits always have it.
    #[serde(default = "AiSharpening::latest_network")]
    pub network: u32,
    /// Whether the other sharpening was turned off for it, and comes back without it.
    #[serde(default)]
    pub replaces_start: bool,
}

impl AiSharpening {
    pub const DEFAULT_AMOUNT: f32 = 100.0;
    /// The latest network.
    pub const NETWORK: u32 = 1;

    fn latest_network() -> u32 {
        Self::NETWORK
    }
}

impl Default for AiSharpening {
    fn default() -> Self {
        Self {
            amount: Self::DEFAULT_AMOUNT,
            network: Self::NETWORK,
            replaces_start: false,
        }
    }
}

impl Default for Sharpening {
    fn default() -> Self {
        Self {
            amount: 0.0,
            radius: 1.0,
            threshold: 20.0,
            ai: None,
        }
    }
}

impl Sharpening {
    pub const RADIUS_RANGE: RangeInclusive<f32> = 0.5..=3.0;

    /// Whether this changes nothing.
    pub fn is_neutral(&self) -> bool {
        self.amount <= 0.0 && self.used_ai().is_none()
    }

    /// Turn the network on or off, or change its amount.
    ///
    /// The other sharpening would make hard edges of what it finds, so that is turned off if it is as at the `start` of the
    /// photo, and comes back later.
    pub fn set_ai(&mut self, ai: Option<AiSharpening>, start: &Self) {
        let replaces_start = match self.ai {
            Some(old) => old.replaces_start,
            None => *self == *start && start.amount > 0.0,
        };
        if self.ai.is_none() && ai.is_some() && replaces_start {
            self.amount = 0.0;
        } else if ai.is_none() && replaces_start && self.amount <= 0.0 {
            self.amount = start.amount;
        }
        self.ai = ai.map(|ai| AiSharpening {
            amount: ai
                .amount
                .clamp(*STRENGTH_RANGE.start(), *STRENGTH_RANGE.end()),
            replaces_start,
            ..ai
        });
    }

    /// What the network does, if it has an effect.
    pub fn used_ai(&self) -> Option<AiSharpening> {
        self.ai.filter(|ai| ai.amount > 0.0)
    }
}

/// Color of the light, relative to the photo as it was taken.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct WhiteBalance {
    /// From cooler (negative) to warmer.
    pub temperature: f32,
    /// From greener (negative) to more magenta.
    pub tint: f32,
}

impl WhiteBalance {
    /// Reference color temperature in Kelvin, where `temperature` is zero.
    /// Approximately daylight.
    pub const REFERENCE_KELVIN: f32 = 5500.0;

    /// How many temperature units make the color temperature twice as high.
    /// At +50 the light is one stop cooler (twice the Kelvin), at -50 one
    /// stop warmer (half the Kelvin).
    const KELVIN_STOPS: f32 = 50.0;

    /// Common lighting presets: name, Kelvin, and tint correction.
    /// tint is 0 for most; fluorescent often has a green cast to correct.
    pub const PRESETS: [(&'static str, f32, f32); 6] = [
        ("Daylight", 5500.0, 0.0),
        ("Cloudy", 6500.0, 0.0),
        ("Shade", 7500.0, 0.0),
        ("Tungsten", 3200.0, 0.0),
        ("Fluorescent", 4000.0, 10.0),
        ("Flash", 5500.0, 0.0),
    ];

    /// Whether this changes nothing.
    pub fn is_neutral(&self) -> bool {
        self.temperature == 0.0 && self.tint == 0.0
    }

    /// The approximate color temperature in Kelvin.
    ///
    /// The mapping is logarithmic: each `KELVIN_STOPS` units of temperature
    /// doubles the Kelvin value. `temperature` 0 is [`REFERENCE_KELVIN`].
    pub fn kelvin(&self) -> f32 {
        Self::REFERENCE_KELVIN * 2f32.powf(self.temperature / Self::KELVIN_STOPS)
    }

    /// Set the temperature from a Kelvin value. Clamped to the adjustment range.
    pub fn set_kelvin(&mut self, kelvin: f32) {
        let kelvin = kelvin.max(1000.0);
        self.temperature = (Self::KELVIN_STOPS * (kelvin / Self::REFERENCE_KELVIN).log2())
            .clamp(*ADJUSTMENT_RANGE.start(), *ADJUSTMENT_RANGE.end());
    }

    /// Apply a named preset by index into [`PRESETS`](Self::PRESETS).
    pub fn apply_preset(&mut self, index: usize) {
        if let Some((_, kelvin, tint)) = Self::PRESETS.get(index) {
            self.set_kelvin(*kelvin);
            self.tint = *tint;
        }
    }
}

/// Brightness of the different tones, applied in the order of the fields.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct Light {
    /// Exposure in EV (stops). See [`EXPOSURE_RANGE`](Self::EXPOSURE_RANGE).
    pub exposure: f32,
    /// Changes the middle tones, but not black and white.
    pub brightness: f32,
    pub contrast: f32,
    pub shadows: f32,
    pub highlights: f32,
    /// Moves the white point.
    pub whites: f32,
    /// Moves the black point.
    pub blacks: f32,
}

impl Light {
    /// Exposure range offered to users, in EV.
    pub const EXPOSURE_RANGE: RangeInclusive<f32> = -4.0..=4.0;

    pub fn with_exposure(ev: f32) -> Self {
        Self {
            exposure: ev,
            ..Self::default()
        }
    }

    /// Whether this changes nothing.
    pub fn is_neutral(&self) -> bool {
        *self == Self::default()
    }
}

/// How strong colors are.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct ColorStrength {
    /// Saturation, with more effect on muted colors.
    pub vibrance: f32,
    pub saturation: f32,
}

impl ColorStrength {
    /// Whether this changes nothing.
    pub fn is_neutral(&self) -> bool {
        self.vibrance == 0.0 && self.saturation == 0.0
    }
}

/// Curves for all channels together, applied first, and for each channel.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ToneCurves {
    pub rgb: ToneCurve,
    pub red: ToneCurve,
    pub green: ToneCurve,
    pub blue: ToneCurve,
}

impl ToneCurves {
    /// Whether all curves are neutral.
    pub fn is_neutral(&self) -> bool {
        self.rgb.is_neutral()
            && self.red.is_neutral()
            && self.green.is_neutral()
            && self.blue.is_neutral()
    }
}

/// A smooth curve through points, from the value before to the value after.
///
/// Values are encoded like in sRGB, from 0 (black) to 1 (white). Before the first and
/// after the last point, the curve is flat. Light above white continues in the
/// direction that the curve has at white.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToneCurve {
    /// `[before, after]`, sorted by the first value. At least two.
    points: Vec<[f32; 2]>,
    /// Bends the curve through the points.
    #[serde(default)]
    pub regions: ToneRegions,
}

/// Brighter or darker parts of a [`ToneCurve`], without points. See [`ADJUSTMENT_RANGE`].
///
/// Each one bends a range of tones and leaves black, white, and light above white as they are.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct ToneRegions {
    pub highlights: f32,
    pub lights: f32,
    pub darks: f32,
    pub shadows: f32,
}

impl ToneRegions {
    /// Change of the tone in the middle of a region at 100. Every step below rises everywhere,
    /// because this times π/2 is less than the narrowest side of a region, which is 0.2.
    const STRENGTH: f32 = 0.1;
    /// Steps of [`before`](Self::before), enough for the precision of the result.
    const SEARCH_STEPS: usize = 24;

    /// Whether this changes nothing.
    pub fn is_neutral(&self) -> bool {
        *self == Self::default()
    }

    /// Bend a value from 0 to 1. Brighter values stay brighter with all settings, because the
    /// regions are applied one after the other and each of them keeps the order.
    pub fn apply(&self, value: f32) -> f32 {
        // Where each region starts, is strongest, and ends.
        [
            (self.shadows, [0.0, 0.2, 0.5]),
            (self.darks, [0.1, 0.4, 0.75]),
            (self.lights, [0.25, 0.6, 0.9]),
            (self.highlights, [0.5, 0.8, 1.0]),
        ]
        .into_iter()
        .fold(value, |x, (amount, [start, middle, end])| {
            if amount == 0.0 || x <= start || x >= end {
                return x;
            }
            let side = if x < middle { start } else { end };
            let along = (x - side) / (middle - side);
            // Flat at both ends and in the middle, so that the curve has no corners.
            let share = 0.5 - 0.5 * (std::f32::consts::PI * along).cos();
            x + Self::STRENGTH * amount / 100.0 * share
        })
    }

    /// The value from 0 to 1 that [`apply`](Self::apply) turns into this one.
    pub fn before(&self, value: f32) -> f32 {
        if self.is_neutral() || value <= 0.0 || value >= 1.0 {
            return value;
        }
        let (mut low, mut high) = (0.0, 1.0);
        for _ in 0..Self::SEARCH_STEPS {
            let middle = 0.5 * (low + high);
            if self.apply(middle) < value {
                low = middle;
            } else {
                high = middle;
            }
        }
        0.5 * (low + high)
    }
}

impl Default for ToneCurve {
    /// A straight line, which changes nothing.
    fn default() -> Self {
        Self {
            points: vec![[0.0, 0.0], [1.0, 1.0]],
            regions: ToneRegions::default(),
        }
    }
}

impl ToneCurve {
    /// Smallest horizontal distance between two points.
    pub const MIN_DISTANCE: f32 = 0.01;

    pub fn points(&self) -> &[[f32; 2]] {
        &self.points
    }

    pub fn is_neutral(&self) -> bool {
        self.regions.is_neutral()
            && self.points.iter().all(|[before, after]| before == after)
            && self.points.first().is_some_and(|first| first[0] <= 0.0)
            && self.points.last().is_some_and(|last| last[0] >= 1.0)
    }

    /// Add a point. Returns its index, or `None` if it is too close to another one.
    pub fn add(&mut self, [before, after]: [f32; 2]) -> Option<usize> {
        let index = self.points.partition_point(|point| point[0] < before);
        let is_free = self
            .points
            .iter()
            .all(|point| (point[0] - before).abs() >= Self::MIN_DISTANCE);
        if !is_free || !(0.0..=1.0).contains(&before) {
            return None;
        }
        self.points.insert(index, [before, after.clamp(0.0, 1.0)]);
        Some(index)
    }

    /// Move a point. It cannot pass its neighbors.
    pub fn move_point(&mut self, index: usize, [before, after]: [f32; 2]) {
        let neighbor = |index: Option<usize>| Some(self.points.get(index?)?[0]);
        let low = neighbor(index.checked_sub(1)).map_or(0.0, |x| x + Self::MIN_DISTANCE);
        let high = neighbor(Some(index + 1)).map_or(1.0, |x| x - Self::MIN_DISTANCE);
        if let Some(point) = self.points.get_mut(index) {
            // Not `clamp`, which panics if rounding makes `low` larger.
            *point = [before.min(high).max(low), after.clamp(0.0, 1.0)];
        }
    }

    /// Whether a point can be removed. The first and the last one cannot.
    pub fn can_remove(&self, index: usize) -> bool {
        index > 0 && index + 1 < self.points.len()
    }

    pub fn remove(&mut self, index: usize) {
        if self.can_remove(index) {
            self.points.remove(index);
        }
    }

    /// The curve at `count` evenly spaced values from 0 to 1, with its regions.
    pub fn samples(&self, count: usize) -> Vec<f32> {
        let mut samples = self.point_samples(count);
        for value in &mut samples {
            *value = self.regions.apply(*value);
        }
        samples
    }

    /// The curve through the points only.
    ///
    /// Uses monotone cubic interpolation (Fritsch and Butland), which never goes
    /// beyond the points, so that a rising curve cannot fall in between.
    fn point_samples(&self, count: usize) -> Vec<f32> {
        let points = &self.points;
        let steps: Vec<f32> = points
            .windows(2)
            .map(|pair| (pair[1][1] - pair[0][1]) / (pair[1][0] - pair[0][0]).max(1e-6))
            .collect();
        let slope_at = |index: usize| {
            let left = index.checked_sub(1).and_then(|index| steps.get(index));
            match (left, steps.get(index)) {
                (Some(left), Some(right)) if left * right > 0.0 => {
                    2.0 * left * right / (left + right)
                }
                (Some(_), Some(_)) | (None, None) => 0.0,
                (Some(only), None) | (None, Some(only)) => *only,
            }
        };
        let slopes: Vec<f32> = (0..points.len()).map(slope_at).collect();

        let last = count.saturating_sub(1).max(1) as f32;
        (0..count)
            .map(|step| {
                let x = step as f32 / last;
                let right = points.partition_point(|point| point[0] <= x);
                let (Some(start), Some(end)) = (
                    right.checked_sub(1).and_then(|left| points.get(left)),
                    points.get(right),
                ) else {
                    let nearest = points.get(right).or(points.last());
                    return nearest.map_or(x, |point| point[1]);
                };
                let width = end[0] - start[0];
                let t = (x - start[0]) / width;
                let u = 1.0 - t;
                let (from, to) = (slopes[right - 1] * width, slopes[right] * width);
                start[1] * (1.0 + 2.0 * t) * u * u
                    + from * t * u * u
                    + end[1] * t * t * (3.0 - 2.0 * t)
                    - to * t * t * u
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_curve_is_straight() {
        let mut curve = ToneCurve::default();
        assert!(curve.is_neutral());
        assert_eq!(curve.samples(5), [0.0, 0.25, 0.5, 0.75, 1.0]);

        curve.add([0.3, 0.3]).unwrap();
        assert!(curve.is_neutral());
        for (index, value) in curve.samples(101).into_iter().enumerate() {
            assert!((value - index as f32 / 100.0).abs() < 1e-5);
        }
    }

    #[test]
    fn test_curve_passes_points_without_overshoot() {
        let mut curve = ToneCurve::default();
        curve.add([0.25, 0.1]).unwrap();
        curve.add([0.5, 0.9]).unwrap();
        curve.add([0.75, 0.9]).unwrap();
        assert!(!curve.is_neutral());

        let samples = curve.samples(401);
        assert!((samples[100] - 0.1).abs() < 1e-5);
        assert!((samples[200] - 0.9).abs() < 1e-5);
        assert!(samples.is_sorted_by(|a, b| *b >= *a - 1e-6));
    }

    #[test]
    fn test_curve_is_flat_outside_its_points() {
        let mut curve = ToneCurve::default();
        curve.move_point(0, [0.25, 0.1]);
        curve.move_point(1, [0.75, 0.8]);
        assert_eq!(curve.samples(9)[..3], [0.1; 3]);
        assert_eq!(curve.samples(9)[7..], [0.8; 2]);
        // Straight, but not from black to white.
        curve.move_point(0, [0.25, 0.25]);
        curve.move_point(1, [0.75, 0.75]);
        assert!(!curve.is_neutral());
    }

    #[test]
    fn test_each_region_bends_its_tones() {
        type Region = fn(&mut ToneRegions) -> &mut f32;
        let cases: [(Region, [f32; 3]); 4] = [
            (|r| &mut r.shadows, [0.0, 0.2, 0.5]),
            (|r| &mut r.darks, [0.1, 0.4, 0.75]),
            (|r| &mut r.lights, [0.25, 0.6, 0.9]),
            (|r| &mut r.highlights, [0.5, 0.8, 1.0]),
        ];
        for (region, [start, middle, end]) in cases {
            for amount in [-100.0, 100.0] {
                let mut curve = ToneCurve::default();
                *region(&mut curve.regions) = amount;
                assert!(!curve.is_neutral());
                let samples = curve.samples(101);
                for (index, after) in samples.into_iter().enumerate() {
                    let before = index as f32 / 100.0;
                    let change = (after - before) * amount.signum();
                    if before <= start || before >= end {
                        assert!(change.abs() < 1e-6, "{before} became {after}");
                    } else {
                        assert!(change > 0.0, "{before} became {after}");
                    }
                }
                let strongest = curve.regions.apply(middle) - middle;
                assert!((strongest - amount / 1000.0).abs() < 1e-5);
            }
        }
    }

    #[test]
    fn test_regions_never_swap_tones() {
        let extremes = [-100.0, 0.0, 100.0];
        for case in 0..3_usize.pow(4) {
            let value = |digit| extremes[case / 3_usize.pow(digit) % 3];
            let curve = ToneCurve {
                regions: ToneRegions {
                    highlights: value(0),
                    lights: value(1),
                    darks: value(2),
                    shadows: value(3),
                },
                ..Default::default()
            };
            let samples = curve.samples(1025);
            assert_eq!((samples[0], samples[1024]), (0.0, 1.0));
            let rises = samples.windows(2).all(|pair| pair[1] > pair[0]);
            assert!(rises, "{:?}", curve.regions);
            for after in samples {
                let again = curve.regions.apply(curve.regions.before(after));
                assert!((again - after).abs() < 1e-5, "{:?}", curve.regions);
            }
        }
    }

    #[test]
    fn test_regions_bend_the_curve_through_the_points() {
        let mut curve = ToneCurve::default();
        curve.move_point(0, [0.0, 0.2]);
        curve.regions.shadows = 100.0;
        // The darkest tone is as bright as the middle of the shadows now.
        assert!((curve.samples(11)[0] - 0.3).abs() < 1e-5);
        assert_eq!(curve.points()[0], [0.0, 0.2]);
    }

    #[test]
    fn test_points_stay_in_order() {
        let mut curve = ToneCurve::default();
        assert_eq!(curve.add([0.5, 2.0]), Some(1));
        assert_eq!(curve.add([0.505, 0.2]), None);
        curve.move_point(1, [5.0, -1.0]);
        assert_eq!(curve.points()[1], [1.0 - ToneCurve::MIN_DISTANCE, 0.0]);

        curve.remove(0);
        curve.remove(2);
        assert_eq!(curve.points().len(), 3);
        curve.remove(1);
        assert_eq!(curve, ToneCurve::default());
    }

    #[test]
    fn test_non_neutral_categories() {
        let mut adj = Adjustments::default();
        assert!(adj.non_neutral_categories().is_empty());

        adj.light.exposure = 1.0;
        adj.color.saturation = 50.0;
        let categories = adj.non_neutral_categories();
        assert_eq!(categories.len(), 2);
        assert!(categories.contains(&AdjustmentKind::Light));
        assert!(categories.contains(&AdjustmentKind::Color));
    }

    #[test]
    fn test_selective_copy() {
        let mut adj = Adjustments::default();
        adj.light.exposure = 1.5;
        adj.color.saturation = 50.0;
        adj.white_balance.temperature = 10.0;

        let copy = adj.selective_copy(&[AdjustmentKind::Light, AdjustmentKind::Color]);
        assert_eq!(copy.light.exposure, 1.5);
        assert_eq!(copy.color.saturation, 50.0);
        assert_eq!(copy.white_balance.temperature, 0.0, "not copied");
    }

    #[test]
    fn test_apply_selective() {
        let mut source = Adjustments::default();
        source.light.exposure = 2.0;
        source.color.saturation = 80.0;

        let mut target = Adjustments::default();
        target.light.exposure = -1.0;
        target.white_balance.temperature = 5.0;

        target.apply_selective(&source, &[AdjustmentKind::Light]);
        assert_eq!(target.light.exposure, 2.0, "light overwritten");
        assert_eq!(target.color.saturation, 0.0, "color untouched");
        assert_eq!(target.white_balance.temperature, 5.0, "wb untouched");
    }

    #[test]
    fn test_selective_copy_roundtrip() {
        let mut original = Adjustments::default();
        original.light.exposure = 1.0;
        original.light.contrast = 30.0;
        original.sharpening.amount = 50.0;

        let categories = original.non_neutral_categories();
        let copy = original.selective_copy(&categories);

        let mut target = Adjustments::default();
        target.apply_selective(&copy, &categories);
        assert_eq!(target.light, original.light);
        assert_eq!(target.sharpening, original.sharpening);
    }

    #[test]
    fn test_kelvin_roundtrip() {
        let mut wb = WhiteBalance::default();
        assert_eq!(wb.kelvin(), 5500.0, "neutral is reference Kelvin");

        wb.set_kelvin(5500.0);
        assert_eq!(wb.temperature, 0.0);

        wb.set_kelvin(11000.0);
        assert!((wb.temperature - 50.0).abs() < 0.01, "one stop cooler");
        assert!((wb.kelvin() - 11000.0).abs() < 1.0);

        wb.set_kelvin(2750.0);
        assert!((wb.temperature + 50.0).abs() < 0.01, "one stop warmer");
        assert!((wb.kelvin() - 2750.0).abs() < 1.0);
    }

    #[test]
    fn test_kelvin_clamped_to_adjustment_range() {
        let mut wb = WhiteBalance::default();
        wb.set_kelvin(100_000.0);
        assert_eq!(wb.temperature, 100.0, "clamped to max");
        wb.set_kelvin(100.0);
        assert_eq!(wb.temperature, -100.0, "clamped to min");
    }

    #[test]
    fn test_presets() {
        let mut wb = WhiteBalance::default();

        // Daylight is the reference — no change.
        wb.apply_preset(0);
        assert_eq!(wb.temperature, 0.0);
        assert_eq!(wb.tint, 0.0);

        // Tungsten is warmer — negative temperature (cooler correction).
        wb.apply_preset(3);
        assert!(wb.temperature < 0.0, "tungsten cools the image");
        assert!((wb.kelvin() - 3200.0).abs() < 1.0);

        // Shade is cooler — positive temperature (warmer correction).
        wb.apply_preset(2);
        assert!(wb.temperature > 0.0, "shade warms the image");
        assert!((wb.kelvin() - 7500.0).abs() < 1.0);

        // Fluorescent has a tint correction.
        wb.apply_preset(4);
        assert_eq!(wb.tint, 10.0);
    }
}
