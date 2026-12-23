//! Changes to single colors, and coloring by brightness.

use serde::{Deserialize, Serialize};

/// A range of hues that the color mixer changes together.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MixerColor {
    Red,
    Orange,
    Yellow,
    Green,
    Aqua,
    Blue,
    Purple,
    Magenta,
}

impl MixerColor {
    /// In the order of their hues.
    pub const ALL: [Self; 8] = [
        Self::Red,
        Self::Orange,
        Self::Yellow,
        Self::Green,
        Self::Aqua,
        Self::Blue,
        Self::Purple,
        Self::Magenta,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Red => "Red",
            Self::Orange => "Orange",
            Self::Yellow => "Yellow",
            Self::Green => "Green",
            Self::Aqua => "Aqua",
            Self::Blue => "Blue",
            Self::Purple => "Purple",
            Self::Magenta => "Magenta",
        }
    }

    /// The colors before and after this one. The hue moves towards them.
    pub fn neighbors(self) -> [Self; 2] {
        let count = Self::ALL.len();
        let index = self as usize;
        [index + count - 1, index + 1].map(|index| Self::ALL[index % count])
    }
}

/// How one range of colors changes. See [`ADJUSTMENT_RANGE`](crate::ADJUSTMENT_RANGE).
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct ColorChange {
    /// Towards the previous (negative) or the next color.
    pub hue: f32,
    pub saturation: f32,
    pub luminance: f32,
}

/// Changes single colors, and leaves the others alone.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct ColorMixer {
    /// In the order of [`MixerColor::ALL`].
    changes: [ColorChange; 8],
}

impl ColorMixer {
    pub fn get(&self, color: MixerColor) -> ColorChange {
        self.changes[color as usize]
    }

    pub fn get_mut(&mut self, color: MixerColor) -> &mut ColorChange {
        &mut self.changes[color as usize]
    }

    /// Whether this changes nothing.
    pub fn is_neutral(&self) -> bool {
        *self == Self::default()
    }
}

/// Shows the photo without color. This replaces the color mixer.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct BlackWhite {
    pub enabled: bool,
    /// How bright each color gets, in the order of [`MixerColor::ALL`]. See
    /// [`ADJUSTMENT_RANGE`](crate::ADJUSTMENT_RANGE).
    brightness: [f32; 8],
}

impl BlackWhite {
    /// Settings that look like photos taken through a colored filter.
    pub const FILTERS: [(&'static str, [f32; 8]); 6] = [
        ("None", [0.0; 8]),
        (
            "Yellow",
            [10.0, 20.0, 25.0, 10.0, -20.0, -40.0, -30.0, -5.0],
        ),
        (
            "Orange",
            [30.0, 40.0, 25.0, -10.0, -45.0, -70.0, -45.0, 5.0],
        ),
        ("Red", [60.0, 45.0, 15.0, -35.0, -75.0, -100.0, -50.0, 30.0]),
        (
            "Green",
            [-45.0, -15.0, 20.0, 45.0, 10.0, -35.0, -50.0, -50.0],
        ),
        ("Blue", [-60.0, -55.0, -40.0, -20.0, 30.0, 60.0, 45.0, 0.0]),
    ];

    pub fn get(&self, color: MixerColor) -> f32 {
        self.brightness[color as usize]
    }

    pub fn get_mut(&mut self, color: MixerColor) -> &mut f32 {
        &mut self.brightness[color as usize]
    }

    /// Choose a filter by its index in [`FILTERS`](Self::FILTERS).
    pub fn set_filter(&mut self, index: usize) {
        if let Some((_, brightness)) = Self::FILTERS.get(index) {
            self.brightness = *brightness;
        }
    }

    /// The name of the filter with these settings, if there is one.
    pub fn filter_name(&self) -> Option<&'static str> {
        let mut filters = Self::FILTERS.iter();
        let filter = filters.find(|(_, brightness)| *brightness == self.brightness);
        filter.map(|(name, _)| *name)
    }

    /// Whether this changes nothing.
    pub fn is_neutral(&self) -> bool {
        !self.enabled
    }
}

/// Color added to a range of tones.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct ToneTint {
    /// In degrees, from 0 to 360. Red is at about 30, green at 140, and blue at 260 (Oklab).
    pub hue: f32,
    /// See [`STRENGTH_RANGE`](crate::STRENGTH_RANGE).
    pub saturation: f32,
    /// See [`ADJUSTMENT_RANGE`](crate::ADJUSTMENT_RANGE).
    pub luminance: f32,
}

impl ToneTint {
    /// Whether this changes nothing.
    pub fn is_neutral(&self) -> bool {
        self.saturation <= 0.0 && self.luminance == 0.0
    }
}

/// Adds different colors to dark, medium, and bright tones.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ColorGrading {
    pub shadows: ToneTint,
    pub midtones: ToneTint,
    pub highlights: ToneTint,
    /// How far the ranges overlap. See [`STRENGTH_RANGE`](crate::STRENGTH_RANGE).
    pub blending: f32,
    /// Gives more tones to the shadows (negative) or to the highlights. See
    /// [`ADJUSTMENT_RANGE`](crate::ADJUSTMENT_RANGE).
    pub balance: f32,
}

impl Default for ColorGrading {
    fn default() -> Self {
        Self {
            shadows: ToneTint::default(),
            midtones: ToneTint::default(),
            highlights: ToneTint::default(),
            blending: 50.0,
            balance: 0.0,
        }
    }
}

impl ColorGrading {
    /// Whether this changes nothing.
    pub fn is_neutral(&self) -> bool {
        [self.shadows, self.midtones, self.highlights]
            .iter()
            .all(ToneTint::is_neutral)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_order_of_colors() {
        for (index, color) in MixerColor::ALL.into_iter().enumerate() {
            assert_eq!(color as usize, index);
        }
        let neighbors = MixerColor::Red.neighbors();
        assert_eq!(neighbors, [MixerColor::Magenta, MixerColor::Orange]);
        let neighbors = MixerColor::Magenta.neighbors();
        assert_eq!(neighbors, [MixerColor::Purple, MixerColor::Red]);
    }

    #[test]
    fn test_filters_for_black_and_white() {
        let mut settings = BlackWhite::default();
        assert_eq!(settings.filter_name(), Some("None"));
        settings.set_filter(3);
        assert_eq!(settings.filter_name(), Some("Red"));
        assert!(settings.get(MixerColor::Red) > 0.0 && settings.get(MixerColor::Blue) < 0.0);
        *settings.get_mut(MixerColor::Green) = 7.0;
        assert_eq!(settings.filter_name(), None);
    }

    #[test]
    fn test_neutral_grading() {
        let mut grading = ColorGrading::default();
        grading.shadows.hue = 200.0;
        grading.balance = 40.0;
        assert!(grading.is_neutral());
        grading.midtones.luminance = -5.0;
        assert!(!grading.is_neutral());
    }
}
