//! Exporting edited images.

use std::path::{Path, PathBuf};

use lumenark_catalog::Catalog;
use lumenark_image::{Renderer, encode_image};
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
) -> Result<PathBuf, ServiceError> {
    export_image_with_policy(
        catalog,
        renderer,
        session,
        destination,
        quality,
        OverwritePolicy::Overwrite,
    )
}

/// Export with an explicit overwrite policy. Returns the actual path written.
pub fn export_image_with_policy(
    catalog: Option<&Catalog>,
    renderer: &Renderer,
    session: &ImageSession,
    destination: &Path,
    quality: u8,
    policy: OverwritePolicy,
) -> Result<PathBuf, ServiceError> {
    if is_original(catalog, session, destination)? {
        return Err(ServiceError::WouldOverwriteOriginal(
            destination.to_path_buf(),
        ));
    }

    let final_path = resolve_destination(destination, policy)?;

    if final_path != destination && policy == OverwritePolicy::Skip && destination.exists() {
        info!(path = %destination.display(), "Skipped export (file exists)");
        return Ok(destination.to_path_buf());
    }

    encode_image(&session.render_full(renderer)?, &final_path, quality)?;
    info!(path = %final_path.display(), "Exported image");
    Ok(final_path)
}

/// Resolve the final destination path based on the overwrite policy.
fn resolve_destination(
    destination: &Path,
    policy: OverwritePolicy,
) -> Result<PathBuf, ServiceError> {
    if !destination.exists() {
        return Ok(destination.to_path_buf());
    }

    match policy {
        OverwritePolicy::Error => Err(ServiceError::DestinationExists(destination.to_path_buf())),
        OverwritePolicy::Skip => Ok(destination.to_path_buf()),
        OverwritePolicy::Overwrite => Ok(destination.to_path_buf()),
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
                    return Ok(candidate);
                }
            }
            Err(ServiceError::DestinationExists(destination.to_path_buf()))
        }
    }
}

/// Whether `destination` is the session's source file or any cataloged image.
///
/// Uses canonicalization for symlinks and inode/file-index comparison for
/// hard links.
fn is_original(
    catalog: Option<&Catalog>,
    session: &ImageSession,
    destination: &Path,
) -> Result<bool, ServiceError> {
    let source = &session.image_ref.path;

    // Direct path match
    if destination == source {
        return Ok(true);
    }

    // Canonical path match (resolves symlinks and relative paths)
    if let (Ok(dest_canon), Ok(src_canon)) = (destination.canonicalize(), source.canonicalize()) {
        if dest_canon == src_canon {
            return Ok(true);
        }
        // Hard link detection: same inode + device (Unix) or file index (Windows)
        if same_file(&dest_canon, &src_canon) {
            return Ok(true);
        }
    }

    // Check catalog for any registered image at this path
    if let Some(catalog) = catalog {
        for path in [
            Some(destination),
            destination.canonicalize().ok().as_deref(),
        ]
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

/// Whether two paths refer to the same file (hard link detection).
#[cfg(unix)]
fn same_file(a: &Path, b: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    match (a.metadata(), b.metadata()) {
        (Ok(ma), Ok(mb)) => ma.ino() == mb.ino() && ma.dev() == mb.dev(),
        _ => false,
    }
}

/// Whether two paths refer to the same file (hard link detection).
#[cfg(windows)]
fn same_file(a: &Path, b: &Path) -> bool {
    use std::os::windows::fs::MetadataExt;
    match (a.metadata(), b.metadata()) {
        (Ok(ma), Ok(mb)) => {
            ma.volume_serial_number() == mb.volume_serial_number()
                && ma.file_index() == mb.file_index()
        }
        _ => false,
    }
}

/// Whether two paths refer to the same file (fallback for other platforms).
#[cfg(not(any(unix, windows)))]
fn same_file(_a: &Path, _b: &Path) -> bool {
    false
}
