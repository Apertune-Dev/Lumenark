//! Error types for lumenark-services.

use std::path::PathBuf;

use lumenark_catalog::CatalogError;
use lumenark_core::LayerId;
use lumenark_image::ImageError;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ServiceError {
    #[error(transparent)]
    Image(#[from] ImageError),

    #[error(transparent)]
    Catalog(#[from] CatalogError),

    #[error(transparent)]
    Io(#[from] std::io::Error),

    #[error("Refusing to overwrite an original image: {0}")]
    WouldOverwriteOriginal(PathBuf),

    #[error("Destination file already exists: {0}")]
    DestinationExists(PathBuf),

    #[error("Photos on a camera or memory card must be copied to a folder")]
    DestinationRequired,

    #[error("The destination folder is on a camera or memory card")]
    DestinationOnCamera,

    #[error("The destination folder needs a complete path")]
    RelativeDestination,

    #[error("The copy differs from the original file")]
    DamagedCopy,

    #[error("A smart folder cannot be based on another smart folder")]
    NestedRule,

    #[error("Cancelled")]
    Cancelled,

    #[error("Layer not found: {0:?}")]
    LayerNotFound(LayerId),

    #[error("Layer {0:?} is not a group")]
    NotAGroup(LayerId),

    #[error("No layers to group")]
    NothingToGroup,

    #[error("Mask component {0} is not a brush")]
    NotABrush(usize),

    #[error("Mask component index {0} out of bounds")]
    MaskIndexOutOfBounds(usize),
}
