//! Finding memory cards, cameras, and the files on them.

use std::ffi::OsStr;
use std::path::{Component, Path, PathBuf};

use super::ImportSource;
use super::report::{FailedFile, ImportProgress};
use crate::error::ServiceError;
use crate::import::usb_camera::find_usb_cameras;
use crate::metadata::sidecar::{self};
use crate::open_photo::library_format;

/// Name of the folder with photos on every camera and memory card.
pub(crate) const CAMERA_FOLDER: &str = "DCIM";

/// Some cameras, such as those of Sony and Panasonic, have a folder for videos next to it.
pub(crate) const VIDEO_FOLDER: &str = "PRIVATE";

/// Whether a folder has previews and small versions of videos, which only the camera needs.
/// `parent` is the name of the folder that contains it.
pub(crate) fn is_camera_data(parent: &OsStr, name: &OsStr) -> bool {
    let is = |name: &OsStr, expected: &str| name.eq_ignore_ascii_case(expected);
    is(name, "THMBNL") || (is(parent, "M4ROOT") && is(name, "SUB"))
}

/// Where drives appear. On Linux, they can be one folder deeper, which is named after the user.
#[cfg(target_os = "macos")]
pub(crate) const DRIVE_FOLDERS: &[&str] = &["/Volumes"];
#[cfg(all(unix, not(target_os = "macos")))]
pub(crate) const DRIVE_FOLDERS: &[&str] = &["/media", "/run/media", "/mnt"];

/// Memory cards, and cameras that appear as a drive, that are connected now.
///
/// Can take a while if a drive reacts slowly.
fn find_memory_cards() -> Vec<PathBuf> {
    let drives: Vec<PathBuf> = if cfg!(target_os = "windows") {
        ('D'..='Z').map(|c| format!("{c}:\\").into()).collect()
    } else if cfg!(target_os = "macos") {
        subfolders(Path::new("/Volumes"))
    } else {
        // Named after the user, except on some systems.
        let mut drives = subfolders(Path::new("/media"));
        drives.extend(subfolders(Path::new("/run/media")));
        let nested: Vec<_> = drives.iter().flat_map(|path| subfolders(path)).collect();
        drives.extend(nested);
        drives.extend(subfolders(Path::new("/mnt")));
        drives
    };
    let mut cards: Vec<_> = drives
        .into_iter()
        .map(|drive| drive.join(CAMERA_FOLDER))
        .filter(|folder| folder.is_dir())
        .collect();
    cards.sort();
    cards
}

/// Everything that is connected now and has photos: memory cards, cameras, and phones.
///
/// Can take a while.
pub fn find_devices() -> Vec<ImportSource> {
    let cards = find_memory_cards().into_iter().map(ImportSource::Folder);
    let cameras = find_usb_cameras().into_iter().map(ImportSource::Camera);
    cards.chain(cameras).collect()
}

pub(super) fn subfolders(path: &Path) -> Vec<PathBuf> {
    let entries = std::fs::read_dir(path).into_iter().flatten().flatten();
    entries
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect()
}

/// Whether a folder is part of a camera or memory card, or is the whole card.
pub fn is_on_camera(path: &Path) -> bool {
    let is_camera_folder = |component: Component<'_>| matches!(component, Component::Normal(name) if name.eq_ignore_ascii_case(CAMERA_FOLDER));
    path.components().any(is_camera_folder) || path.join(CAMERA_FOLDER).is_dir()
}

/// Files that were found in a folder.
#[derive(Debug, Default)]
pub(crate) struct FoundFiles {
    pub files: Vec<PathBuf>,
    /// Files in formats that are not supported.
    pub unsupported: usize,
    /// Subfolders that could not be read.
    pub failed: Vec<FailedFile>,
}

/// Find all photos and videos that can be imported from a folder. For the folder with the photos of
/// a memory card, this includes the videos that are elsewhere on the card. The folders `left_out` are
/// not searched.
pub(crate) fn find_at_source(
    folder: &Path,
    include_subfolders: bool,
    left_out: &[PathBuf],
    progress: &ImportProgress,
) -> Result<FoundFiles, ServiceError> {
    let mut found = find_photos(folder, include_subfolders, left_out, progress)?;
    let name = folder.file_name().unwrap_or_default();
    if !include_subfolders || !name.eq_ignore_ascii_case(CAMERA_FOLDER) {
        return Ok(found);
    }
    let videos = folder.with_file_name(VIDEO_FOLDER);
    if videos.is_dir() {
        // Other files there are not interesting, and problems must not hide the photos.
        match find_photos(&videos, true, &[], progress) {
            Ok(others) => {
                let others = others.files.into_iter();
                found.files.extend(others.filter(|path| is_video(path)));
            }
            Err(e) => found.failed.push(FailedFile {
                path: videos,
                reason: e.to_string(),
            }),
        }
    }
    Ok(found)
}

pub(crate) fn is_video(path: &Path) -> bool {
    library_format(path).is_ok_and(|format| format.is_video())
}

/// Find all photos and videos in a folder, but not in those `left_out`. Fails only if the folder itself cannot be read.
pub(crate) fn find_photos(
    folder: &Path,
    include_subfolders: bool,
    left_out: &[PathBuf],
    progress: &ImportProgress,
) -> Result<FoundFiles, ServiceError> {
    let mut found = FoundFiles::default();
    add_photos(folder, include_subfolders, left_out, progress, &mut found)?;
    Ok(found)
}

fn add_photos(
    folder: &Path,
    include_subfolders: bool,
    left_out: &[PathBuf],
    progress: &ImportProgress,
    found: &mut FoundFiles,
) -> Result<(), ServiceError> {
    for entry in std::fs::read_dir(folder)? {
        if progress.is_cancelled() {
            break;
        }
        let entry = entry?;
        // Hidden files are not photos. macOS creates some that look like them.
        if entry.file_name().to_string_lossy().starts_with('.') {
            continue;
        }
        let path = entry.path();
        // Does not follow links to folders, which could lead in circles.
        if entry.file_type()?.is_dir() {
            let parent = folder.file_name().unwrap_or_default();
            if include_subfolders
                && !is_camera_data(parent, &entry.file_name())
                && !left_out.contains(&path)
                && let Err(e) = add_photos(&path, include_subfolders, left_out, progress, found)
            {
                let reason = e.to_string();
                found.failed.push(FailedFile { path, reason });
            }
        } else if path.is_file() {
            if library_format(&path).is_ok() {
                found.files.push(path);
            } else if !sidecar::is_sidecar(&path) {
                found.unsupported += 1;
            }
        }
    }
    Ok(())
}

/// Find the given files that can be imported. Files that are missing are listed as failed, and
/// formats that are not supported are counted, like in a folder. Sidecar files are neither.
pub(crate) fn find_files(paths: &[PathBuf], progress: &ImportProgress) -> FoundFiles {
    let mut found = FoundFiles::default();
    for path in paths {
        if progress.is_cancelled() {
            break;
        }
        if !path.is_file() {
            // The io error says more than a fixed reason, such as which drive is missing.
            let reason = std::fs::metadata(path)
                .err()
                .map_or_else(|| "Not a file".to_string(), |e| e.to_string());
            found.failed.push(FailedFile {
                path: path.clone(),
                reason,
            });
        } else if library_format(path).is_ok() {
            found.files.push(path.clone());
        } else if !sidecar::is_sidecar(path) {
            found.unsupported += 1;
        }
    }
    found
}

/// Names of the folders that contain a file, starting with the source folder.
pub(super) fn source_folders(root: &Path, file: &Path) -> Vec<String> {
    let inside = file.strip_prefix(root).ok().and_then(Path::parent);
    let names = inside.into_iter().flat_map(Path::components);
    root.file_name()
        .into_iter()
        .chain(names.map(Component::as_os_str))
        .map(|name| name.to_string_lossy().into_owned())
        .collect()
}
