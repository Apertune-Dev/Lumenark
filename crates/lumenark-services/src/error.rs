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

    #[error("Layer not found: {0:?}")]
    LayerNotFound(LayerId),

    #[error("Cannot remove the background layer")]
    CannotRemoveBackground,

    #[error("Layer {0:?} is not a group")]
    NotAGroup(LayerId),

    #[error("No layers to group")]
    NothingToGroup,

    #[error("Mask component {0} is not a brush")]
    NotABrush(usize),

    #[error("Mask component index {0} out of bounds")]
    MaskIndexOutOfBounds(usize),
}
