//! What the pressure of a pen does to brush strokes.

use serde::{Deserialize, Serialize};

/// What pressing harder changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum PressureUse {
    Nothing,
    Size,
    #[default]
    Strength,
    Both,
}

impl PressureUse {
    pub const ALL: [Self; 4] = [Self::Nothing, Self::Size, Self::Strength, Self::Both];

    pub fn name(self) -> &'static str {
        match self {
            Self::Nothing => "Nothing",
            Self::Size => "Size",
            Self::Strength => "Strength",
            Self::Both => "Size and strength",
        }
    }

    /// Stable, language-neutral identity for the app to map to a display
    /// message at its boundary. This is not a translation; the app owns the
    /// localized text. [`Self::name`] remains the legacy English value.
    pub fn key(self) -> &'static str {
        match self {
            Self::Nothing => "nothing",
            Self::Size => "size",
            Self::Strength => "strength",
            Self::Both => "both",
        }
    }

    pub fn changes_size(self) -> bool {
        matches!(self, Self::Size | Self::Both)
    }

    pub fn changes_strength(self) -> bool {
        matches!(self, Self::Strength | Self::Both)
    }
}

/// How a pen paints. Finished strokes keep the settings that they were painted with.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PenSettings {
    pub pressure: PressureUse,
    /// From -1.0, where light pressure is enough, to 1.0, where the user has to press hard.
    pub firmness: f32,
    /// Part of the size without pressure, from 0.0 to 1.0.
    pub smallest_size: f32,
    /// Part of the strength without pressure, from 0.0 to 1.0.
    pub smallest_strength: f32,
    /// How much a shaking hand is smoothed, from 0.0 to 1.0.
    pub smoothing: f32,
}

impl Default for PenSettings {
    fn default() -> Self {
        Self {
            pressure: PressureUse::default(),
            firmness: 0.0,
            smallest_size: 0.2,
            smallest_strength: 0.0,
            smoothing: 0.2,
        }
    }
}

/// Parts of the size and the strength of the brush at one point, from 0.0 to 1.0. `None` if
/// pressure does not change them.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PenFactors {
    pub size: Option<f32>,
    pub strength: Option<f32>,
}

impl PenSettings {
    /// What a pressure from 0.0 to 1.0 does to the brush.
    pub fn factors(&self, pressure: f32) -> PenFactors {
        /// Exponent of the firmest curve. The softest one has its inverse.
        const FIRMEST: f32 = 3.0;

        let exponent = FIRMEST.powf(unit_or(self.firmness.abs(), 0.0).copysign(self.firmness));
        let pressed = unit_or(pressure, 1.0).powf(exponent);
        let from = |smallest: f32| {
            let smallest = unit_or(smallest, 0.0);
            (smallest + (1.0 - smallest) * pressed).clamp(0.0, 1.0)
        };
        let uses = self.pressure;
        PenFactors {
            size: uses.changes_size().then(|| from(self.smallest_size)),
            strength: uses
                .changes_strength()
                .then(|| from(self.smallest_strength)),
        }
    }

    /// The next point of a smooth line that follows the pen.
    pub fn smooth(&self, last: [f32; 2], pen: [f32; 2]) -> [f32; 2] {
        /// Part of the way to the pen that is left out at most.
        const MOST: f32 = 0.9;

        let part = 1.0 - unit_or(self.smoothing, 0.0) * MOST;
        [0, 1].map(|axis| last[axis] + (pen[axis] - last[axis]) * part)
    }
}

/// Settings come from files that users can edit.
fn unit_or(value: f32, other: f32) -> f32 {
    if value.is_finite() {
        value.clamp(0.0, 1.0)
    } else {
        other
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_factors() {
        let mut settings = PenSettings {
            pressure: PressureUse::Both,
            ..PenSettings::default()
        };
        let at = |settings: &PenSettings, pressure| {
            let factors = settings.factors(pressure);
            (factors.size.unwrap(), factors.strength.unwrap())
        };
        assert_eq!(at(&settings, 0.0), (0.2, 0.0));
        assert_eq!(at(&settings, 0.5), (0.6, 0.5));
        assert_eq!(at(&settings, 1.0), (1.0, 1.0));

        settings.firmness = 1.0;
        assert!(at(&settings, 0.5).1 < 0.2);
        settings.firmness = -1.0;
        assert!(at(&settings, 0.5).1 > 0.75);
        assert_eq!(at(&settings, 0.0).1, 0.0);
        assert_eq!(at(&settings, 1.0).1, 1.0);

        settings.pressure = PressureUse::Nothing;
        assert_eq!(settings.factors(0.5), PenFactors::default());
    }

    #[test]
    fn test_broken_settings_give_usable_factors() {
        for value in [f32::NAN, f32::INFINITY, -7.0, 9.0] {
            let settings = PenSettings {
                pressure: PressureUse::Both,
                firmness: value,
                smallest_size: value,
                smallest_strength: value,
                smoothing: value,
            };
            for pressure in [0.0, 0.5, 1.0, value] {
                let factors = settings.factors(pressure);
                assert!((0.0..=1.0).contains(&factors.size.unwrap()));
                assert!((0.0..=1.0).contains(&factors.strength.unwrap()));
            }
            assert!(settings.smooth([0.0; 2], [1.0; 2])[0] > 0.0);
        }
    }

    #[test]
    fn test_smoothing_follows_the_pen() {
        let smooth = |smoothing| {
            let settings = PenSettings {
                smoothing,
                ..PenSettings::default()
            };
            settings.smooth([0.0, 1.0], [1.0, 0.0])
        };
        assert_eq!(smooth(0.0), [1.0, 0.0]);
        let [x, y] = smooth(1.0);
        assert!((x - 0.1).abs() < 1e-6 && (y - 0.9).abs() < 1e-6);
    }
}
