//! Error types for apertune-catalog.

use thiserror::Error;

#[derive(Error, Debug)]
pub enum CatalogError {
    #[error("Database error: {0}")]
    Database(#[from] rusqlite::Error),

    #[error("Cannot read or write edits: {0}")]
    Edits(#[from] apertune_core::CoreError),

    #[error("Catalog not found at path: {0}")]
    NotFound(String),

    #[error("Image not found in catalog: {0}")]
    ImageNotFound(String),

    #[error("Catalog already exists at path: {0}")]
    AlreadyExists(String),

    #[error("Catalog schema version {found} is newer than supported version {supported}")]
    UnsupportedVersion { found: i64, supported: i64 },

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}
