//! Exporting edited images.

use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use lumenark_catalog::Catalog;
use lumenark_core::EditGraph;
use lumenark_image::{Metadata, Photo, Renderer, encode_image};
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
    ExportJob::new(catalog, session, destination, quality, policy)?.run(renderer)
}

/// An export of the edits as they are now, which can run on another thread.
pub struct ExportJob {
    photo: Arc<Photo>,
    metadata: Arc<Metadata>,
    graph: EditGraph,
    /// Files that must not be overwritten.
    originals: Vec<PathBuf>,
    destination: PathBuf,
    quality: u8,
    policy: OverwritePolicy,
}

impl ExportJob {
    /// Collect everything the export needs. This is fast.
    pub fn new(
        catalog: Option<&Catalog>,
        session: &ImageSession,
        destination: &Path,
        quality: u8,
        policy: OverwritePolicy,
    ) -> Result<Self, ServiceError> {
        let mut originals = vec![session.image_ref.path.clone()];
        if let Some(catalog) = catalog {
            let images = catalog.list_images()?;
            originals.extend(images.into_iter().map(|image| image.path));
        }
        Ok(Self {
            photo: Arc::clone(&session.photo),
            metadata: Arc::clone(&session.metadata),
            graph: session.graph.clone(),
            originals,
            destination: destination.to_path_buf(),
            quality,
            policy,
        })
    }

    /// Render and write the file.
    pub fn run(self, renderer: &Renderer) -> Result<ExportOutcome, ServiceError> {
        if is_original(&self.originals, &self.destination)? {
            return Err(ServiceError::WouldOverwriteOriginal(self.destination));
        }
        let Some(path) = resolve_destination(&self.destination, self.policy)? else {
            info!(path = %self.destination.display(), "Skipped export (file exists)");
            return Ok(ExportOutcome::Skipped(self.destination));
        };

        let image = renderer.render_full(&self.photo, &self.graph)?;
        encode_image(&image, &self.metadata, &path, self.quality)?;
        info!(path = %path.display(), "Exported image");
        Ok(ExportOutcome::Written(path))
    }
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

/// Whether `destination` is one of `originals`.
///
/// Also finds originals that are reached through another path: a relative path,
/// a symbolic link, or a hard link.
fn is_original(originals: &[PathBuf], destination: &Path) -> Result<bool, ServiceError> {
    if originals.iter().any(|original| original == destination) {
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
    let is_same = |path: &PathBuf| Handle::from_path(path).is_ok_and(|handle| handle == existing);
    Ok(originals.iter().any(is_same))
}
