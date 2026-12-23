//! How photos are organized in the library: ratings, labels, flags, and folders.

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
}
