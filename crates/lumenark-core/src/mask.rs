//! Masks — where on the image a layer applies.
//!
//! Positions and sizes are fractions of the image (0.0 to 1.0, origin top left),
//! so a mask looks the same at preview and export resolution. AI masks have a
//! storage format, but nothing creates or renders them yet.

use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::mask_image::MaskImage;

/// A mask built from shapes, evaluated in order. It starts with nothing selected.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Mask {
    pub components: Vec<MaskComponent>,
    /// Swap the masked and unmasked areas.
    pub inverted: bool,
    /// Edge softness (0.0 to 1.0). Widens the transition of every shape.
    pub feather: f32,
    /// Edge smoothing (0.0 to 1.0). Additive with feather — further widens
    /// the transition zone for softer mask edges.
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
    /// Freehand brush strokes, painted in order.
    Brush { strokes: Vec<BrushStroke> },
    /// A subject that the app found inside an area that the user marked.
    Subject {
        /// The corners at the top left and bottom right of the marked area.
        area: [[f32; 2]; 2],
        /// How strongly each part of the photo is selected.
        image: Arc<MaskImage>,
    },
    /// AI-generated subject mask. The mask data is stored as a brush-shaped
    /// alpha buffer alongside the edit graph; this variant records the model
    /// and parameters used to generate it.
    AiSubject {
        model: String,
        confidence_threshold: f32,
    },
    /// AI-generated sky mask. Same storage approach as [`Self::AiSubject`].
    AiSky { model: String },
}

/// A single freehand brush stroke, stored as normalized points.
///
/// Coordinates are fractions of the image (0.0 to 1.0, origin top left),
/// matching the convention used by gradient masks.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BrushStroke {
    /// Points along the stroke path, in normalized coordinates.
    pub points: Vec<[f32; 2]>,
    /// Brush radius as a fraction of the image width.
    pub radius: f32,
    /// Edge hardness: 0.0 = fully soft, 1.0 = hard edge.
    pub hardness: f32,
    /// Stroke strength: 0.0 to 1.0.
    pub strength: f32,
    /// Whether this stroke erases (subtracts) rather than adds.
    pub erase: bool,
}
