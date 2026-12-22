//! Exporting edited images.

use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use lumenark_catalog::Catalog;
use lumenark_image::{Renderer, encode_image};
use same_file::Handle;
use tracing::info;

use crate::error::ServiceError;
use crate::session::ImageSession;

/// How to handle the case where the export destination already exists.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OverwritePolicy {
    /// Return an error if the destination exists (let the caller decide).
    #[default]
    Error,
    /// Automatically rename with `_1`, `_2`, etc. suffix until a free name is found.
    Rename,
    /// Silently skip the export if the destination exists.
    Skip,
    /// Overwrite the existing file (only allowed for non-originals).
    Overwrite,
}

/// What an export did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExportOutcome {
    /// The image was written to this path.
    Written(PathBuf),
    /// The destination already existed and was left as it was.
    Skipped(PathBuf),
}

/// Render the session's edits and write the result to `destination`.
///
/// Fails without writing anything if `destination` is an original image.
/// Overwriting a previous export is allowed. `quality` is the JPEG quality
/// (1-100) and is ignored for PNG.
pub fn export_image(
    catalog: Option<&Catalog>,
    renderer: &Renderer,
    session: &ImageSession,
    destination: &Path,
    quality: u8,
) -> Result<(), ServiceError> {
    export_image_with_policy(
        catalog,
        renderer,
        session,
        destination,
        quality,
        OverwritePolicy::Overwrite,
    )?;
    Ok(())
}

/// Export with an explicit choice for a destination that already exists.
pub fn export_image_with_policy(
    catalog: Option<&Catalog>,
    renderer: &Renderer,
    session: &ImageSession,
    destination: &Path,
    quality: u8,
    policy: OverwritePolicy,
) -> Result<ExportOutcome, ServiceError> {
    if is_original(catalog, session, destination)? {
        return Err(ServiceError::WouldOverwriteOriginal(
            destination.to_path_buf(),
        ));
    }

    let Some(final_path) = resolve_destination(destination, policy)? else {
        info!(path = %destination.display(), "Skipped export (file exists)");
        return Ok(ExportOutcome::Skipped(destination.to_path_buf()));
    };

    encode_image(&session.render_full(renderer)?, &final_path, quality)?;
    info!(path = %final_path.display(), "Exported image");
    Ok(ExportOutcome::Written(final_path))
}

/// The path to write to, or `None` if the export must be skipped.
fn resolve_destination(
    destination: &Path,
    policy: OverwritePolicy,
) -> Result<Option<PathBuf>, ServiceError> {
    if !destination.exists() {
        return Ok(Some(destination.to_path_buf()));
    }

    match policy {
        OverwritePolicy::Error => Err(ServiceError::DestinationExists(destination.to_path_buf())),
        OverwritePolicy::Skip => Ok(None),
        OverwritePolicy::Overwrite => Ok(Some(destination.to_path_buf())),
        OverwritePolicy::Rename => {
            let stem = destination
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("export");
            let ext = destination
                .extension()
                .and_then(|s| s.to_str())
                .unwrap_or("jpg");
            let parent = destination.parent().unwrap_or(Path::new("."));

            for i in 1..1000u32 {
                let candidate = parent.join(format!("{}_{}.{}", stem, i, ext));
                if !candidate.exists() {
                    return Ok(Some(candidate));
                }
            }
            Err(ServiceError::DestinationExists(destination.to_path_buf()))
        }
    }
}

/// Whether `destination` is the session's source file or any cataloged image.
///
/// Also finds originals that are reached through another path: a relative path,
/// a symbolic link, or a hard link.
fn is_original(
    catalog: Option<&Catalog>,
    session: &ImageSession,
    destination: &Path,
) -> Result<bool, ServiceError> {
    let source = &session.image_ref.path;
    if destination == source {
        return Ok(true);
    }
    if let Some(catalog) = catalog
        && catalog.find_by_path(destination)?.is_some()
    {
        return Ok(true);
    }

    // Only an existing file can be the same file under another path.
    let existing = match Handle::from_path(destination) {
        Ok(handle) => handle,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(false),
        Err(e) => return Err(e.into()),
    };
    // An original that cannot be opened (e.g. on a disconnected drive) is not
    // the destination, which could be opened.
    let is_same = |path: &Path| Handle::from_path(path).is_ok_and(|handle| handle == existing);

    if is_same(source) {
        return Ok(true);
    }
    let Some(catalog) = catalog else {
        return Ok(false);
    };
    Ok(catalog
        .list_images()?
        .iter()
        .any(|image| is_same(&image.path)))
}
