//! Which metadata exports contain.

use serde::{Deserialize, Serialize};

/// Kinds of metadata that can be left out separately.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct MetadataParts {
    /// Camera, lens, exposure, and capture time.
    pub camera: bool,
    pub description: bool,
    /// Copyright and creator.
    pub copyright: bool,
    pub keywords: bool,
    /// Stars and color label.
    pub rating: bool,
    /// Where the photo was taken.
    pub location: bool,
    /// Edits of Lumenark, which are not part of all metadata.
    pub edits: bool,
}

impl MetadataParts {
    pub const ALL: Self = Self {
        camera: true,
        description: true,
        copyright: true,
        keywords: true,
        rating: true,
        location: true,
        edits: false,
    };
    pub const NONE: Self = Self {
        camera: false,
        description: false,
        copyright: false,
        keywords: false,
        rating: false,
        location: false,
        edits: false,
    };
}

impl Default for MetadataParts {
    fn default() -> Self {
        Self::ALL
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum MetadataChoice {
    #[default]
    All,
    None,
    Custom,
}

impl MetadataChoice {
    pub const ALL: [Self; 3] = [Self::All, Self::None, Self::Custom];

    pub fn name(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::None => "None",
            Self::Custom => "Custom",
        }
    }
}

/// The metadata setting of exports.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ExportMetadata {
    pub choice: MetadataChoice,
    /// Used for a custom choice.
    pub custom: MetadataParts,
}

impl ExportMetadata {
    pub fn parts(&self) -> MetadataParts {
        match self.choice {
            MetadataChoice::All => MetadataParts::ALL,
            MetadataChoice::None => MetadataParts::NONE,
            MetadataChoice::Custom => self.custom,
        }
    }
}
