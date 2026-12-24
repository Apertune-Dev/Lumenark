//! The brightness and contrast that a RAW photo gets for display (ADR-018).
//!
//! The light that a sensor measured looks dark and flat. Cameras and other apps apply a
//! curve for this reason. It comes after all edits, so that they work on the light of
//! the scene, and can still use what the curve would turn into white.

use std::sync::Arc;

use crate::camera_profile::CameraResponse;
use crate::color::{Matrix, Rgb};

/// Table entries for a range of 1.
const STEPS: usize = 1024;
/// Linear sRGB to linear ProPhoto RGB. The curve is applied to these larger primaries,
/// so that saturated colors are not cut off. Must match `combine.wgsl`.
pub(crate) const TO_WIDE: Matrix = [
    [0.529_312_5, 0.330_136_2, 0.140_551_3],
    [0.098_361_75, 0.873_470_1, 0.028_168_16],
    [0.016_875, 0.117_671_5, 0.865_453_5],
];

/// A curve from the light of a scene to the light of a display.
#[derive(Debug, Clone, PartialEq)]
pub struct Look {
    /// Results for values with evenly spaced square roots, because dark tones need
    /// more precision.
    pub(crate) table: Vec<f32>,
    /// For applying other camera profiles.
    pub(crate) camera: Option<Arc<CameraResponse>>,
}

impl Look {
    /// From points of the curve in linear light, sorted by their first value. `None` if
    /// there are too few.
    pub(crate) fn new(points: &[[f32; 2]]) -> Option<Self> {
        let last = points.len().checked_sub(1).filter(|last| *last > 0)?;
        let at = |value: f32| {
            let right = points.partition_point(|point| point[0] < value);
            let right = right.clamp(1, last);
            let ([x0, y0], [x1, y1]) = (points[right - 1], points[right]);
            let along = if x1 > x0 {
                (value - x0) / (x1 - x0)
            } else {
                1.0
            };
            y0 + (y1 - y0) * along.clamp(0.0, 1.0)
        };
        let table = (0..=STEPS).map(|step| at((step as f32 / STEPS as f32).powi(2)));
        Some(Self {
            table: table.collect(),
            camera: None,
        })
    }

    /// Whether the photo contains a camera profile.
    pub fn has_embedded_profile(&self) -> bool {
        let camera = self.camera.as_ref();
        camera.is_some_and(|camera| camera.has_embedded())
    }

    /// Whether imported camera profiles can be used.
    pub fn can_use_profiles(&self) -> bool {
        self.camera.is_some()
    }

    /// The same curve with less contrast. Middle tones stay as bright as they are, and with
    /// an `amount` of 1, nothing is left but what is needed for that.
    pub(crate) fn flattened(&self, amount: f32) -> Self {
        /// The light of a grey card.
        const MIDDLE: f32 = 0.18;

        let middle = self.look_up(MIDDLE).clamp(0.01, 0.99);
        let gain = middle * (1.0 - MIDDLE) / (MIDDLE * (1.0 - middle));
        let entries = (0..).zip(&self.table).map(|(step, value)| {
            let light = (step as f32 / STEPS as f32).powi(2);
            let flat = gain * light / (1.0 + (gain - 1.0) * light);
            value + (flat - value) * amount
        });
        Self {
            table: entries.collect(),
            camera: None,
        }
    }

    /// Apply to linear light. Must match `apply_look` in `combine.wgsl`.
    ///
    /// The brightest and darkest channel follow the curve, and the one between them
    /// keeps its relative position. This keeps the hue.
    pub(crate) fn apply(&self, light: Rgb) -> Rgb {
        let wide = TO_WIDE.map(|row| {
            let sum: f32 = row.iter().zip(light).map(|(factor, v)| factor * v).sum();
            sum.max(0.0)
        });
        let highest = wide[0].max(wide[1]).max(wide[2]);
        let lowest = wide[0].min(wide[1]).min(wide[2]);
        let (high, low) = (self.look_up(highest), self.look_up(lowest));
        let factor = if highest > lowest {
            (high - low) / (highest - lowest)
        } else {
            0.0
        };
        light.map(|value| low + (value - lowest) * factor)
    }

    fn look_up(&self, value: f32) -> f32 {
        let position = value.min(1.0).sqrt() * STEPS as f32;
        let index = (position as usize).min(STEPS - 1);
        let (low, high) = (self.table[index], self.table[index + 1]);
        low + (high - low) * (position - index as f32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_look() {
        let look = Look::new(&[[0.0, 0.0], [0.25, 0.5], [1.0, 1.0]]).unwrap();
        let grey = |value| look.apply([value; 3])[1];
        for (value, expected) in [
            (0.0, 0.0),
            (0.125, 0.25),
            (0.25, 0.5),
            (1.0, 1.0),
            (9.0, 1.0),
        ] {
            assert!((grey(value) - expected).abs() < 1e-3, "{value}");
        }
        // Very bright colors turn white.
        let [red, _, blue] = look.apply([4.0, 2.0, 1.2]);
        assert!((red - 1.0).abs() < 0.01 && (blue - 1.0).abs() < 0.01);

        assert_eq!(Look::new(&[[0.0, 0.0]]), None);
    }
}
