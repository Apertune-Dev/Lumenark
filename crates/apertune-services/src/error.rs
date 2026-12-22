//! Error types for apertune-services.

use std::path::PathBuf;

use apertune_catalog::CatalogError;
use apertune_image::ImageError;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ServiceError {
    #[error(transparent)]
    Image(#[from] ImageError),

    #[error(transparent)]
    Catalog(#[from] CatalogError),

    #[error("Refusing to overwrite an original image: {0}")]
    WouldOverwriteOriginal(PathBuf),
}
