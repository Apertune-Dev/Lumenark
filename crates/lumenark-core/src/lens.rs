//! Correction of what a lens does to a photo: distortion, color fringes, and dark corners.
//!
//! Distances from the center are given as fractions of half the diagonal, so that
//! corners are at 1.

use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

/// Correction of the lens. Applies to the whole photo, before all other edits.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LensCorrection {
    /// Turns everything off without losing the settings.
    pub is_enabled: bool,
    /// What is known about the lens.
    pub profile: Option<LensProfile>,
    /// How much of the distortion in the profile is corrected, in percent.
    pub distortion_amount: f32,
    /// How much of the dark corners in the profile is corrected, in percent.
    pub vignetting_amount: f32,
    /// Whether to correct the color fringes in the profile.
    pub corrects_fringes: bool,
    pub manual: ManualLens,
    pub defringe: Defringe,
}

impl Default for LensCorrection {
    fn default() -> Self {
        Self {
            is_enabled: true,
            profile: None,
            distortion_amount: 100.0,
            vignetting_amount: 100.0,
            corrects_fringes: true,
            manual: ManualLens::default(),
            defringe: Defringe::default(),
        }
    }
}

impl LensCorrection {
    /// Range of the amounts for a profile.
    pub const AMOUNT_RANGE: RangeInclusive<f32> = 0.0..=200.0;

    /// Whether the photo stays as it is.
    pub fn is_neutral(&self) -> bool {
        self.used_defringe().is_none() && !self.is_warping()
    }

    /// Whether something changes that depends on the place in the photo. Removing purple and
    /// green fringes does not.
    pub fn is_warping(&self) -> bool {
        self.is_enabled && (self.profile.is_some() || self.manual != ManualLens::default())
    }

    /// How to remove purple and green fringes, if at all.
    pub fn used_defringe(&self) -> Option<Defringe> {
        Some(self.defringe).filter(|defringe| self.is_enabled && !defringe.is_neutral())
    }
}

/// Removes purple and green fringes around bright areas, which no profile describes. Values
/// are from 0 to 100.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct Defringe {
    pub purple: f32,
    pub green: f32,
}

impl Defringe {
    /// Whether this changes nothing.
    pub fn is_neutral(&self) -> bool {
        self.purple <= 0.0 && self.green <= 0.0
    }
}

/// Correction by hand, in addition to a profile. Values are from -100 to 100.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct ManualLens {
    /// Positive values straighten lines that bend outwards.
    pub distortion: f32,
    /// Brightness of the corners.
    pub corners: f32,
    /// Size of the red channel.
    pub red_cyan: f32,
    /// Size of the blue channel.
    pub blue_yellow: f32,
}

/// Measured properties of a lens for one photo.
///
/// They are saved with the edits, so that a photo looks the same with later versions of
/// the lens database.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LensProfile {
    /// Manufacturer and name.
    pub lens: String,
    /// Whether the camera stored these values in the photo. Otherwise, they are from the lens
    /// database.
    pub is_embedded: bool,
    /// In millimeters.
    pub focal_length: f32,
    /// The f-number.
    pub aperture: Option<f32>,
    /// `[a, b, c, d]`: a point that belongs at the distance `r` is at
    /// `r * (1 + a*r + b*r² + c*r³ + d*r⁴)`.
    pub distortion: Option<[f32; 4]>,
    pub fringes: Option<Fringes>,
    /// `[a, b, c]`: at the distance `r`, only `1 + a*r² + b*r⁴ + c*r⁶` of the light arrives.
    pub vignetting: Option<[f32; 3]>,
}

/// Where red and blue are, compared to green.
///
/// `[a, b, c]`: the color of a point at the distance `r` is at `r * (a + b*r + c*r²)`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Fringes {
    pub red: [f32; 3],
    pub blue: [f32; 3],
}
