//! Opening image files and registering them in the catalog.

use std::path::Path;

use lumenark_catalog::Catalog;
use lumenark_core::{EditGraph, ImageFormat, ImageRef, compute_file_hash};
use lumenark_image::{ImageError, Renderer, decode_image};
use tracing::info;

use crate::error::ServiceError;
use crate::session::ImageSession;

/// Open an image, adding it to the catalog or restoring its saved edits.
///
/// Without a catalog the image can still be edited, but edits are not saved.
pub fn open_image(
    catalog: Option<&Catalog>,
    renderer: &Renderer,
    path: &Path,
) -> Result<ImageSession, ServiceError> {
    info!(path = %path.display(), "Opening image");

    let format = supported_format(path)?;
    let original = decode_image(path)?;

    let existing = match catalog {
        Some(catalog) => catalog.find_by_path(path)?,
        None => None,
    };

    let (width, height) = original.dimensions();
    let (image_ref, graph) = match (catalog, existing) {
        (Some(catalog), Some(existing)) => {
            // Differs when the file was replaced, or was added by a version that
            // did not turn photos upright.
            if (existing.width, existing.height) != (width, height) {
                catalog.update_image_size(path, width, height)?;
            }
            catalog.get_image(existing.id)?
        }
        (catalog, _) => {
            let file_hash = compute_file_hash(path)?;
            let image_ref = ImageRef::new(path.to_path_buf(), width, height, format, file_hash);
            if let Some(catalog) = catalog {
                catalog.insert_image(&image_ref)?;
            }
            let graph = EditGraph::new(image_ref.id);
            (image_ref, graph)
        }
    };

    Ok(ImageSession {
        image_ref,
        graph,
        photo: renderer.prepare(original),
    })
}

fn supported_format(path: &Path) -> Result<ImageFormat, ImageError> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default();
    ImageFormat::from_extension(ext)
        .filter(ImageFormat::is_supported)
        .ok_or_else(|| ImageError::UnsupportedFormat(ext.to_string()))
}
