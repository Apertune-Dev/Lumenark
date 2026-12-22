//! Masks — where on the image a layer applies.
//!
//! Positions and sizes are fractions of the image (0.0 to 1.0, origin top left),
//! so a mask looks the same at preview and export resolution. Brush and AI masks
//! are not part of the format yet because they need a storage decision.

use serde::{Deserialize, Serialize};

/// A mask built from shapes, evaluated in order. It starts with nothing selected.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Mask {
    pub components: Vec<MaskComponent>,
    /// Swap the masked and unmasked areas.
    pub inverted: bool,
    /// Edge softness (0.0 to 1.0). Widens the transition of every shape.
    pub feather: f32,
    /// Edge smoothing (0.0 to 1.0). Not rendered yet.
    pub edge_smoothness: f32,
    /// Overall strength (0.0 to 1.0).
    pub density: f32,
}

impl Mask {
    /// Create a full-strength mask without refinements.
    pub fn new(components: Vec<MaskComponent>) -> Self {
        Self {
            components,
            inverted: false,
            feather: 0.0,
            edge_smoothness: 0.0,
            density: 1.0,
        }
    }
}

/// One shape and how it combines with the shapes before it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MaskComponent {
    pub combine: MaskCombine,
    pub shape: MaskShape,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MaskCombine {
    Add,
    Subtract,
    Intersect,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum MaskShape {
    /// Full effect at `start`, fading to none at `end`.
    LinearGradient { start: [f32; 2], end: [f32; 2] },
    /// Full effect inside an ellipse. The radius is a fraction of the width and
    /// the height, and rotation is clockwise.
    RadialGradient {
        center: [f32; 2],
        radius: [f32; 2],
        rotation_degrees: f32,
    },
    /// Pixels within a brightness range, as sRGB-encoded luminance.
    LuminanceRange { min: f32, max: f32, smoothness: f32 },
    /// Pixels similar to a sampled sRGB color.
    ColorRange { color: [f32; 3], tolerance: f32 },
}
