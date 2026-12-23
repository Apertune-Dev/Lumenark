//! Error types for lumenark-catalog.

use thiserror::Error;

#[derive(Error, Debug)]
pub enum CatalogError {
    #[error("Database error: {0}")]
    Database(#[from] rusqlite::Error),

    #[error("Cannot read or write edits: {0}")]
    Edits(#[from] lumenark_core::CoreError),

    #[error("Catalog not found at path: {0}")]
    NotFound(String),

    #[error("Image not found in catalog: {0}")]
    ImageNotFound(String),

    #[error("Catalog already exists at path: {0}")]
    AlreadyExists(String),

    #[error("Catalog schema version {found} is newer than supported version {supported}")]
    UnsupportedVersion { found: i64, supported: i64 },

    #[error("The name {0} is already used here")]
    NameExists(String),

    #[error("Folder or keyword not found in catalog")]
    EntryNotFound,

    #[error("Nothing can be moved into itself")]
    InsideItself,

    #[error("A smart folder contains the photos that match its rule, nothing else")]
    SmartFolder,

    #[error("Cannot read or write the rule of a smart folder: {0}")]
    Rule(#[from] serde_json::Error),

    #[error("A keyword needs a name without /")]
    InvalidKeyword,

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}
