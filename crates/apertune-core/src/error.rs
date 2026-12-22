//! Error types for apertune-core.

use thiserror::Error;

#[derive(Error, Debug)]
pub enum CoreError {
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("Invalid layer operation: {0}")]
    InvalidLayer(String),

    #[error("Image not found: {0}")]
    ImageNotFound(String),
}
