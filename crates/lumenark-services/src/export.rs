//! Exporting edited images.

use std::path::Path;

use lumenark_catalog::Catalog;
use lumenark_image::{Renderer, encode_image};
use tracing::info;

use crate::error::ServiceError;
use crate::session::ImageSession;

/// Render the session's edits and write the result to `destination`.
///
/// Fails without writing anything if `destination` is an original image.
/// `quality` is the JPEG quality (1-100) and is ignored for PNG.
pub fn export_image(
    catalog: Option<&Catalog>,
    renderer: &Renderer,
    session: &ImageSession,
    destination: &Path,
    quality: u8,
) -> Result<(), ServiceError> {
    if is_original(catalog, session, destination)? {
        return Err(ServiceError::WouldOverwriteOriginal(
            destination.to_path_buf(),
        ));
    }

    encode_image(&session.render_full(renderer)?, destination, quality)?;
    info!(path = %destination.display(), "Exported image");
    Ok(())
}

/// Whether `destination` is the session's source file or any cataloged image.
///
/// Canonicalizing covers symlinks and relative paths, but not hard links.
fn is_original(
    catalog: Option<&Catalog>,
    session: &ImageSession,
    destination: &Path,
) -> Result<bool, ServiceError> {
    let source = &session.image_ref.path;
    // Fails when the destination does not exist yet, which is the normal case.
    let resolved = destination.canonicalize().ok();

    if destination == source || (resolved.is_some() && resolved == source.canonicalize().ok()) {
        return Ok(true);
    }

    if let Some(catalog) = catalog {
        for path in [Some(destination), resolved.as_deref()]
            .into_iter()
            .flatten()
        {
            if catalog.find_by_path(path)?.is_some() {
                return Ok(true);
            }
        }
    }
    Ok(false)
}
