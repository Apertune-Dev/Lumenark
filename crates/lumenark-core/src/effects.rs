//! Effects that belong to the picture, not to what is in it: dark corners and grain.

use serde::{Deserialize, Serialize};

/// Makes the corners of the crop darker or brighter.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Vignette {
    /// Darker (negative) or brighter. See [`ADJUSTMENT_RANGE`](crate::ADJUSTMENT_RANGE).
    pub amount: f32,
    /// How far from the center it is. See [`STRENGTH_RANGE`](crate::STRENGTH_RANGE).
    pub midpoint: f32,
    /// From a rectangle (negative) to the shape of the crop, and to a circle. See
    /// [`ADJUSTMENT_RANGE`](crate::ADJUSTMENT_RANGE).
    pub roundness: f32,
    /// How soft the edge is. See [`STRENGTH_RANGE`](crate::STRENGTH_RANGE).
    pub feather: f32,
}

impl Default for Vignette {
    fn default() -> Self {
        Self {
            amount: 0.0,
            midpoint: 50.0,
            roundness: 0.0,
            feather: 50.0,
        }
    }
}

impl Vignette {
    /// Whether this changes nothing.
    pub fn is_neutral(&self) -> bool {
        self.amount == 0.0
    }
}

/// Uneven brightness like that of film. See [`STRENGTH_RANGE`](crate::STRENGTH_RANGE).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Grain {
    pub amount: f32,
    /// Relative to the size of the photo, so that photos of all cameras look alike.
    pub size: f32,
    /// How irregular it is.
    pub roughness: f32,
}

impl Default for Grain {
    fn default() -> Self {
        Self {
            amount: 0.0,
            size: 25.0,
            roughness: 50.0,
        }
    }
}

impl Grain {
    /// Whether this changes nothing.
    pub fn is_neutral(&self) -> bool {
        self.amount <= 0.0
    }
}
