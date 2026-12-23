//! Adjustments to color and tone, for the whole image or for a layer.

use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

/// Range of all values except exposure. They are neutral at 0.
pub const ADJUSTMENT_RANGE: RangeInclusive<f32> = -100.0..=100.0;

/// All adjustments, as the background has them.
///
/// They are applied in the order of the fields.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Adjustments {
    pub white_balance: WhiteBalance,
    pub light: Light,
    pub curves: ToneCurves,
    pub color: ColorStrength,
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
}

/// The adjustments of a layer: only those that were added to it.
///
/// They belong to this layer alone, and are applied in the order of the fields.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct LayerAdjustments {
    pub white_balance: Option<WhiteBalance>,
    pub light: Option<Light>,
    pub curves: Option<ToneCurves>,
    pub color: Option<ColorStrength>,
}

impl LayerAdjustments {
    /// One neutral adjustment.
    pub fn new(kind: AdjustmentKind) -> Self {
        let mut adjustments = Self::default();
        adjustments.add(kind);
        adjustments
    }

    /// Only light, with the given exposure.
    pub fn with_exposure(ev: f32) -> Self {
        Self {
            light: Some(Light::with_exposure(ev)),
            ..Self::default()
        }
    }

    pub fn contains(&self, kind: AdjustmentKind) -> bool {
        match kind {
            AdjustmentKind::WhiteBalance => self.white_balance.is_some(),
            AdjustmentKind::Light => self.light.is_some(),
            AdjustmentKind::Curves => self.curves.is_some(),
            AdjustmentKind::Color => self.color.is_some(),
        }
    }

    /// Add a neutral adjustment. Keeps the values if the layer has it already.
    pub fn add(&mut self, kind: AdjustmentKind) {
        match kind {
            AdjustmentKind::WhiteBalance => {
                self.white_balance.get_or_insert_default();
            }
            AdjustmentKind::Light => {
                self.light.get_or_insert_default();
            }
            AdjustmentKind::Curves => {
                self.curves.get_or_insert_default();
            }
            AdjustmentKind::Color => {
                self.color.get_or_insert_default();
            }
        }
    }

    pub fn remove(&mut self, kind: AdjustmentKind) {
        match kind {
            AdjustmentKind::WhiteBalance => self.white_balance = None,
            AdjustmentKind::Light => self.light = None,
            AdjustmentKind::Curves => self.curves = None,
            AdjustmentKind::Color => self.color = None,
        }
    }

    /// The effect of the layer, with neutral values for what it does not have.
    pub fn to_adjustments(&self) -> Adjustments {
        Adjustments {
            white_balance: self.white_balance.unwrap_or_default(),
            light: self.light.unwrap_or_default(),
            curves: self.curves.clone().unwrap_or_default(),
            color: self.color.unwrap_or_default(),
        }
    }
}

/// A group of settings that can be added to a layer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AdjustmentKind {
    WhiteBalance,
    Light,
    Curves,
    Color,
}

impl AdjustmentKind {
    /// In the order in which they are applied.
    pub const ALL: [Self; 4] = [Self::WhiteBalance, Self::Light, Self::Curves, Self::Color];

    pub fn name(self) -> &'static str {
        match self {
            Self::WhiteBalance => "White Balance",
            Self::Light => "Light",
            Self::Curves => "Curves",
            Self::Color => "Color",
        }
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
}

/// How strong colors are.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct ColorStrength {
    /// Saturation, with more effect on muted colors.
    pub vibrance: f32,
    pub saturation: f32,
}

/// Curves for all channels together, applied first, and for each channel.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ToneCurves {
    pub rgb: ToneCurve,
    pub red: ToneCurve,
    pub green: ToneCurve,
    pub blue: ToneCurve,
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
}

impl Default for ToneCurve {
    /// A straight line, which changes nothing.
    fn default() -> Self {
        Self {
            points: vec![[0.0, 0.0], [1.0, 1.0]],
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
        self.points.iter().all(|[before, after]| before == after)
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

    /// The curve at `count` evenly spaced values from 0 to 1.
    ///
    /// Uses monotone cubic interpolation (Fritsch and Butland), which never goes
    /// beyond the points, so that a rising curve cannot fall in between.
    pub fn samples(&self, count: usize) -> Vec<f32> {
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
    fn test_layer_has_only_what_was_added() {
        let mut layer = LayerAdjustments::new(AdjustmentKind::Curves);
        for kind in AdjustmentKind::ALL {
            assert_eq!(layer.contains(kind), kind == AdjustmentKind::Curves);
        }
        assert_eq!(layer.to_adjustments(), Adjustments::default());

        layer.light = Some(Light::with_exposure(1.0));
        layer.add(AdjustmentKind::Light); // keeps the value
        assert_eq!(layer.to_adjustments(), Adjustments::with_exposure(1.0));

        layer.remove(AdjustmentKind::Curves);
        assert_eq!(layer, LayerAdjustments::with_exposure(1.0));
    }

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
}
