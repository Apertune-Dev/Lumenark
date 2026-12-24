//! Texts and the place that describe a photo.

use serde::{Deserialize, Serialize};

/// What people and cameras say about a photo. Other applications understand all of it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Description {
    pub title: Option<String>,
    pub caption: Option<String>,
    pub copyright: Option<String>,
    /// Several names are separated by semicolons.
    pub creator: Option<String>,
    /// Latitude and longitude in degrees.
    pub location: Option<[f64; 2]>,
}

impl Description {
    /// Use the values of `other` for everything that is unknown.
    pub fn fill(&mut self, other: Self) {
        let fill = |value: &mut Option<String>, other| *value = value.take().or(other);
        fill(&mut self.title, other.title);
        fill(&mut self.caption, other.caption);
        fill(&mut self.copyright, other.copyright);
        fill(&mut self.creator, other.creator);
        self.location = self.location.or(other.location);
    }
}

/// Whether two locations are the same, except for rounding in files. About 10 meters.
pub fn is_same_location([a, b]: [f64; 2], [c, d]: [f64; 2]) -> bool {
    const TOLERANCE: f64 = 1e-4;
    (a - c).abs() < TOLERANCE && (b - d).abs() < TOLERANCE
}
