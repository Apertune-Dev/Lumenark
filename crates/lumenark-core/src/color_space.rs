//! Color spaces that exports and screens can have.

use std::borrow::Cow;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// A well-known color space, from the smallest to the largest.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ColorSpace {
    #[default]
    Srgb,
    DisplayP3,
    AdobeRgb,
    Rec2020,
    ProPhotoRgb,
}

impl ColorSpace {
    pub const ALL: [Self; 5] = [
        Self::Srgb,
        Self::DisplayP3,
        Self::AdobeRgb,
        Self::Rec2020,
        Self::ProPhotoRgb,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Srgb => "sRGB",
            Self::DisplayP3 => "Display P3",
            Self::AdobeRgb => "Adobe RGB (1998)",
            Self::Rec2020 => "Rec. 2020",
            Self::ProPhotoRgb => "ProPhoto RGB",
        }
    }
}

/// What happens to colors that a printer cannot print.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum RenderingIntent {
    /// Compresses all colors so that they fit, also those that would have fitted. Good for
    /// photos with many colors that do not.
    #[default]
    Perceptual,
    /// Keeps colors that fit exact and clips the others. Good for photos that mostly fit.
    RelativeColorimetric,
}

impl RenderingIntent {
    pub const ALL: [Self; 2] = [Self::Perceptual, Self::RelativeColorimetric];

    pub fn name(self) -> &'static str {
        match self {
            Self::Perceptual => "Perceptual",
            Self::RelativeColorimetric => "Relative colorimetric",
        }
    }
}

/// The colors of an exported file.
///
/// A color space is stored as its name only, like before there were profiles.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ExportColor {
    Standard(ColorSpace),
    Profile(PrinterProfile),
}

/// An ICC profile of the user, for example the one of a print lab.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrinterProfile {
    #[serde(rename = "profile")]
    pub path: PathBuf,
    #[serde(default)]
    pub intent: RenderingIntent,
    /// Whether black becomes the darkest color of the printer. Otherwise, all shadows that are
    /// darker than it look the same.
    #[serde(default = "yes")]
    pub black_point_compensation: bool,
}

fn yes() -> bool {
    true
}

impl Default for ExportColor {
    fn default() -> Self {
        Self::Standard(ColorSpace::default())
    }
}

impl ExportColor {
    /// The color space, or the file name of the profile.
    pub fn name(&self) -> Cow<'static, str> {
        match self {
            Self::Standard(color_space) => color_space.name().into(),
            Self::Profile(PrinterProfile { path, .. }) => {
                let name = path.file_name().unwrap_or(path.as_os_str());
                name.to_string_lossy().into_owned().into()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_color_spaces_are_stored_like_before() {
        let color: ExportColor = serde_json::from_str(r#""AdobeRgb""#).unwrap();
        assert_eq!(color, ExportColor::Standard(ColorSpace::AdobeRgb));
        assert_eq!(serde_json::to_string(&color).unwrap(), r#""AdobeRgb""#);

        let color: ExportColor = serde_json::from_str(r#"{"profile":"/a/Lab.icc"}"#).unwrap();
        assert_eq!(color.name(), "Lab.icc");
        let ExportColor::Profile(profile) = &color else {
            panic!("{color:?}");
        };
        assert_eq!(profile.intent, RenderingIntent::Perceptual);
        assert!(profile.black_point_compensation);
        let stored = serde_json::to_string(&color).unwrap();
        assert_eq!(serde_json::from_str::<ExportColor>(&stored).unwrap(), color);
    }
}
