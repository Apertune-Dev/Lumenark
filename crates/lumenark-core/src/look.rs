//! How the colors of a camera are read, and creative looks on top of all other edits.

use serde::{Deserialize, Serialize};

use crate::adjustments::Adjustments;

/// How the light that a camera measured becomes colors. Only for RAW photos, others are not
/// changed.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum CameraProfile {
    /// The colors and contrast that the decoder chooses for the camera.
    #[default]
    Standard,
    /// The same colors with less contrast.
    Neutral,
    /// The same colors with little contrast, as a start for own edits.
    Flat,
    /// The light as it was measured, which looks dark.
    Linear,
    /// The profile that the camera or another application stored in the photo.
    Embedded,
    /// An imported file, found by the hash of its content.
    File { name: String, file: String },
}

impl CameraProfile {
    /// Those that need no file.
    pub const BUILT_IN: [Self; 4] = [Self::Standard, Self::Neutral, Self::Flat, Self::Linear];

    pub fn name(&self) -> &str {
        match self {
            Self::Standard => "Standard",
            Self::Neutral => "Neutral",
            Self::Flat => "Flat",
            Self::Linear => "Linear",
            Self::Embedded => "From the photo",
            Self::File { name, .. } => name,
        }
    }

    /// The hash of the imported file, if it needs one.
    pub fn file(&self) -> Option<&str> {
        match self {
            Self::File { file, .. } => Some(file),
            _ => None,
        }
    }
}

/// A style for the whole photo, applied after everything else.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CreativeLook {
    pub name: String,
    /// See [`STRENGTH_RANGE`](crate::STRENGTH_RANGE).
    pub amount: f32,
    pub style: LookStyle,
}

/// What a look does. Photos keep the values, so that they stay the same if a later version of
/// the app has other ones.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum LookStyle {
    Adjustments(Box<Adjustments>),
    /// An imported table with a new color for every color, found by the hash of the file.
    Table {
        file: String,
    },
}

impl CreativeLook {
    /// A look with its full strength.
    pub fn new(name: &str, style: LookStyle) -> Self {
        Self {
            name: name.to_string(),
            amount: 100.0,
            style,
        }
    }

    /// The hash of the imported file, if it needs one.
    pub fn file(&self) -> Option<&str> {
        match &self.style {
            LookStyle::Table { file } => Some(file),
            LookStyle::Adjustments(_) => None,
        }
    }

    /// Whether this is the same look, maybe with another amount.
    pub fn is_same(&self, other: &Self) -> bool {
        self.name == other.name && self.style == other.style
    }
}
