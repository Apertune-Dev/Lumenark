//! Error types for apertune-core.

use thiserror::Error;

#[derive(Error, Debug)]
pub enum CoreError {
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("Edits use format version {found}, but this app supports up to {supported}")]
    UnsupportedEditVersion { found: u32, supported: u32 },
}
