//! Where the camera focused.

use serde::{Deserialize, Serialize};

/// An area that the autofocus of the camera used.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FocusArea {
    /// As fractions of width and height of the upright photo.
    pub center: [f32; 2],
    /// Width and height as fractions as well. `None` if the camera only stored a position.
    pub size: Option<[f32; 2]>,
    /// Whether this is the main area, and not one that was sharp as well.
    pub is_primary: bool,
}

/// What the camera stored about the autofocus. Empty if it stored nothing usable.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FocusInfo {
    pub areas: Vec<FocusArea>,
    /// How the camera chose the areas, for example "Single point".
    pub mode: Option<String>,
    /// Distance to the subject in meters.
    pub distance: Option<f32>,
}
