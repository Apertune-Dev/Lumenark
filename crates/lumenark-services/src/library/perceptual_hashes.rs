//! Calculates what the photos of the library look like, to find similar ones.

use std::collections::HashMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::channel;
use std::thread;

use lumenark_catalog::Catalog;
use lumenark_core::{EditGraph, ImageId, ImageRef, PerceptualHash, compute_file_hash};
use lumenark_image::{Renderer, perceptual_hash};
use tracing::{info, warn};

use crate::error::ServiceError;
use crate::import::photo_import::{FailedFile, ImportProgress};
use crate::thumbnails::create_thumbnail;

/// How many photos are decoded at the same time. Each needs memory for a complete photo.
const MAX_WORKERS: usize = 3;

/// What [`calculate_perceptual_hashes`] did. Numbers count different contents, not photos.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PerceptualHashReport {
    pub calculated: usize,
    /// Files that do not exist at the moment, for example because a drive is not connected.
    pub missing: usize,
    /// Files that could not be read, or that were changed since their import.
    pub failed: Vec<FailedFile>,
    pub is_cancelled: bool,
}

/// Calculate the hashes of `photos` that the catalog does not have yet. This decodes each photo, so
/// it takes long. Every hash is stored at once, and the next call continues after a cancelled one.
///
/// Files without a hash are tried again the next time, because a drive may be connected or a decoder
/// installed until then.
pub fn calculate_perceptual_hashes(
    catalog: &Catalog,
    photos: &[ImageRef],
    progress: &ImportProgress,
) -> Result<PerceptualHashReport, ServiceError> {
    calculate_with(catalog, photos, progress, &hash_first)
}

/// `hash` runs on several threads. Tests use it to cancel at a certain photo.
fn calculate_with(
    catalog: &Catalog,
    photos: &[ImageRef],
    progress: &ImportProgress,
    hash: &(impl Fn(&Renderer, &File) -> HashResult + Sync),
) -> Result<PerceptualHashReport, ServiceError> {
    let work = files_without_hash(catalog, photos)?;
    progress.total.store(work.len(), Ordering::Relaxed);
    let mut report = PerceptualHashReport::default();

    let next = AtomicUsize::new(0);
    // Decoding uses several cores itself. One is left for the application.
    let cores = thread::available_parallelism().map_or(1, usize::from);
    let workers = cores
        .saturating_sub(1)
        .clamp(1, MAX_WORKERS)
        .min(work.len());
    thread::scope(|scope| {
        let (sender, results) = channel();
        for _ in 0..workers {
            let sender = sender.clone();
            scope.spawn(|| {
                let sender = sender;
                let renderer = Renderer::cpu();
                while !progress.is_cancelled() {
                    let Some(file) = work.get(next.fetch_add(1, Ordering::Relaxed)) else {
                        break;
                    };
                    // The catalog failed if nobody needs the result.
                    if sender.send((file, hash(&renderer, file))).is_err() {
                        break;
                    }
                }
            });
        }
        drop(sender);
        // Only this thread uses the catalog.
        for (file, result) in results {
            match result {
                Ok(Some(hash)) => {
                    catalog.set_perceptual_hash(file.hash, hash)?;
                    report.calculated += 1;
                }
                Ok(None) => report.missing += 1,
                Err(failed) => {
                    warn!(path = %failed.path.display(), reason = failed.reason, "No hash");
                    report.failed.push(failed);
                }
            }
            progress.done.fetch_add(1, Ordering::Relaxed);
        }
        Ok::<_, ServiceError>(())
    })?;

    report.failed.sort_by(|a, b| a.path.cmp(&b.path));
    report.is_cancelled = progress.is_cancelled();
    info!(
        calculated = report.calculated,
        missing = report.missing,
        failed = report.failed.len(),
        "Calculated perceptual hashes"
    );
    Ok(report)
}

/// A content without a perceptual hash, and all files that have it.
struct File<'a> {
    hash: &'a str,
    paths: Vec<&'a Path>,
}

/// In the order of the photos. Virtual copies and identical files are only decoded once.
fn files_without_hash<'a>(
    catalog: &Catalog,
    photos: &'a [ImageRef],
) -> Result<Vec<File<'a>>, ServiceError> {
    let known = catalog.perceptual_hashes()?;
    let mut files = Vec::<File>::new();
    let mut positions = HashMap::new();
    for photo in photos {
        let hash = photo.file_hash.as_str();
        if photo.format.is_video() || hash.is_empty() || known.contains_key(hash) {
            continue;
        }
        let position = *positions.entry(hash).or_insert_with(|| {
            files.push(File {
                hash,
                paths: Vec::new(),
            });
            files.len() - 1
        });
        if !files[position].paths.contains(&photo.path.as_path()) {
            files[position].paths.push(&photo.path);
        }
    }
    Ok(files)
}

/// `None` if none of the files exists.
type HashResult = Result<Option<Option<PerceptualHash>>, FailedFile>;

/// The hash of the first file that has the right content.
fn hash_first(renderer: &Renderer, file: &File) -> HashResult {
    let mut failed = None;
    for path in file.paths.iter().filter(|path| path.is_file()) {
        // A damaged file must not end the work.
        let hash = AssertUnwindSafe(|| hash_file(renderer, path, file.hash));
        let result = catch_unwind(hash).unwrap_or_else(|_| {
            Err(std::io::Error::other("decoding failed because of a bug").into())
        });
        match result {
            Ok(hash) => return Ok(Some(hash)),
            Err(e) => {
                failed = Some(FailedFile {
                    path: PathBuf::from(path),
                    reason: e.to_string(),
                });
            }
        }
    }
    failed.map_or(Ok(None), Err)
}

/// The hash of a file whose content did not change since its import.
fn hash_file(
    renderer: &Renderer,
    path: &Path,
    file_hash: &str,
) -> Result<Option<PerceptualHash>, ServiceError> {
    let state = || {
        let metadata = path.metadata()?;
        Ok::<_, std::io::Error>((metadata.len(), metadata.modified().ok()))
    };
    let before = state()?;
    if compute_file_hash(path)? != file_hash {
        return Err(ServiceError::FileChanged(path.to_path_buf()));
    }
    let hash = photo_hash(renderer, path)?;
    if state()? != before {
        return Err(ServiceError::FileChanged(path.to_path_buf()));
    }
    Ok(hash)
}

/// What a photo looks like without edits. RAW photos have the look that they start with.
pub(crate) fn photo_hash(
    renderer: &Renderer,
    path: &Path,
) -> Result<Option<PerceptualHash>, ServiceError> {
    let photo = create_thumbnail(renderer, path, &EditGraph::new(ImageId::new()))?;
    Ok(perceptual_hash(&photo))
}

#[cfg(test)]
mod tests;
