//! Deleting files that came from others.
//!
//! This only happens in two cases (ADR-056): somebody removed a photo while *Delete files for
//! everyone* was on, or the user has asked for it after they left a project or lost their access.
//! Files go to the trash of the system. Those that the user added are never touched.

use std::path::{Path, PathBuf};

use lumenark_catalog::{Catalog, ReceivedPhoto};
use lumenark_core::ImageId;
use tracing::warn;
use uuid::Uuid;

use super::preview_path;
use crate::error::ServiceError;
use crate::library::{TrashMover, TrashProblem, move_units_to_trash};

/// What happened with received photos.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DeletedPhotos {
    /// Photos that are not in the library any more.
    pub photos: Vec<ImageId>,
    /// How many are still there, because their file could not be moved.
    pub failed: usize,
    /// Why that is.
    pub problem: Option<TrashProblem>,
}

/// Remove photos from the library, and move their files to the trash. `files` has all received
/// ones. A file stays if another photo uses it, for example a virtual copy of the user.
pub(super) fn delete_received(
    catalog: &Catalog,
    files: &Path,
    project: Uuid,
    photos: &[ReceivedPhoto],
    mover: &dyn TrashMover,
) -> Result<DeletedPhotos, ServiceError> {
    let mut deleted = DeletedPhotos::default();
    for same_file in photos.chunk_by(|a, b| a.path == b.path) {
        let path = &same_file[0].path;
        // The user has another file for it now.
        if !path.starts_with(files) {
            continue;
        }
        let ids: Vec<_> = same_file.iter().map(|photo| photo.image).collect();
        let users = catalog.list_variants(path)?;
        let is_used = users.iter().any(|image| !ids.contains(&image.id));
        let is_there = path.try_exists()?;
        if is_used || !is_there {
            catalog.delete_images(&ids)?;
        } else {
            let report = move_units_to_trash(catalog, &ids, mover)?;
            if let Some(failure) = report.failed.into_iter().next() {
                warn!(path = %path.display(), "Cannot delete a received photo: {}", failure.reason);
                deleted.failed += ids.len();
                deleted.problem.get_or_insert(failure.reason);
                continue;
            }
        }
        deleted.photos.extend(ids);
        for photo in same_file {
            // Lumenark has made it, and can only fail to delete it if there is none.
            let _ = std::fs::remove_file(preview_path(files, project, photo.record));
        }
    }
    Ok(deleted)
}

/// Remove what came from others in a project that the user has no access to any more, and end it.
/// Their own photos stay in a normal project. If a file cannot be deleted, this can be repeated.
/// The user must have confirmed it. This can take long.
pub fn delete_received_photos(
    catalog: &Path,
    files: &Path,
    project: Uuid,
    mover: &dyn TrashMover,
) -> Result<DeletedPhotos, ServiceError> {
    let catalog = Catalog::open(catalog)?;
    catalog.set_patient()?;
    let Some(shared) = catalog.shared_project(project)? else {
        return Ok(DeletedPhotos::default());
    };
    if !shared.has_ended {
        // The others would be told that the user removed the photos.
        return Err(ServiceError::StillShared);
    }
    let photos = catalog.received_photos(project)?;
    let deleted = delete_received(&catalog, files, project, &photos, mover)?;
    if deleted.failed == 0 {
        catalog.stop_sharing(project)?;
        catalog.delete_empty_project(shared.folder)?;
        remove_empty_folders(&files.join(project.to_string()));
    }
    Ok(deleted)
}

/// Files that are still used stay, and so do their folders.
fn remove_empty_folders(project: &Path) {
    let folders: [PathBuf; 2] = [project.join("previews"), project.into()];
    for folder in folders {
        let _ = std::fs::remove_dir(folder);
    }
}
