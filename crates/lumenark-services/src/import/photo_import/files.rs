//! Copying files to their destination, and removing them from the source.

use std::fs::File;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use super::report::{ImportProgress, ImportReport};
use super::{Reached, reached};
use crate::error::ServiceError;
use crate::metadata::sidecar;

pub(super) struct StoredWithSidecars {
    pub(super) path: PathBuf,
    /// Its sidecars at the source, which were copied as well.
    pub(super) sidecars: Vec<PathBuf>,
    pub(super) hash: String,
}

/// Copy the sidecars of a file that was stored at `path` with the content `hash`.
pub(super) fn copy_sidecars(
    source: &Path,
    (path, hash): (PathBuf, String),
    report: &mut ImportReport,
) -> StoredWithSidecars {
    let sidecars = if path == source {
        Vec::new()
    } else {
        let copied = sidecar::copy_all(source, &path);
        copied.unwrap_or_else(|e| {
            report.failed_sidecars.push(e);
            Vec::new()
        })
    };
    StoredWithSidecars {
        path,
        sidecars,
        hash,
    }
}

/// Delete a file from the source after it was imported.
pub(super) fn remove_with_sidecars(
    source: PathBuf,
    stored: StoredWithSidecars,
    report: &mut ImportReport,
) {
    if let Err(e) = remove_source(&source, &stored.path) {
        return report.add_not_removed(source, &e);
    }
    reached(Reached::Removed);
    for sidecar in stored.sidecars {
        if let Err(e) = std::fs::remove_file(&sidecar) {
            report.add_not_removed(sidecar, &e);
        }
    }
}

/// Where a photo is stored after the import.
pub(super) struct StoredFile {
    pub(super) path: PathBuf,
    /// Whether the import created the file.
    pub(super) is_new: bool,
}

impl StoredFile {
    /// Delete the copy, because nothing refers to it.
    pub(super) fn discard(&self) {
        if self.is_new {
            let _ = std::fs::remove_file(&self.path);
        }
    }
}

/// Like [`compute_file_hash`], but can be canceled, because videos can be very large.
pub(super) fn hash_file(path: &Path, progress: &ImportProgress) -> Result<String, ServiceError> {
    let mut hasher = blake3::Hasher::new();
    read_content(path, progress, |bytes| {
        hasher.update(bytes);
        Ok(())
    })?;
    Ok(hasher.finalize().to_hex().to_string())
}

/// Read a file in parts, and return it to ask for more.
pub(super) fn read_content(
    path: &Path,
    progress: &ImportProgress,
    mut use_bytes: impl FnMut(&[u8]) -> std::io::Result<()>,
) -> Result<File, ServiceError> {
    let mut file = File::open(path)?;
    let mut buffer = vec![0; 1 << 20];
    loop {
        reached(Reached::Reading);
        if progress.is_cancelled() {
            return Err(ServiceError::Cancelled);
        }
        match file.read(&mut buffer)? {
            0 => return Ok(file),
            length => use_bytes(&buffer[..length])?,
        }
    }
}

/// Copy a file and compare the result. Deletes the copy if anything goes wrong.
pub(super) fn copy_verified(
    source: &Path,
    copy: File,
    path: &Path,
    hash: &str,
    progress: &ImportProgress,
) -> Result<(), ServiceError> {
    let result = copy_content(source, copy, progress).and_then(|()| {
        if hash_file(path, progress)? == hash {
            Ok(())
        } else {
            Err(ServiceError::DamagedCopy)
        }
    });
    if result.is_err() {
        // The caller learns about the first error, which is more useful.
        let _ = std::fs::remove_file(path);
    }
    result
}

fn copy_content(
    source: &Path,
    mut copy: File,
    progress: &ImportProgress,
) -> Result<(), ServiceError> {
    let original = read_content(source, progress, |bytes| copy.write_all(bytes))?;
    // Not every drive can store it.
    if let Ok(time) = original.metadata()?.modified() {
        let _ = copy.set_modified(time);
    }
    copy.sync_all()?;
    Ok(())
}

/// Delete a source file, unless it is the file that the library uses.
pub(super) fn remove_source(source: &Path, stored: &Path) -> std::io::Result<()> {
    if same_file::is_same_file(source, stored)? {
        return Ok(());
    }
    std::fs::remove_file(source)
}
