//! Explicit, confirmed movement of photo files to the operating system trash.
//!
//! This is the only workflow that moves originals after import (ADR-036). The
//! catalog-only removal workflow remains separate and undoable.

use std::collections::HashSet;
use std::fmt;
use std::path::{Path, PathBuf};

use lumenark_catalog::{Catalog, CatalogError};
use lumenark_core::{ImageId, ImageRef};

use crate::error::ServiceError;
use crate::library::Library;
use crate::metadata::sidecar;

/// Why a trash unit could not be completely processed. The app maps the
/// stable [`TrashProblem::key`] to a catalog message at its boundary; raw
/// values (paths, OS diagnostics, catalog IDs) stay raw and are never matched
/// as English display text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrashProblem {
    /// Files were moved, but refreshing the library failed. Carries the raw error.
    RefreshFailed {
        /// The raw refresh error diagnostic.
        error: String,
    },
    /// Could not recheck the photo before processing. Carries the raw error.
    RecheckPhotoFailed {
        /// The raw recheck error diagnostic.
        error: String,
    },
    /// The catalog or files changed before processing.
    ChangedBeforeProcessing,
    /// The catalog changed while files were being moved; no further files were moved.
    CatalogChangedDuringMove,
    /// Could not recheck the catalog while files were being moved. Carries the raw error.
    RecheckCatalogFailed {
        /// The raw recheck error diagnostic.
        error: String,
    },
    /// Could not move a file to the trash. Carries the path and raw error.
    MoveFailed {
        /// The file that could not be moved.
        path: PathBuf,
        /// The raw OS error diagnostic.
        error: String,
    },
    /// The catalog changed while files were being moved; retry the trash action.
    CatalogChangedRetry,
    /// Files were moved but removing the catalog entries failed. Carries the raw error.
    CatalogRemoveFailed {
        /// The raw catalog error diagnostic.
        error: String,
    },
    /// The original and its companion are the same file.
    SameFileAsCompanion,
    /// Could not compare the original and its companion. Carries the raw error.
    CompareCompanionFailed {
        /// The raw comparison error diagnostic.
        error: String,
    },
    /// Could not inspect sidecars for a photo. Carries the path and raw error.
    InspectSidecarsFailed {
        /// The photo whose sidecars could not be inspected.
        path: PathBuf,
        /// The raw inspection error diagnostic.
        error: String,
    },
    /// A sidecar is also cataloged as a photo. Carries the sidecar and photo paths.
    SidecarCatalogedAsPhoto {
        /// The sidecar path.
        sidecar: PathBuf,
        /// The photo path that cataloged the sidecar.
        photo: PathBuf,
    },
    /// Could not check whether a sidecar is cataloged. Carries the sidecar path and raw error.
    CheckSidecarCatalogedFailed {
        /// The sidecar path.
        sidecar: PathBuf,
        /// The raw check error diagnostic.
        error: String,
    },
    /// Could not check sidecar ownership. Carries the photo path and raw error.
    CheckSidecarOwnershipFailed {
        /// The photo path.
        path: PathBuf,
        /// The raw check error diagnostic.
        error: String,
    },
    /// A sidecar is also used by another photo. Carries the sidecar and other paths.
    SidecarShared {
        /// The sidecar path.
        sidecar: PathBuf,
        /// The other photo path that uses the sidecar.
        other: PathBuf,
    },
    /// A file is also used by another catalog entry. Carries the path, other path, and catalog ID.
    FileShared {
        /// The file path.
        path: PathBuf,
        /// The other catalog entry's path.
        other: PathBuf,
        /// The other catalog entry's ID.
        catalog_id: String,
    },
    /// A file is not a regular file. Carries the path.
    NotRegularFile {
        /// The file path.
        path: PathBuf,
    },
    /// A file is missing. Carries the path.
    FileMissing {
        /// The file path.
        path: PathBuf,
    },
    /// A file cannot be accessed. Carries the path and raw error.
    FileInaccessible {
        /// The file path.
        path: PathBuf,
        /// The raw OS error diagnostic.
        error: String,
    },
    /// Could not check whether a file is shared. Carries the path and raw error.
    CheckSharedFailed {
        /// The file path.
        path: PathBuf,
        /// The raw check error diagnostic.
        error: String,
    },
    /// A file has more than one path in the delete plan. Carries the path.
    DuplicatePathInPlan {
        /// The file path.
        path: PathBuf,
    },
    /// Could not check whether two paths are the same file. Carries both paths and raw error.
    SameFileCheckFailed {
        /// The first path.
        first: PathBuf,
        /// The second path.
        second: PathBuf,
        /// The raw check error diagnostic.
        error: String,
    },
    /// An unstructured diagnostic that is not classified above.
    Raw(String),
}

impl TrashProblem {
    /// Stable, language-neutral key for app-boundary display mapping.
    pub fn key(&self) -> &'static str {
        match self {
            Self::RefreshFailed { .. } => "refresh-failed",
            Self::RecheckPhotoFailed { .. } => "recheck-photo-failed",
            Self::ChangedBeforeProcessing => "changed-before-processing",
            Self::CatalogChangedDuringMove => "catalog-changed-during-move",
            Self::RecheckCatalogFailed { .. } => "recheck-catalog-failed",
            Self::MoveFailed { .. } => "move-failed",
            Self::CatalogChangedRetry => "catalog-changed-retry",
            Self::CatalogRemoveFailed { .. } => "catalog-remove-failed",
            Self::SameFileAsCompanion => "same-file-as-companion",
            Self::CompareCompanionFailed { .. } => "compare-companion-failed",
            Self::InspectSidecarsFailed { .. } => "inspect-sidecars-failed",
            Self::SidecarCatalogedAsPhoto { .. } => "sidecar-cataloged-as-photo",
            Self::CheckSidecarCatalogedFailed { .. } => "check-sidecar-cataloged-failed",
            Self::CheckSidecarOwnershipFailed { .. } => "check-sidecar-ownership-failed",
            Self::SidecarShared { .. } => "sidecar-shared",
            Self::FileShared { .. } => "file-shared",
            Self::NotRegularFile { .. } => "not-regular-file",
            Self::FileMissing { .. } => "file-missing",
            Self::FileInaccessible { .. } => "file-inaccessible",
            Self::CheckSharedFailed { .. } => "check-shared-failed",
            Self::DuplicatePathInPlan { .. } => "duplicate-path-in-plan",
            Self::SameFileCheckFailed { .. } => "same-file-check-failed",
            Self::Raw(_) => "raw",
        }
    }

    /// The primary raw path payload, where the variant carries one.
    pub fn path(&self) -> Option<&Path> {
        match self {
            Self::MoveFailed { path, .. }
            | Self::InspectSidecarsFailed { path, .. }
            | Self::CheckSidecarOwnershipFailed { path, .. }
            | Self::FileShared { path, .. }
            | Self::NotRegularFile { path }
            | Self::FileMissing { path }
            | Self::FileInaccessible { path, .. }
            | Self::CheckSharedFailed { path, .. }
            | Self::DuplicatePathInPlan { path } => Some(path),
            Self::SidecarCatalogedAsPhoto { sidecar, .. }
            | Self::CheckSidecarCatalogedFailed { sidecar, .. }
            | Self::SidecarShared { sidecar, .. } => Some(sidecar),
            Self::SameFileCheckFailed { first, .. } => Some(first),
            _ => None,
        }
    }

    /// The secondary raw path payload, where the variant carries one.
    pub fn other(&self) -> Option<&Path> {
        match self {
            Self::SidecarCatalogedAsPhoto { photo, .. } => Some(photo),
            Self::SidecarShared { other, .. } => Some(other),
            Self::FileShared { other, .. } => Some(other),
            Self::SameFileCheckFailed { second, .. } => Some(second),
            _ => None,
        }
    }

    /// The raw catalog ID payload, only for the `FileShared` case.
    pub fn catalog_id(&self) -> Option<&str> {
        match self {
            Self::FileShared { catalog_id, .. } => Some(catalog_id),
            _ => None,
        }
    }

    /// The raw error diagnostic, where the variant carries one.
    pub fn error(&self) -> Option<&str> {
        match self {
            Self::RefreshFailed { error }
            | Self::RecheckPhotoFailed { error }
            | Self::RecheckCatalogFailed { error }
            | Self::MoveFailed { error, .. }
            | Self::CatalogRemoveFailed { error }
            | Self::CompareCompanionFailed { error }
            | Self::InspectSidecarsFailed { error, .. }
            | Self::CheckSidecarCatalogedFailed { error, .. }
            | Self::CheckSidecarOwnershipFailed { error, .. }
            | Self::FileInaccessible { error, .. }
            | Self::CheckSharedFailed { error, .. }
            | Self::SameFileCheckFailed { error, .. } => Some(error),
            _ => None,
        }
    }

    /// The raw diagnostic text, only for the `Raw` case.
    pub fn raw_text(&self) -> Option<&str> {
        match self {
            Self::Raw(text) => Some(text),
            _ => None,
        }
    }
}

impl fmt::Display for TrashProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RefreshFailed { error } => write!(
                f,
                "Files were moved, but refreshing the library failed: {error}"
            ),
            Self::RecheckPhotoFailed { error } => {
                write!(f, "Could not recheck the photo before processing: {error}")
            }
            Self::ChangedBeforeProcessing => write!(
                f,
                "The catalog or files changed before processing. Its entries were kept; retry \
                 the trash action"
            ),
            Self::CatalogChangedDuringMove => write!(
                f,
                "The catalog changed while files were being moved. Its entries were kept; no \
                 further files were moved"
            ),
            Self::RecheckCatalogFailed { error } => write!(
                f,
                "Could not recheck the catalog while files were being moved: {error}. Its \
                 entries were kept; no further files were moved"
            ),
            Self::MoveFailed { path, error } => {
                write!(f, "Could not move {} to the trash: {error}", path.display())
            }
            Self::CatalogChangedRetry => write!(
                f,
                "The catalog changed while files were being moved. Its entries were kept; retry \
                 the trash action"
            ),
            Self::CatalogRemoveFailed { error } => write!(
                f,
                "Files were moved to the trash, but removing the catalog entries failed: {error}"
            ),
            Self::SameFileAsCompanion => {
                write!(f, "The original and its companion are the same file")
            }
            Self::CompareCompanionFailed { error } => {
                write!(
                    f,
                    "Could not compare the original and its companion: {error}"
                )
            }
            Self::InspectSidecarsFailed { path, error } => write!(
                f,
                "Could not inspect sidecars for {}: {error}",
                path.display()
            ),
            Self::SidecarCatalogedAsPhoto { sidecar, photo } => write!(
                f,
                "Sidecar {} is also cataloged as photo {}",
                sidecar.display(),
                photo.display()
            ),
            Self::CheckSidecarCatalogedFailed { sidecar, error } => write!(
                f,
                "Could not check whether sidecar {} is cataloged: {error}",
                sidecar.display()
            ),
            Self::CheckSidecarOwnershipFailed { path, error } => write!(
                f,
                "Could not check sidecar ownership for {}: {error}",
                path.display()
            ),
            Self::SidecarShared { sidecar, other } => write!(
                f,
                "Sidecar {} is also used by {}; select every photo that shares it",
                sidecar.display(),
                other.display()
            ),
            Self::FileShared {
                path,
                other,
                catalog_id,
            } => write!(
                f,
                "{} is also used by {} (catalog ID {}). Select every virtual copy and reference \
                 before moving it to trash",
                path.display(),
                other.display(),
                catalog_id
            ),
            Self::NotRegularFile { path } => {
                write!(f, "{} is not a regular file", path.display())
            }
            Self::FileMissing { path } => write!(f, "{} is missing", path.display()),
            Self::FileInaccessible { path, error } => {
                write!(f, "{} cannot be accessed: {error}", path.display())
            }
            Self::CheckSharedFailed { path, error } => write!(
                f,
                "Could not check whether {} is shared: {error}",
                path.display()
            ),
            Self::DuplicatePathInPlan { path } => write!(
                f,
                "{} has more than one path in the delete plan; no file was moved for the \
                 affected units",
                path.display()
            ),
            Self::SameFileCheckFailed {
                first,
                second,
                error,
            } => write!(
                f,
                "Could not check whether {} and {} are the same file: {error}; no file was moved \
                 for the affected units",
                first.display(),
                second.display()
            ),
            Self::Raw(text) => write!(f, "{text}"),
        }
    }
}

/// The operating-system operation used by the trash workflow.
///
/// Keeping this behind a trait lets tests inject failures without touching the
/// real trash and lets a maintained backend replace the current crate later.
pub trait TrashMover {
    fn move_to_trash(&self, path: &Path) -> std::io::Result<()>;
}

/// Move files with the cross-platform `trash` crate.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemTrash;

impl TrashMover for SystemTrash {
    fn move_to_trash(&self, path: &Path) -> std::io::Result<()> {
        trash::delete(path).map_err(std::io::Error::other)
    }
}

/// The result of one confirmed trash action.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TrashReport {
    /// Catalog entries removed after all files of their unit reached trash.
    pub removed: Vec<ImageId>,
    /// Files successfully moved, including files of a later catalog failure.
    pub moved_files: usize,
    /// Blocked or failed deletion units, in selection order.
    pub failed: Vec<TrashFailure>,
    /// A refresh failure after files moved. The report is still returned so the
    /// frontend can clean up and show every partial result.
    pub refresh_error: Option<TrashProblem>,
}

/// One photo/original that could not be completely processed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrashFailure {
    /// Catalog entries that remain because this unit did not complete.
    pub ids: Vec<ImageId>,
    /// The original path of the unit.
    pub path: PathBuf,
    /// Why the unit could not be completely processed.
    pub reason: TrashProblem,
    /// Files already moved before the failure. These cannot be rolled back.
    pub moved: Vec<PathBuf>,
}

#[derive(Debug, PartialEq, Eq)]
struct Unit {
    ids: Vec<ImageId>,
    path: PathBuf,
    companion: Option<PathBuf>,
    /// Existing files in move order. The original is always last.
    files: Vec<PathBuf>,
    problem: Option<TrashProblem>,
}

impl Unit {
    fn blocked(path: PathBuf, ids: Vec<ImageId>, reason: TrashProblem) -> Self {
        Self {
            ids,
            path,
            companion: None,
            files: Vec::new(),
            problem: Some(reason),
        }
    }

    fn failure(&self, reason: TrashProblem, moved: Vec<PathBuf>) -> TrashFailure {
        TrashFailure {
            ids: self.ids.clone(),
            path: self.path.clone(),
            reason,
            moved,
        }
    }
}

impl Library {
    /// Move selected photos and their companions to the OS trash.
    ///
    /// The confirmation belongs to the frontend. This method performs the
    /// safety checks and returns partial failures instead of hiding them.
    pub fn move_photos_to_trash(
        &mut self,
        catalog: &Catalog,
        ids: &[ImageId],
        mover: &impl TrashMover,
    ) -> Result<TrashReport, ServiceError> {
        let mut report = move_units_to_trash(catalog, ids, mover)?;
        if report.moved_files > 0 {
            // No older step may restore a catalog row whose file is now gone.
            self.clear_undo(catalog);
            if let Err(e) = self.reload(catalog) {
                report.refresh_error = Some(TrashProblem::RefreshFailed {
                    error: e.to_string(),
                });
            }
        }
        Ok(report)
    }
}

/// Like [`Library::move_photos_to_trash`], for callers that have no library in memory.
pub(crate) fn move_units_to_trash(
    catalog: &Catalog,
    ids: &[ImageId],
    mover: &(impl TrashMover + ?Sized),
) -> Result<TrashReport, ServiceError> {
    // Planning the whole batch first ensures a shared-reference or preflight
    // problem never leaves a later unit unexamined after earlier moves.
    let (units, _) = plan(catalog, ids)?;
    let mut report = TrashReport::default();
    for unit in units {
        if let Some(problem) = unit.problem.clone() {
            report.failed.push(unit.failure(problem, Vec::new()));
            continue;
        }

        // Replan this unit against a fresh catalog snapshot and the current
        // filesystem. This covers sidecars and physical aliases as well as the
        // original and companion. The same snapshot is checked again in the
        // commit transaction after the files have moved.
        let (current, expected_references) = match plan(catalog, &unit.ids) {
            Ok(planned) => planned,
            Err(error) => {
                let reason = TrashProblem::RecheckPhotoFailed {
                    error: error.to_string(),
                };
                report.failed.push(unit.failure(reason, Vec::new()));
                continue;
            }
        };
        if current.len() != 1 || current[0] != unit {
            let reason = current
                .first()
                .and_then(|current| current.problem.clone())
                .unwrap_or(TrashProblem::ChangedBeforeProcessing);
            report.failed.push(unit.failure(reason, Vec::new()));
            continue;
        }

        let mut moved = Vec::new();
        let mut problem = None;
        for path in &unit.files {
            match catalog.file_references_unchanged(&expected_references) {
                Ok(true) => {}
                Ok(false) => {
                    problem = Some(TrashProblem::CatalogChangedDuringMove);
                    break;
                }
                Err(error) => {
                    problem = Some(TrashProblem::RecheckCatalogFailed {
                        error: error.to_string(),
                    });
                    break;
                }
            }
            if let Err(e) = mover.move_to_trash(path) {
                problem = Some(TrashProblem::MoveFailed {
                    path: path.clone(),
                    error: e.to_string(),
                });
                break;
            }
            moved.push(path.clone());
        }
        report.moved_files += moved.len();
        if let Some(problem) = problem {
            report.failed.push(unit.failure(problem, moved));
            continue;
        }
        match catalog.delete_images_if_unchanged(
            &unit.ids,
            &unit.path,
            unit.companion.as_deref(),
            &expected_references,
        ) {
            Ok(true) => report.removed.extend(unit.ids.iter().copied()),
            Ok(false) => {
                let reason = TrashProblem::CatalogChangedRetry;
                report.failed.push(unit.failure(reason, moved));
            }
            Err(e) => {
                let reason = TrashProblem::CatalogRemoveFailed {
                    error: e.to_string(),
                };
                report.failed.push(unit.failure(reason, moved));
            }
        }
    }
    Ok(report)
}

fn plan(catalog: &Catalog, ids: &[ImageId]) -> Result<(Vec<Unit>, Vec<ImageRef>), ServiceError> {
    if ids.is_empty() {
        return Ok((Vec::new(), Vec::new()));
    }
    let all = catalog.list_images()?;
    let mut seen = HashSet::new();
    let mut groups: Vec<(ImageRef, Vec<ImageId>)> = Vec::new();
    for id in ids {
        if !seen.insert(*id) {
            continue;
        }
        let image = all
            .iter()
            .find(|image| image.id == *id)
            .cloned()
            .ok_or_else(|| CatalogError::ImageNotFound(id.to_string()))?;
        if let Some((_, group)) = groups
            .iter_mut()
            .find(|(known, _)| known.path == image.path)
        {
            group.push(*id);
        } else {
            groups.push((image, vec![*id]));
        }
    }
    let mut units: Vec<Unit> = groups
        .into_iter()
        .map(|(image, ids)| plan_unit(image, ids, &all))
        .collect();
    block_shared_files(&mut units);
    Ok((units, all))
}

fn plan_unit(image: ImageRef, ids: Vec<ImageId>, all: &[ImageRef]) -> Unit {
    let path = image.path.clone();
    let companion = image.companion.clone();
    let primary: Vec<PathBuf> = std::iter::once(path.clone())
        .chain(companion.clone())
        .collect();
    for file in &primary {
        if let Err(reason) = accessible_file(file) {
            return Unit::blocked(path, ids, reason);
        }
    }
    for file in &primary {
        match outside_reference(file, &ids, all) {
            Ok(Some(other)) => return Unit::blocked(path, ids, shared_reason(file, other)),
            Ok(None) => {}
            Err(error) => {
                return Unit::blocked(
                    path,
                    ids,
                    TrashProblem::CheckSharedFailed {
                        path: file.clone(),
                        error: error.to_string(),
                    },
                );
            }
        }
    }
    if let Some(other) = companion.as_deref() {
        match same_path(other, &path) {
            Ok(true) => {
                return Unit::blocked(path, ids, TrashProblem::SameFileAsCompanion);
            }
            Ok(false) => {}
            Err(error) => {
                return Unit::blocked(
                    path,
                    ids,
                    TrashProblem::CompareCompanionFailed {
                        error: error.to_string(),
                    },
                );
            }
        }
    }

    let mut files = Vec::new();
    for photo in std::iter::once(&image.path).chain(companion.iter()) {
        let sidecar_paths = match sidecar::find_all(photo) {
            Ok(paths) => paths,
            Err(error) => {
                return Unit::blocked(
                    path,
                    ids,
                    TrashProblem::InspectSidecarsFailed {
                        path: photo.clone(),
                        error: error.to_string(),
                    },
                );
            }
        };
        for sidecar_path in sidecar_paths {
            for other in all {
                match references(other, &sidecar_path) {
                    Ok(true) => {
                        return Unit::blocked(
                            path,
                            ids,
                            TrashProblem::SidecarCatalogedAsPhoto {
                                sidecar: sidecar_path.clone(),
                                photo: other.path.clone(),
                            },
                        );
                    }
                    Ok(false) => {}
                    Err(error) => {
                        return Unit::blocked(
                            path,
                            ids,
                            TrashProblem::CheckSidecarCatalogedFailed {
                                sidecar: sidecar_path.clone(),
                                error: error.to_string(),
                            },
                        );
                    }
                }
            }
            let other = match shared_sidecar(&sidecar_path, &primary, all) {
                Ok(other) => other,
                Err(error) => {
                    return Unit::blocked(
                        path,
                        ids,
                        TrashProblem::CheckSidecarOwnershipFailed {
                            path: photo.clone(),
                            error: error.to_string(),
                        },
                    );
                }
            };
            if let Some(other) = other {
                return Unit::blocked(
                    path,
                    ids,
                    TrashProblem::SidecarShared {
                        sidecar: sidecar_path.clone(),
                        other,
                    },
                );
            }
            push_unique(&mut files, sidecar_path);
        }
    }
    if let Some(companion) = companion {
        push_unique(&mut files, companion);
    }
    // Keep the primary original available until every other file succeeded.
    push_unique(&mut files, path.clone());
    Unit {
        ids,
        path,
        companion: image.companion.clone(),
        files,
        problem: None,
    }
}

/// Find another original/companion in any folder that discovers this sidecar.
/// The current unit's own files are excluded; virtual copies of them have
/// already been checked as shared primary files. Physical identity catches
/// cross-directory symlink and case aliases.
fn shared_sidecar(
    path: &Path,
    primary: &[PathBuf],
    all: &[ImageRef],
) -> std::io::Result<Option<PathBuf>> {
    for photo in all
        .iter()
        .flat_map(|image| std::iter::once(&image.path).chain(image.companion.iter()))
    {
        let mut is_own = false;
        for own in primary {
            if same_path(own, photo)? {
                is_own = true;
                break;
            }
        }
        if is_own {
            continue;
        }
        for owned in sidecar::find_all(photo)? {
            if same_path(&owned, path)? {
                return Ok(Some(photo.clone()));
            }
        }
    }
    Ok(None)
}

fn outside_reference<'a>(
    path: &Path,
    ids: &[ImageId],
    all: &'a [ImageRef],
) -> std::io::Result<Option<&'a ImageRef>> {
    for other in all {
        if !ids.contains(&other.id) && references(other, path)? {
            return Ok(Some(other));
        }
    }
    Ok(None)
}

fn references(image: &ImageRef, path: &Path) -> std::io::Result<bool> {
    // Exact stored paths remain authoritative even if another path is missing.
    if image.path == path || image.companion.as_deref() == Some(path) {
        return Ok(true);
    }
    if same_path(&image.path, path)? {
        return Ok(true);
    }
    if let Some(companion) = image.companion.as_deref()
        && same_path(companion, path)?
    {
        return Ok(true);
    }
    Ok(false)
}

fn shared_reason(path: &Path, other: &ImageRef) -> TrashProblem {
    TrashProblem::FileShared {
        path: path.to_path_buf(),
        other: other.path.clone(),
        catalog_id: other.id.to_string(),
    }
}

fn accessible_file(path: &Path) -> Result<(), TrashProblem> {
    match std::fs::metadata(path) {
        Ok(metadata) if metadata.is_file() => Ok(()),
        Ok(_) => Err(TrashProblem::NotRegularFile {
            path: path.to_path_buf(),
        }),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Err(TrashProblem::FileMissing {
            path: path.to_path_buf(),
        }),
        Err(e) => Err(TrashProblem::FileInaccessible {
            path: path.to_path_buf(),
            error: e.to_string(),
        }),
    }
}

fn push_unique(files: &mut Vec<PathBuf>, path: PathBuf) {
    // Deduplicate only the same directory entry. Distinct links to one inode
    // stay in the plan so the checker below rejects the ambiguity instead of
    // silently leaving one of the paths behind.
    if !files.iter().any(|old| old == &path) {
        files.push(path);
    }
}

/// Stored paths are the normal case, but physical identity also protects
/// symlinks, case aliases, and hard links owned by another catalog entry.
/// Inspection errors are returned so a destructive plan can fail closed.
fn same_path(a: &Path, b: &Path) -> std::io::Result<bool> {
    if a == b {
        Ok(true)
    } else {
        same_file::is_same_file(a, b)
    }
}

/// A sidecar can be discovered for two different originals. Block both units
/// rather than moving a shared file twice or making their outcomes dependent on
/// selection order. An identity error blocks both units as well.
fn block_shared_files(units: &mut [Unit]) {
    let mut claims: Vec<(PathBuf, usize)> = Vec::new();
    for index in 0..units.len() {
        if units[index].problem.is_some() {
            continue;
        }
        'paths: for path in units[index].files.clone() {
            for (claimed, owner) in &claims {
                let owner = *owner;
                match same_path(claimed, &path) {
                    Ok(true) => {
                        let reason = TrashProblem::DuplicatePathInPlan { path: path.clone() };
                        set_problem(&mut units[index], reason.clone());
                        set_problem(&mut units[owner], reason);
                        break 'paths;
                    }
                    Ok(false) => {}
                    Err(error) => {
                        let reason = TrashProblem::SameFileCheckFailed {
                            first: claimed.clone(),
                            second: path.clone(),
                            error: error.to_string(),
                        };
                        set_problem(&mut units[index], reason.clone());
                        set_problem(&mut units[owner], reason);
                        break 'paths;
                    }
                }
            }
            claims.push((path, index));
        }
    }
}

fn set_problem(unit: &mut Unit, reason: TrashProblem) {
    if unit.problem.is_none() {
        unit.problem = Some(reason);
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use lumenark_catalog::Companion;
    use lumenark_core::ImageFormat;

    use super::*;

    struct FakeTrash {
        dir: PathBuf,
        fail: RefCell<Option<PathBuf>>,
        on_first_move: RefCell<Option<Box<dyn Fn()>>>,
    }

    impl FakeTrash {
        fn new(root: &Path) -> Self {
            let dir = root.join("fake-trash");
            std::fs::create_dir(&dir).unwrap();
            Self {
                dir,
                fail: RefCell::new(None),
                on_first_move: RefCell::new(None),
            }
        }

        fn on_first_move(&self, callback: impl Fn() + 'static) {
            *self.on_first_move.borrow_mut() = Some(Box::new(callback));
        }

        fn fail_on(&self, path: &Path) {
            *self.fail.borrow_mut() = Some(path.to_path_buf());
        }

        fn contains(&self, path: &Path) -> bool {
            path.file_name()
                .is_some_and(|name| self.dir.join(name).is_file())
        }
    }

    impl TrashMover for FakeTrash {
        fn move_to_trash(&self, path: &Path) -> std::io::Result<()> {
            if self.fail.borrow().as_deref() == Some(path) {
                return Err(std::io::Error::other("injected trash failure"));
            }
            if let Some(callback) = self.on_first_move.borrow_mut().take() {
                callback();
            }
            let name = path.file_name().ok_or_else(|| {
                std::io::Error::new(std::io::ErrorKind::InvalidInput, "missing filename")
            })?;
            std::fs::rename(path, self.dir.join(name))?;
            Ok(())
        }
    }

    struct Setup {
        dir: tempfile::TempDir,
        catalog: Catalog,
        trash: FakeTrash,
    }

    impl Setup {
        fn new() -> Self {
            Self::with_catalog(tempfile::tempdir().unwrap(), None)
        }

        fn file_backed() -> Self {
            Self::with_catalog(tempfile::tempdir().unwrap(), Some("test.lumcat"))
        }

        fn with_catalog(dir: tempfile::TempDir, file: Option<&str>) -> Self {
            let catalog = match file {
                Some(name) => Catalog::create(&dir.path().join(name)).unwrap(),
                None => Catalog::in_memory().unwrap(),
            };
            let trash = FakeTrash::new(dir.path());
            Self {
                dir,
                catalog,
                trash,
            }
        }

        fn path(&self, name: &str) -> PathBuf {
            self.dir.path().join(name)
        }

        fn photo(&self, name: &str, format: ImageFormat) -> ImageRef {
            self.photo_at(self.path(name), format)
        }

        fn photo_at(&self, path: PathBuf, format: ImageFormat) -> ImageRef {
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent).unwrap();
            }
            std::fs::write(&path, "photo").unwrap();
            let image = ImageRef::new(path, 6, 4, format, "hash".into());
            self.catalog.insert_image(&image).unwrap();
            image
        }

        fn pair(&self, stem: &str) -> ImageId {
            let raw = self.photo(&format!("{stem}.cr3"), ImageFormat::Cr3);
            let jpeg = self.path(&format!("{stem}.jpg"));
            std::fs::write(&jpeg, "jpeg").unwrap();
            self.catalog
                .set_companion(
                    &raw.path,
                    &Companion {
                        path: jpeg,
                        file_hash: "jpeg".into(),
                    },
                )
                .unwrap();
            raw.id
        }

        fn sidecar(&self, name: &str) -> PathBuf {
            let path = self.path(name);
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent).unwrap();
            }
            std::fs::write(&path, "xmp").unwrap();
            path
        }

        fn library(&self) -> Library {
            Library::load(&self.catalog).unwrap()
        }

        fn move_photos(&self, library: &mut Library, ids: &[ImageId]) -> TrashReport {
            library
                .move_photos_to_trash(&self.catalog, ids, &self.trash)
                .unwrap()
        }
    }

    #[test]
    fn moves_pair_and_both_sidecar_naming_conventions() {
        let setup = Setup::new();
        let id = setup.pair("a");
        let paths = [
            setup.path("a.cr3"),
            setup.path("a.jpg"),
            setup.sidecar("a.cr3.xmp"),
            setup.sidecar("a.xmp"),
            setup.sidecar("a.jpg.xmp"),
        ];
        let mut library = setup.library();
        let report = setup.move_photos(&mut library, &[id]);
        assert_eq!(report.removed, [id]);
        assert_eq!(report.moved_files, paths.len());
        assert!(report.failed.is_empty());
        for path in paths {
            assert!(!path.exists(), "{} still exists", path.display());
            assert!(setup.trash.contains(&path));
        }
        assert_eq!(setup.catalog.count().unwrap(), 0);
        assert!(library.image(id).is_none());
    }

    #[test]
    fn moves_short_sidecar_of_a_jpeg() {
        let setup = Setup::new();
        let image = setup.photo("b.jpg", ImageFormat::Jpeg);
        let sidecar = setup.sidecar("b.xmp");
        let mut library = setup.library();
        let report = setup.move_photos(&mut library, &[image.id]);
        assert_eq!(report.moved_files, 2);
        assert!(!image.path.exists());
        assert!(!sidecar.exists());
    }

    #[test]
    fn shared_virtual_copy_blocks_until_all_are_selected() {
        let setup = Setup::new();
        let image = setup.photo("a.jpg", ImageFormat::Jpeg);
        let copy = setup.catalog.create_variant(image.id).unwrap();
        let mut library = setup.library();
        let report = setup.move_photos(&mut library, &[image.id]);
        assert!(report.removed.is_empty());
        assert_eq!(report.moved_files, 0);
        assert_eq!(report.failed.len(), 1);
        assert!(report.failed[0].reason.to_string().contains("Select every"));
        assert!(image.path.exists());
        assert_eq!(setup.catalog.count().unwrap(), 2);

        let report = setup.move_photos(&mut library, &[image.id, copy.id]);
        assert_eq!(report.removed, [image.id, copy.id]);
        assert!(report.failed.is_empty());
        assert!(!image.path.exists());
        assert_eq!(setup.catalog.count().unwrap(), 0);
    }

    #[test]
    fn uncombined_raw_and_jpeg_are_not_inferred_as_a_pair() {
        let setup = Setup::new();
        let raw = setup.photo("a.cr3", ImageFormat::Cr3);
        let jpeg = setup.photo("a.jpg", ImageFormat::Jpeg);
        setup.sidecar("a.xmp");
        let mut library = setup.library();
        let report = setup.move_photos(&mut library, &[raw.id]);
        assert_eq!(report.removed, [raw.id]);
        assert!(jpeg.path.exists());
        assert!(setup.catalog.image(jpeg.id).is_ok());
    }

    #[test]
    fn sidecar_shared_with_an_unselected_photo_blocks() {
        let setup = Setup::new();
        let first = setup.photo("a.cr3", ImageFormat::Cr3);
        let second = setup.photo("a.nef", ImageFormat::Nef);
        let sidecar = setup.sidecar("a.xmp");
        let mut library = setup.library();
        let report = setup.move_photos(&mut library, &[first.id]);
        assert!(report.removed.is_empty());
        assert_eq!(report.moved_files, 0);
        assert_eq!(report.failed.len(), 1);
        assert!(report.failed[0].reason.to_string().contains("also used"));
        assert!(first.path.exists());
        assert!(second.path.exists());
        assert!(sidecar.exists());
        assert_eq!(setup.catalog.count().unwrap(), 2);
    }

    #[cfg(unix)]
    #[test]
    fn linked_sidecar_and_original_are_blocked_not_deduplicated() {
        let setup = Setup::new();
        let image = setup.photo("a.jpg", ImageFormat::Jpeg);
        let sidecar = setup.path("a.jpg.xmp");
        std::fs::hard_link(&image.path, &sidecar).unwrap();
        let mut library = setup.library();
        let report = setup.move_photos(&mut library, &[image.id]);
        assert!(report.removed.is_empty());
        assert_eq!(report.moved_files, 0);
        assert_eq!(report.failed.len(), 1);
        assert!(report.failed[0].reason.to_string().contains("Sidecar"));
        assert!(image.path.exists());
        assert!(sidecar.exists());
        assert!(setup.catalog.image(image.id).is_ok());
    }

    #[cfg(unix)]
    #[test]
    fn hard_linked_sidecar_paths_are_blocked_not_deduplicated() {
        let setup = Setup::new();
        let image = setup.photo("a.cr3", ImageFormat::Cr3);
        let long = setup.sidecar("a.cr3.xmp");
        let short = setup.path("a.xmp");
        std::fs::hard_link(&long, &short).unwrap();
        let mut library = setup.library();

        let report = setup.move_photos(&mut library, &[image.id]);

        assert!(report.removed.is_empty());
        assert_eq!(report.moved_files, 0);
        assert_eq!(report.failed.len(), 1);
        assert!(
            report.failed[0]
                .reason
                .to_string()
                .contains("more than one path")
        );
        assert!(long.exists());
        assert!(short.exists());
        assert!(setup.catalog.image(image.id).is_ok());
    }

    // macOS does not allow such names.
    #[cfg(all(unix, not(target_os = "macos")))]
    #[test]
    fn non_utf8_names_do_not_collapse_through_lossy_case_matching() {
        use std::ffi::OsString;
        use std::os::unix::ffi::OsStringExt;

        let setup = Setup::new();
        let image = setup.photo("a\u{FFFD}.jpg", ImageFormat::Jpeg);
        let sidecar = setup.sidecar("a\u{FFFD}.jpg.xmp");
        let mut unrelated_name = b"a".to_vec();
        unrelated_name.push(0xFF);
        unrelated_name.extend_from_slice(b".jpg.xmp");
        let unrelated = setup.dir.path().join(OsString::from_vec(unrelated_name));
        std::fs::write(&unrelated, "unrelated").unwrap();
        let mut library = setup.library();

        let report = setup.move_photos(&mut library, &[image.id]);

        assert_eq!(report.removed, [image.id]);
        assert_eq!(report.moved_files, 2);
        assert!(report.failed.is_empty());
        assert!(!sidecar.exists());
        assert!(
            unrelated.exists(),
            "an unrelated invalid-UTF-8 file was moved"
        );
    }

    #[cfg(unix)]
    #[test]
    fn physical_identity_inspection_errors_block_the_unit() {
        let setup = Setup::new();
        let image = setup.photo("a.jpg", ImageFormat::Jpeg);
        let looping = setup.path("loop.jpg");
        std::os::unix::fs::symlink(&looping, &looping).unwrap();
        let looping_image = ImageRef::new(
            looping.clone(),
            6,
            4,
            ImageFormat::Jpeg,
            "uninspectable alias".into(),
        );
        setup.catalog.insert_image(&looping_image).unwrap();
        let mut library = setup.library();

        let report = setup.move_photos(&mut library, &[image.id]);

        assert!(report.removed.is_empty());
        assert_eq!(report.moved_files, 0);
        assert_eq!(report.failed.len(), 1);
        assert!(
            report.failed[0]
                .reason
                .to_string()
                .contains("Could not check")
        );
        assert!(image.path.exists());
        assert_eq!(setup.catalog.count().unwrap(), 2);
    }

    #[cfg(unix)]
    #[test]
    fn symlinked_unselected_original_blocks() {
        let setup = Setup::new();
        let image = setup.photo("real.jpg", ImageFormat::Jpeg);
        let alias = setup.path("alias.jpg");
        std::os::unix::fs::symlink(&image.path, &alias).unwrap();
        let alias_image = ImageRef::new(alias.clone(), 6, 4, ImageFormat::Jpeg, "alias".into());
        setup.catalog.insert_image(&alias_image).unwrap();
        let mut library = setup.library();
        let report = setup.move_photos(&mut library, &[image.id]);
        assert!(report.removed.is_empty());
        assert_eq!(report.moved_files, 0);
        assert_eq!(report.failed.len(), 1);
        assert!(image.path.exists());
        assert!(alias.exists());
        assert_eq!(setup.catalog.count().unwrap(), 2);
    }

    #[cfg(unix)]
    #[test]
    fn cross_directory_sidecar_symlink_blocks() {
        let setup = Setup::new();
        let image = setup.photo_at(setup.path("real/a.jpg"), ImageFormat::Jpeg);
        let other = setup.photo_at(setup.path("other/a.jpg"), ImageFormat::Jpeg);
        let sidecar = setup.sidecar("real/a.jpg.xmp");
        let alias = setup.path("other/a.jpg.xmp");
        std::os::unix::fs::symlink(&sidecar, &alias).unwrap();
        let mut library = setup.library();
        let report = setup.move_photos(&mut library, &[image.id]);
        assert!(report.removed.is_empty());
        assert_eq!(report.moved_files, 0);
        assert_eq!(report.failed.len(), 1);
        assert!(image.path.exists());
        assert!(other.path.exists());
        assert!(sidecar.exists());
        assert!(alias.exists());
    }

    #[cfg(unix)]
    #[test]
    fn every_mixed_case_sidecar_is_moved() {
        let setup = Setup::new();
        let image = setup.photo("case.jpg", ImageFormat::Jpeg);
        // The second name is the same file on most disks of macOS, which ignore the case.
        let first = setup.sidecar("case.jpg.XmP");
        let second = setup.sidecar("case.jpg.xmp");
        let sidecars: Vec<_> = std::fs::read_dir(setup.dir.path())
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| crate::metadata::sidecar::is_sidecar(path))
            .collect();
        assert!(sidecars.contains(&first));
        if cfg!(target_os = "linux") {
            assert_eq!(sidecars.len(), 2);
        }
        let mut library = setup.library();
        let report = setup.move_photos(&mut library, &[image.id]);
        assert_eq!(report.removed, [image.id]);
        assert_eq!(report.moved_files, 1 + sidecars.len());
        assert!(report.failed.is_empty());
        assert!(!image.path.exists());
        assert!(!first.exists());
        assert!(!second.exists());
        for sidecar in &sidecars {
            assert!(setup.trash.contains(sidecar), "{}", sidecar.display());
        }
    }

    #[test]
    fn missing_original_blocks_before_any_move() {
        let setup = Setup::new();
        let image = setup.photo("a.jpg", ImageFormat::Jpeg);
        let sidecar = setup.sidecar("a.jpg.xmp");
        std::fs::remove_file(&image.path).unwrap();
        let mut library = setup.library();
        let report = setup.move_photos(&mut library, &[image.id]);
        assert_eq!(report.moved_files, 0);
        assert_eq!(report.failed.len(), 1);
        assert!(report.failed[0].reason.to_string().contains("missing"));
        assert!(sidecar.exists());
        assert!(setup.catalog.image(image.id).is_ok());
    }

    #[test]
    fn missing_companion_blocks_the_original() {
        let setup = Setup::new();
        let id = setup.pair("a");
        let image = setup.catalog.image(id).unwrap();
        let companion = image.companion.clone().unwrap();
        std::fs::remove_file(companion).unwrap();
        let mut library = setup.library();
        let report = setup.move_photos(&mut library, &[id]);
        assert_eq!(report.moved_files, 0);
        assert!(image.path.exists());
        assert!(setup.catalog.image(id).is_ok());
    }

    #[test]
    fn partial_failure_preserves_failed_catalog_entry_and_continues() {
        let setup = Setup::new();
        let first = setup.photo("a.jpg", ImageFormat::Jpeg);
        let second = setup.photo("b.jpg", ImageFormat::Jpeg);
        let sidecar = setup.sidecar("a.jpg.xmp");
        setup.trash.fail_on(&first.path);
        let mut library = setup.library();
        let report = setup.move_photos(&mut library, &[first.id, second.id]);
        assert_eq!(report.removed, [second.id]);
        assert_eq!(report.failed.len(), 1);
        assert_eq!(
            report.failed[0].moved.as_slice(),
            std::slice::from_ref(&sidecar)
        );
        assert!(first.path.exists());
        assert!(!sidecar.exists());
        assert!(!second.path.exists());
        assert!(setup.catalog.image(first.id).is_ok());
        assert!(setup.catalog.image(second.id).is_err());
    }

    #[test]
    fn companion_added_during_move_is_not_falsely_committed() {
        let setup = Setup::file_backed();
        let image = setup.photo("a.cr3", ImageFormat::Cr3);
        let jpeg = setup.path("a.jpg");
        std::fs::write(&jpeg, "jpeg").unwrap();
        let catalog_path = setup.catalog.path().to_path_buf();
        let raw_path = image.path.clone();
        let companion_path = jpeg.clone();
        setup.trash.on_first_move(move || {
            let catalog = Catalog::open(&catalog_path).unwrap();
            catalog
                .set_companion(
                    &raw_path,
                    &Companion {
                        path: companion_path.clone(),
                        file_hash: "jpeg".into(),
                    },
                )
                .unwrap();
        });
        let mut library = setup.library();
        let report = setup.move_photos(&mut library, &[image.id]);
        assert!(report.removed.is_empty());
        assert_eq!(report.moved_files, 1);
        assert_eq!(report.failed.len(), 1);
        assert!(
            report.failed[0]
                .reason
                .to_string()
                .contains("catalog changed")
        );
        assert!(setup.catalog.image(image.id).unwrap().companion.is_some());
        assert!(jpeg.exists());
    }

    #[test]
    fn outside_companion_added_during_move_is_not_falsely_committed() {
        let setup = Setup::file_backed();
        let image = setup.photo("a.jpg", ImageFormat::Jpeg);
        let other = setup.photo("b.jpg", ImageFormat::Jpeg);
        let catalog_path = setup.catalog.path().to_path_buf();
        let original_path = image.path.clone();
        let other_path = other.path.clone();
        setup.trash.on_first_move(move || {
            let catalog = Catalog::open(&catalog_path).unwrap();
            catalog
                .set_companion(
                    &other_path,
                    &Companion {
                        path: original_path.clone(),
                        file_hash: "new outside owner".into(),
                    },
                )
                .unwrap();
        });
        let mut library = setup.library();

        let report = setup.move_photos(&mut library, &[image.id]);

        assert!(report.removed.is_empty());
        assert_eq!(report.moved_files, 1);
        assert_eq!(report.failed.len(), 1);
        assert!(
            report.failed[0]
                .reason
                .to_string()
                .contains("catalog changed")
        );
        assert!(setup.catalog.image(image.id).is_ok());
        assert_eq!(
            setup.catalog.image(other.id).unwrap().companion,
            Some(image.path.clone())
        );
    }

    #[test]
    fn sidecar_owner_added_during_move_is_not_falsely_committed() {
        let setup = Setup::file_backed();
        let image = setup.photo("a.jpg", ImageFormat::Jpeg);
        let sidecar = setup.sidecar("a.jpg.xmp");
        let owner = ImageRef::new(
            sidecar.clone(),
            6,
            4,
            ImageFormat::Jpeg,
            "new sidecar owner".into(),
        );
        let owner_id = owner.id;
        let catalog_path = setup.catalog.path().to_path_buf();
        setup.trash.on_first_move(move || {
            let catalog = Catalog::open(&catalog_path).unwrap();
            catalog.insert_image(&owner).unwrap();
        });
        let mut library = setup.library();

        let report = setup.move_photos(&mut library, &[image.id]);

        assert!(report.removed.is_empty());
        assert_eq!(report.moved_files, 1);
        assert_eq!(report.failed.len(), 1);
        assert!(
            report.failed[0]
                .reason
                .to_string()
                .contains("catalog changed")
        );
        assert!(setup.catalog.image(image.id).is_ok());
        assert!(setup.catalog.image(owner_id).is_ok());
    }

    #[test]
    fn catalog_failure_after_moves_is_reported() {
        let setup = Setup::file_backed();
        let image = setup.photo("a.jpg", ImageFormat::Jpeg);
        let connection = rusqlite::Connection::open(setup.catalog.path()).unwrap();
        connection
            .execute_batch(
                r#"CREATE TRIGGER reject_delete BEFORE DELETE ON images BEGIN
                 SELECT RAISE(FAIL, 'injected catalog failure'); END;"#,
            )
            .unwrap();
        drop(connection);
        let mut library = setup.library();
        let report = setup.move_photos(&mut library, &[image.id]);
        assert!(report.removed.is_empty());
        assert_eq!(report.moved_files, 1);
        assert_eq!(report.failed.len(), 1);
        assert!(report.failed[0].reason.to_string().contains("catalog"));
        assert_eq!(
            report.failed[0].moved.as_slice(),
            std::slice::from_ref(&image.path)
        );
        assert!(!image.path.exists());
        assert!(setup.catalog.image(image.id).is_ok());
    }

    #[test]
    fn successful_move_clears_old_undo_and_redo() {
        let setup = Setup::new();
        let image = setup.photo("a.jpg", ImageFormat::Jpeg);
        let mut library = setup.library();
        library.set_rating(&setup.catalog, &[image.id], 4).unwrap();
        assert!(library.kind_of_undo().is_some());
        let report = setup.move_photos(&mut library, &[image.id]);
        assert_eq!(report.removed, [image.id]);
        assert!(library.kind_of_undo().is_none());
        assert!(library.kind_of_redo().is_none());
    }

    #[test]
    fn trash_problem_display_is_byte_identical_to_previous_english() {
        let path = PathBuf::from("/photos/a.jpg");
        let other = PathBuf::from("/photos/b.jpg");
        let sidecar = PathBuf::from("/photos/a.jpg.xmp");
        let cases: Vec<(TrashProblem, String)> = vec![
            (
                TrashProblem::RefreshFailed {
                    error: "db locked".into(),
                },
                "Files were moved, but refreshing the library failed: db locked".into(),
            ),
            (
                TrashProblem::RecheckPhotoFailed {
                    error: "db locked".into(),
                },
                "Could not recheck the photo before processing: db locked".into(),
            ),
            (
                TrashProblem::ChangedBeforeProcessing,
                "The catalog or files changed before processing. Its entries were kept; retry the trash action".into(),
            ),
            (
                TrashProblem::CatalogChangedDuringMove,
                "The catalog changed while files were being moved. Its entries were kept; no further files were moved".into(),
            ),
            (
                TrashProblem::RecheckCatalogFailed {
                    error: "db locked".into(),
                },
                "Could not recheck the catalog while files were being moved: db locked. Its entries were kept; no further files were moved".into(),
            ),
            (
                TrashProblem::MoveFailed {
                    path: path.clone(),
                    error: "permission denied".into(),
                },
                "Could not move /photos/a.jpg to the trash: permission denied".into(),
            ),
            (
                TrashProblem::CatalogChangedRetry,
                "The catalog changed while files were being moved. Its entries were kept; retry the trash action".into(),
            ),
            (
                TrashProblem::CatalogRemoveFailed {
                    error: "db locked".into(),
                },
                "Files were moved to the trash, but removing the catalog entries failed: db locked".into(),
            ),
            (
                TrashProblem::SameFileAsCompanion,
                "The original and its companion are the same file".into(),
            ),
            (
                TrashProblem::CompareCompanionFailed {
                    error: "io error".into(),
                },
                "Could not compare the original and its companion: io error".into(),
            ),
            (
                TrashProblem::InspectSidecarsFailed {
                    path: path.clone(),
                    error: "io error".into(),
                },
                "Could not inspect sidecars for /photos/a.jpg: io error".into(),
            ),
            (
                TrashProblem::SidecarCatalogedAsPhoto {
                    sidecar: sidecar.clone(),
                    photo: other.clone(),
                },
                "Sidecar /photos/a.jpg.xmp is also cataloged as photo /photos/b.jpg".into(),
            ),
            (
                TrashProblem::CheckSidecarCatalogedFailed {
                    sidecar: sidecar.clone(),
                    error: "io error".into(),
                },
                "Could not check whether sidecar /photos/a.jpg.xmp is cataloged: io error".into(),
            ),
            (
                TrashProblem::CheckSidecarOwnershipFailed {
                    path: path.clone(),
                    error: "io error".into(),
                },
                "Could not check sidecar ownership for /photos/a.jpg: io error".into(),
            ),
            (
                TrashProblem::SidecarShared {
                    sidecar: sidecar.clone(),
                    other: other.clone(),
                },
                "Sidecar /photos/a.jpg.xmp is also used by /photos/b.jpg; select every photo that shares it".into(),
            ),
            (
                TrashProblem::FileShared {
                    path: path.clone(),
                    other: other.clone(),
                    catalog_id: "42".into(),
                },
                "/photos/a.jpg is also used by /photos/b.jpg (catalog ID 42). Select every virtual copy and reference before moving it to trash".into(),
            ),
            (
                TrashProblem::NotRegularFile { path: path.clone() },
                "/photos/a.jpg is not a regular file".into(),
            ),
            (
                TrashProblem::FileMissing { path: path.clone() },
                "/photos/a.jpg is missing".into(),
            ),
            (
                TrashProblem::FileInaccessible {
                    path: path.clone(),
                    error: "permission denied".into(),
                },
                "/photos/a.jpg cannot be accessed: permission denied".into(),
            ),
            (
                TrashProblem::CheckSharedFailed {
                    path: path.clone(),
                    error: "io error".into(),
                },
                "Could not check whether /photos/a.jpg is shared: io error".into(),
            ),
            (
                TrashProblem::DuplicatePathInPlan { path: path.clone() },
                "/photos/a.jpg has more than one path in the delete plan; no file was moved for the affected units".into(),
            ),
            (
                TrashProblem::SameFileCheckFailed {
                    first: path.clone(),
                    second: other.clone(),
                    error: "io error".into(),
                },
                "Could not check whether /photos/a.jpg and /photos/b.jpg are the same file: io error; no file was moved for the affected units".into(),
            ),
            (
                TrashProblem::Raw("raw diagnostic".into()),
                "raw diagnostic".into(),
            ),
        ];
        for (problem, expected) in cases {
            assert_eq!(problem.to_string(), expected, "key: {}", problem.key());
        }
    }
}
