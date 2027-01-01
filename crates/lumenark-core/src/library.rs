//! How photos are organized in the library: ratings, labels, flags, and folders.

use std::path::PathBuf;

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

/// Most stars a photo can have.
pub const MAX_RATING: u8 = 5;

/// Color for organizing photos.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ColorLabel {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Purple,
    Magenta,
}

impl ColorLabel {
    pub const ALL: [Self; 7] = [
        Self::Red,
        Self::Orange,
        Self::Yellow,
        Self::Green,
        Self::Blue,
        Self::Purple,
        Self::Magenta,
    ];

    /// Canonical name, as stored in the catalog.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Red => "red",
            Self::Orange => "orange",
            Self::Yellow => "yellow",
            Self::Green => "green",
            Self::Blue => "blue",
            Self::Purple => "purple",
            Self::Magenta => "magenta",
        }
    }

    /// Find a label by its canonical name.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|label| label.as_str() == name)
    }
}

/// Decision about a photo when sorting out a shoot.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Flag {
    Reject,
    #[default]
    None,
    Pick,
}

impl Flag {
    /// Number stored in the catalog.
    pub fn as_number(self) -> i8 {
        match self {
            Self::Reject => -1,
            Self::None => 0,
            Self::Pick => 1,
        }
    }

    pub fn from_number(number: i8) -> Option<Self> {
        [Self::Reject, Self::None, Self::Pick]
            .into_iter()
            .find(|flag| flag.as_number() == number)
    }
}

/// Unique identifier for a virtual folder in the catalog.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct FolderId(pub i64);

/// A virtual folder. It exists only in the catalog, not on disk (ADR-015).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Folder {
    pub id: FolderId,
    /// `None` at the top level.
    pub parent: Option<FolderId>,
    /// Unique within the parent.
    pub name: String,
    /// Set for a smart folder, which contains all photos that match.
    pub rule: Option<SmartRule>,
    /// True for top-level projects. Projects are folders at the top level
    /// (parent = None) with this flag set. They group a body of work and
    /// appear in a dedicated sidebar section.
    pub is_project: bool,
}

/// Per-project settings, stored separately from the folder itself.
/// All fields are optional; `None` means "inherit from application settings".
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectSettings {
    /// Name of the develop preset to apply by default when opening a photo
    /// in this project.
    pub default_develop_preset: Option<String>,
    /// Name of the export preset to use by default when exporting from
    /// this project.
    pub export_preset: Option<String>,
    /// Watermark configuration as a JSON string, applied on export.
    pub watermark: Option<String>,
    /// Where new files of this project go. It is a setting of this computer.
    pub disk_folder: Option<ProjectFolder>,
}

/// A folder on disk for the files of a project (ADR-064). Folders of the library have nothing to
/// do with it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectFolder {
    pub path: PathBuf,
    /// Name of the subfolder for imports and tethered sessions.
    pub originals: String,
    /// Name of the subfolder for exports.
    pub exports: String,
}

impl ProjectFolder {
    pub const ORIGINALS: &str = "Originals";
    pub const EXPORTS: &str = "Exports";

    /// Use a folder with the usual names of its subfolders.
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self {
            path: path.into(),
            originals: Self::ORIGINALS.to_string(),
            exports: Self::EXPORTS.to_string(),
        }
    }
}

/// Unique identifier for a keyword in the catalog.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct KeywordId(pub i64);

/// A keyword that describes photos. A photo with "Paris" also counts as one with
/// "France" if that contains "Paris".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Keyword {
    pub id: KeywordId,
    /// `None` at the top level.
    pub parent: Option<KeywordId>,
    /// Unique within the parent, where upper and lower case are the same.
    pub name: String,
}

/// A part of the library that can be shown.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Place {
    #[default]
    AllPhotos,
    /// Photos that are in no virtual folder.
    Unsorted,
    /// A virtual folder with all of its subfolders, or a smart folder.
    Folder(FolderId),
    /// Photos with a keyword or one inside of it.
    Keyword(KeywordId),
}

/// Conditions for photos to be shown. All of them must be met, unless
/// `match_any` is set, in which case any active condition is enough.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PhotoFilter {
    /// Words that must all be part of the file name, a keyword, the title, the caption, the
    /// creator, the copyright, the maker or model of the camera, the lens, or a custom field: its
    /// value, or its name if it has one. Upper and lower case are the same.
    pub text: String,
    pub min_rating: u8,
    /// Shows photos with any of these labels, or all photos if empty.
    pub labels: Vec<ColorLabel>,
    pub flag: Option<Flag>,
    /// Case-insensitive substring of the camera maker or model.
    pub camera: String,
    /// Case-insensitive substring of the lens name.
    pub lens: String,
    /// Shows photos taken with any of these camera models, or with all if empty. Unlike `camera`,
    /// these are complete names, so that "EOS R" does not include "EOS R5".
    pub cameras: Vec<String>,
    /// Shows photos taken with any of these lenses, or with all if empty. Complete names.
    pub lenses: Vec<String>,
    /// First day on which a photo was taken.
    pub from: Option<NaiveDate>,
    /// Last day on which a photo was taken.
    pub to: Option<NaiveDate>,
    /// Shows only photos taken in this many days before today.
    pub last_days: Option<u32>,
    /// When true, any active condition matches (OR). When false (default),
    /// all active conditions must be met (AND).
    pub match_any: bool,
}

impl PhotoFilter {
    pub fn is_active(&self) -> bool {
        // match_any alone doesn't constrain anything — it only changes how
        // other conditions are combined. A filter with only match_any set
        // and no other conditions matches everything in both modes.
        let mut without_match_any = self.clone();
        without_match_any.match_any = false;
        without_match_any.camera = without_match_any.camera.trim().to_string();
        without_match_any.lens = without_match_any.lens.trim().to_string();
        without_match_any != Self::default()
    }
}

/// By what the library puts photos in order.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SortKey {
    /// When the photo was taken, the latest first.
    #[default]
    CaptureTime,
    /// When the photo was added to the library, the latest first.
    ImportTime,
    /// A to Z, with numbers by their value: "2.jpg" is before "10.jpg".
    FileName,
    /// The highest first.
    Rating,
    /// As in [`ColorLabel::ALL`]. Photos without a label are always last.
    ColorLabel,
}

impl SortKey {
    pub const ALL: [Self; 5] = [
        Self::CaptureTime,
        Self::ImportTime,
        Self::FileName,
        Self::Rating,
        Self::ColorLabel,
    ];
}

/// The order of photos in the library. Photos that are equal in it have the latest first.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PhotoOrder {
    pub key: SortKey,
    /// Whether it is the opposite of what [`SortKey`] says.
    pub is_reversed: bool,
}

/// Which photos a smart folder contains.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SmartRule {
    /// Where to look. Never a smart folder, which could lead in circles.
    pub place: Place,
    pub filter: PhotoFilter,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn older_filters_default_camera_and_lens_to_inactive() {
        let filter: PhotoFilter = serde_json::from_str("{}").unwrap();
        assert_eq!(filter, PhotoFilter::default());
        assert!(!filter.is_active());
    }
}
