//! Error types for lumenark-services.

use std::path::PathBuf;

use lumenark_catalog::CatalogError;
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
}
