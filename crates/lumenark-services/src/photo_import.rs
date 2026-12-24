//! Adding many photos to the library, from folders, cameras, and memory cards.
//!
//! This is the only place that puts photos into folders on disk (ADR-015).

use std::collections::{BTreeMap, HashSet};
use std::fs::{File, OpenOptions};
use std::io::{ErrorKind, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use chrono::{Datelike, NaiveDateTime};
use lumenark_catalog::{Catalog, NewPhoto};
use lumenark_core::{DescriptionTemplate, FolderId, ImageRef, compute_file_hash};
use lumenark_image::photo_info;
use tracing::{info, warn};

use crate::error::ServiceError;
use crate::import::{capture_time, supported_format};
use crate::photo_metadata::{FoundMetadata, find_metadata};
use crate::sidecar;
use crate::usb_camera::{CameraConnection, CameraFile, StagingFolder, UsbCamera, find_usb_cameras};

/// Name of the folder with photos on every camera and memory card.
pub(crate) const CAMERA_FOLDER: &str = "DCIM";

/// Where photos come from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImportSource {
    /// A folder on disk or on a memory card.
    Folder(PathBuf),
    Camera(UsbCamera),
}

/// What to import, and where to.
#[derive(Debug, Clone)]
pub struct ImportOptions {
    pub source: ImportSource,
    /// Only for folders. A camera is always searched completely.
    pub include_subfolders: bool,
    /// Import only these, which are the paths of [`crate::ImportCandidate`]s. `None` imports
    /// everything.
    pub selection: Option<HashSet<PathBuf>>,
    /// Where to copy the files to. `None` leaves them where they are, which is not
    /// possible for photos on a camera.
    pub destination: Option<Destination>,
    /// Virtual folder to add the photos to.
    pub folder: Option<FolderId>,
    /// Name of a virtual folder inside of `folder`. It is created with the first photo, unless
    /// it exists.
    pub new_folder: Option<String>,
    /// Create virtual folders like the folders of the source.
    pub recreate_folders: bool,
    /// Creator and copyright for photos that have none.
    pub template: DescriptionTemplate,
}

/// A folder on disk that photos are copied to.
#[derive(Debug, Clone, Default)]
pub struct Destination {
    pub path: PathBuf,
    /// Use subfolders for year, month, and day.
    pub by_date: bool,
    /// Delete each source file once its copy is verified and in the catalog.
    pub remove_source: bool,
}

/// State of an import, which another thread can read and cancel.
#[derive(Debug, Default)]
pub struct ImportProgress {
    done: AtomicUsize,
    total: AtomicUsize,
    is_cancelled: AtomicBool,
}

impl ImportProgress {
    /// Number of finished files and of all files. Both are 0 while searching.
    pub fn files(&self) -> (usize, usize) {
        let total = self.total.load(Ordering::Relaxed);
        (self.done.load(Ordering::Relaxed), total)
    }

    /// Stop soon. Photos that are imported already stay in the library.
    pub fn cancel(&self) {
        self.is_cancelled.store(true, Ordering::Relaxed);
    }

    pub fn is_cancelled(&self) -> bool {
        self.is_cancelled.load(Ordering::Relaxed)
    }
}

/// A file that could not be imported.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FailedFile {
    pub path: PathBuf,
    pub reason: String,
}

/// What an import did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ImportReport {
    pub added: usize,
    /// Files whose content is in the library already. They were not copied.
    pub duplicates: usize,
    /// Photos whose file was missing. They use the imported file now.
    pub found_again: usize,
    /// Files in formats that are not supported.
    pub unsupported: usize,
    pub failed: Vec<FailedFile>,
    /// Files that were imported but could not be deleted from the source.
    pub not_removed: Vec<FailedFile>,
    /// Photos with an XMP sidecar that was read.
    pub with_sidecar: usize,
    /// Sidecars that could not be read or copied. Their photos were imported.
    pub failed_sidecars: Vec<FailedFile>,
    /// Applications with edits in sidecars that cannot be used, with the number of photos.
    pub foreign_edits: BTreeMap<&'static str, usize>,
    pub is_cancelled: bool,
}

impl ImportReport {
    fn add_failed(&mut self, path: PathBuf, error: &dyn std::error::Error) {
        warn!(path = %path.display(), %error, "Failed to import");
        let reason = error.to_string();
        self.failed.push(FailedFile { path, reason });
    }

    fn add_not_removed(&mut self, path: PathBuf, error: &dyn std::error::Error) {
        warn!(path = %path.display(), %error, "Failed to remove source");
        let reason = error.to_string();
        self.not_removed.push(FailedFile { path, reason });
    }
}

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

fn subfolders(path: &Path) -> Vec<PathBuf> {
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

/// An import that can run on another thread.
pub struct ImportJob {
    options: ImportOptions,
    /// A connection of its own, so that the app can use the catalog meanwhile.
    catalog: Catalog,
}

impl ImportJob {
    /// Check the options. This is fast.
    pub fn new(catalog: &Catalog, options: ImportOptions) -> Result<Self, ServiceError> {
        match &options.destination {
            None => match &options.source {
                ImportSource::Folder(path) if !is_on_camera(path) => {}
                _ => return Err(ServiceError::DestinationRequired),
            },
            Some(destination) if !destination.path.is_absolute() => {
                return Err(ServiceError::RelativeDestination);
            }
            Some(destination) if is_on_camera(&destination.path) => {
                return Err(ServiceError::DestinationOnCamera);
            }
            _ => {}
        }
        let catalog = Catalog::open(catalog.path())?;
        catalog.set_patient()?;
        Ok(Self { options, catalog })
    }

    /// Import the photos one after the other. A file that fails does not stop it.
    ///
    /// Fails only if the source folder or the camera cannot be read.
    pub fn run(self, progress: &ImportProgress) -> Result<ImportReport, ServiceError> {
        let mut report = ImportReport::default();
        let result = match &self.options.source {
            ImportSource::Folder(folder) => self.import_folder(folder, progress, &mut report),
            ImportSource::Camera(camera) => self.import_camera(camera, progress, &mut report),
        };
        match result {
            Err(e) if !progress.is_cancelled() => return Err(e),
            _ => {}
        }
        report.is_cancelled = progress.is_cancelled();
        info!(
            added = report.added,
            duplicates = report.duplicates,
            failed = report.failed.len(),
            "Import finished"
        );
        Ok(report)
    }

    fn import_folder(
        &self,
        folder: &Path,
        progress: &ImportProgress,
        report: &mut ImportReport,
    ) -> Result<(), ServiceError> {
        let mut files = match &self.options.selection {
            Some(selection) => selection.iter().cloned().collect(),
            None => {
                let include_subfolders = self.options.include_subfolders;
                let found = find_photos(folder, include_subfolders, progress)?;
                report.unsupported = found.unsupported;
                report.failed.extend(found.failed);
                found.files
            }
        };
        files.sort();
        progress.total.store(files.len(), Ordering::Relaxed);

        for path in files {
            if progress.is_cancelled() {
                break;
            }
            let folders = source_folders(folder, &path);
            match self.import_file(&path, folders, progress, report) {
                Ok(Some(stored)) if self.removes_source() => {
                    match remove_source(&path, &stored.path) {
                        Err(e) => report.add_not_removed(path, &e),
                        Ok(()) => {
                            for sidecar in stored.sidecars {
                                if let Err(e) = std::fs::remove_file(&sidecar) {
                                    report.add_not_removed(sidecar, &e);
                                }
                            }
                        }
                    }
                }
                Ok(_) => {}
                Err(ServiceError::Cancelled) => break,
                Err(e) => report.add_failed(path, &e),
            }
            progress.done.fetch_add(1, Ordering::Relaxed);
        }
        Ok(())
    }

    /// Import all photos of a camera. Each one is downloaded to a temporary folder first.
    fn import_camera(
        &self,
        camera: &UsbCamera,
        progress: &ImportProgress,
        report: &mut ImportReport,
    ) -> Result<(), ServiceError> {
        let destination = self.options.destination.as_ref();
        let destination = destination.ok_or(ServiceError::DestinationRequired)?;
        let connection = CameraConnection::open(camera)?;
        let (mut files, unreadable) = connection.find_files(progress)?;
        let found = files.len();
        files.retain(|file| supported_format(Path::new(file.name())).is_ok());
        report.unsupported = found - files.len();
        report.failed.extend(camera.unreadable_files(unreadable));
        if let Some(selection) = &self.options.selection {
            report.unsupported = 0;
            files.retain(|file| selection.contains(&file.display_path(camera)));
            let found: HashSet<_> = files.iter().map(|file| file.display_path(camera)).collect();
            let mut missing: Vec<_> = selection.difference(&found).cloned().collect();
            missing.sort();
            for path in missing {
                let reason = "The photo is not on the camera any more".to_string();
                report.failed.push(FailedFile { path, reason });
            }
        }
        progress.total.store(files.len(), Ordering::Relaxed);

        let staging = StagingFolder::create_in(&destination.path)?;
        for (index, file) in files.iter().enumerate() {
            if progress.is_cancelled() {
                break;
            }
            let path = file.display_path(camera);
            match self.import_from_camera(&connection, file, &staging.0, progress, report) {
                Ok(()) => {}
                Err(ServiceError::Cancelled) => break,
                Err(e @ ServiceError::CameraDisconnected) => {
                    let count = files.len() - index;
                    let reason = format!("{e}. {count} photos were not imported");
                    report.failed.push(FailedFile { path, reason });
                    break;
                }
                Err(e) => report.add_failed(path, &e),
            }
            progress.done.fetch_add(1, Ordering::Relaxed);
        }
        Ok(())
    }

    fn import_from_camera(
        &self,
        connection: &CameraConnection,
        file: &CameraFile,
        staging: &Path,
        progress: &ImportProgress,
        report: &mut ImportReport,
    ) -> Result<(), ServiceError> {
        let download = connection.download(file, staging, progress);
        let result = download
            .and_then(|path| self.import_file(&path, file.folders.clone(), progress, report));
        // The name must be free for the next photo, which can have the same one.
        for entry in std::fs::read_dir(staging)? {
            std::fs::remove_file(entry?.path())?;
        }
        let Some(stored) = result? else {
            return Ok(());
        };
        if self.removes_source() {
            // The photo is safe already, so a problem now is not a failed import.
            let is_same = connection
                .hash(file, progress)
                .and_then(|hash| Ok(hash == compute_file_hash(&stored.path)?));
            let result = match is_same {
                Ok(true) => connection.delete(file),
                Ok(false) => Err(ServiceError::DamagedCopy),
                Err(e) => Err(e),
            };
            if let Err(e) = result {
                let ImportSource::Camera(camera) = &self.options.source else {
                    return Err(e);
                };
                report.add_not_removed(file.display_path(camera), &e);
            }
        }
        Ok(())
    }

    fn removes_source(&self) -> bool {
        let destination = self.options.destination.as_ref();
        destination.is_some_and(|destination| destination.remove_source)
    }

    /// Import one file, which was in `folders` at the source.
    ///
    /// Returns where it is stored, or `None` if the library had it already.
    fn import_file(
        &self,
        source: &Path,
        folders: Vec<String>,
        progress: &ImportProgress,
        report: &mut ImportReport,
    ) -> Result<Option<ImportedFile>, ServiceError> {
        if let Some(existing) = self.catalog.find_by_path(source)? {
            self.add_to_library(existing, folders, FoundMetadata::default())?;
            report.duplicates += 1;
            return Ok(None);
        }

        let format = supported_format(source)?;
        let info = photo_info(source)?;
        let mut found = find_metadata(source, &info);
        let captured_at = capture_time(source, found.metadata.captured_at);
        let file_hash = compute_file_hash(source)?;

        let same = self.catalog.find_by_hash(&file_hash)?;
        if let Some(existing) = same.iter().find(|image| image.path.exists()) {
            self.add_to_library(existing.clone(), folders, FoundMetadata::default())?;
            report.duplicates += 1;
            return Ok(None);
        }

        let stored = self.store_file(source, &file_hash, captured_at, progress)?;
        let result = match same.first() {
            Some(missing) => self
                .catalog
                .update_path(&missing.path, &stored.path)
                .map_err(ServiceError::from),
            None => {
                let (width, height) = info.size;
                let path = stored.path.clone();
                let mut image = ImageRef::new(path, width, height, format, file_hash);
                image.captured_at = captured_at;
                report.with_sidecar += usize::from(found.has_sidecar);
                report.failed_sidecars.extend(found.failed.take());
                for name in &found.foreign_edits {
                    *report.foreign_edits.entry(name).or_default() += 1;
                }
                let year = captured_at.map(|time| time.year());
                let description = &mut found.metadata.description;
                found.has_own_description = self.options.template.apply(description, year);
                self.add_to_library(image, folders.clone(), found)
            }
        };
        if let Err(e) = result {
            // Nothing refers to the copy.
            if stored.is_new {
                let _ = std::fs::remove_file(&stored.path);
            }
            return Err(e);
        }
        if let Some(mut found_again) = same.first().cloned() {
            found_again.path.clone_from(&stored.path);
            self.add_to_library(found_again, folders, FoundMetadata::default())?;
        }
        if same.is_empty() {
            report.added += 1;
        } else {
            report.found_again += 1;
        }

        let sidecars = if stored.path == source {
            Vec::new()
        } else {
            let copied = sidecar::copy_all(source, &stored.path);
            copied.unwrap_or_else(|e| {
                report.failed_sidecars.push(e);
                Vec::new()
            })
        };
        Ok(Some(ImportedFile {
            path: stored.path,
            sidecars,
        }))
    }

    /// Show a photo in the virtual folders chosen for the import. Adds it to the
    /// catalog if necessary.
    fn add_to_library(
        &self,
        image: ImageRef,
        folders: Vec<String>,
        found: FoundMetadata,
    ) -> Result<(), ServiceError> {
        let mut subfolders: Vec<_> = self.options.new_folder.iter().cloned().collect();
        if self.options.recreate_folders {
            subfolders.extend(folders);
        }
        let photo = NewPhoto {
            image,
            subfolders,
            metadata: found.metadata,
            has_sidecar: found.has_sidecar,
            has_own_description: found.has_own_description,
        };
        self.catalog.add_photos(&[photo], self.options.folder)?;
        Ok(())
    }

    /// Bring a file to where it will stay.
    fn store_file(
        &self,
        source: &Path,
        hash: &str,
        captured_at: Option<NaiveDateTime>,
        progress: &ImportProgress,
    ) -> Result<StoredFile, ServiceError> {
        let in_place = StoredFile {
            path: source.to_path_buf(),
            is_new: false,
        };
        let Some(destination) = &self.options.destination else {
            return Ok(in_place);
        };
        let mut folder = destination.path.clone();
        if destination.by_date
            && let Some(time) = captured_at
        {
            for part in ["%Y", "%m", "%d"] {
                folder.push(time.format(part).to_string());
            }
        }
        std::fs::create_dir_all(&folder)?;
        if let Some(parent) = source.parent()
            && same_file::is_same_file(parent, &folder)?
        {
            return Ok(in_place);
        }

        let name = Path::new(source.file_name().unwrap_or_default());
        let mut path = folder.join(name);
        let mut number = 1;
        loop {
            // Fails if the file exists, so nothing can be overwritten.
            match OpenOptions::new().write(true).create_new(true).open(&path) {
                Ok(file) => {
                    copy_verified(source, file, &path, hash, progress)?;
                    return Ok(StoredFile { path, is_new: true });
                }
                Err(e) if e.kind() == ErrorKind::AlreadyExists => {
                    // Left over from an import that was interrupted.
                    if path.is_file()
                        && self.catalog.find_by_path(&path)?.is_none()
                        && compute_file_hash(&path)? == hash
                    {
                        return Ok(StoredFile {
                            path,
                            is_new: false,
                        });
                    }
                }
                Err(e) => return Err(e.into()),
            }
            let stem = name.file_stem().unwrap_or_default().to_string_lossy();
            let extension = name.extension().unwrap_or_default().to_string_lossy();
            path = folder.join(format!("{stem}_{number}.{extension}"));
            number += 1;
        }
    }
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

/// Find all photos in a folder. Fails only if the folder itself cannot be read.
pub(crate) fn find_photos(
    folder: &Path,
    include_subfolders: bool,
    progress: &ImportProgress,
) -> Result<FoundFiles, ServiceError> {
    let mut found = FoundFiles::default();
    add_photos(folder, include_subfolders, progress, &mut found)?;
    Ok(found)
}

fn add_photos(
    folder: &Path,
    include_subfolders: bool,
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
            if include_subfolders
                && let Err(e) = add_photos(&path, include_subfolders, progress, found)
            {
                let reason = e.to_string();
                found.failed.push(FailedFile { path, reason });
            }
        } else if path.is_file() {
            if supported_format(&path).is_ok() {
                found.files.push(path);
            } else if !sidecar::is_sidecar(&path) {
                found.unsupported += 1;
            }
        }
    }
    Ok(())
}

/// Names of the folders that contain a file, starting with the source folder.
fn source_folders(root: &Path, file: &Path) -> Vec<String> {
    let inside = file.strip_prefix(root).ok().and_then(Path::parent);
    let names = inside.into_iter().flat_map(Path::components);
    root.file_name()
        .into_iter()
        .chain(names.map(Component::as_os_str))
        .map(|name| name.to_string_lossy().into_owned())
        .collect()
}

/// A photo that is in the library now.
struct ImportedFile {
    path: PathBuf,
    /// Its sidecars at the source, which were copied as well.
    sidecars: Vec<PathBuf>,
}

/// Where a photo is stored after the import.
struct StoredFile {
    path: PathBuf,
    /// Whether the import created the file.
    is_new: bool,
}

/// Copy a file and compare the result. Deletes the copy if anything goes wrong.
fn copy_verified(
    source: &Path,
    copy: File,
    path: &Path,
    hash: &str,
    progress: &ImportProgress,
) -> Result<(), ServiceError> {
    let result = copy_content(source, copy, progress).and_then(|()| {
        if compute_file_hash(path)? == hash {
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
    let mut original = File::open(source)?;
    let mut buffer = vec![0; 1 << 20];
    loop {
        if progress.is_cancelled() {
            return Err(ServiceError::Cancelled);
        }
        match original.read(&mut buffer)? {
            0 => break,
            length => copy.write_all(&buffer[..length])?,
        }
    }
    // Not every drive can store it.
    if let Ok(time) = original.metadata()?.modified() {
        let _ = copy.set_modified(time);
    }
    copy.sync_all()?;
    Ok(())
}

/// Delete a source file, unless it is the file that the library uses.
fn remove_source(source: &Path, stored: &Path) -> std::io::Result<()> {
    if same_file::is_same_file(source, stored)? {
        return Ok(());
    }
    std::fs::remove_file(source)
}

#[cfg(test)]
mod tests {
    use image::{Rgb, RgbImage};
    use lumenark_core::Folder;

    use super::*;
    use crate::library::Library;
    use lumenark_core::{PhotoFilter, Place};

    struct Setup {
        dir: tempfile::TempDir,
        catalog: Catalog,
    }

    impl Setup {
        fn new() -> Self {
            let dir = tempfile::tempdir().unwrap();
            let catalog = Catalog::create(&dir.path().join("test.lumcat")).unwrap();
            Self { dir, catalog }
        }

        fn path(&self, path: &str) -> PathBuf {
            // With the separators of the system, like the paths in the catalog.
            self.dir.path().join(path.split('/').collect::<PathBuf>())
        }

        /// Create a photo. Photos of the same shade have the same content.
        fn photo(&self, path: &str, shade: u8) -> PathBuf {
            let path = self.path(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            let image = RgbImage::from_pixel(6, 4, Rgb([shade; 3]));
            image.save(&path).unwrap();
            path
        }

        fn options(&self, source: &str) -> ImportOptions {
            ImportOptions {
                source: ImportSource::Folder(self.path(source)),
                include_subfolders: true,
                selection: None,
                destination: None,
                folder: None,
                new_folder: None,
                recreate_folders: false,
                template: DescriptionTemplate::default(),
            }
        }

        fn options_to(&self, source: &str, remove_source: bool) -> ImportOptions {
            let destination = Destination {
                path: self.path("library"),
                by_date: false,
                remove_source,
            };
            ImportOptions {
                destination: Some(destination),
                ..self.options(source)
            }
        }

        fn import(&self, options: ImportOptions) -> ImportReport {
            let job = ImportJob::new(&self.catalog, options).unwrap();
            job.run(&ImportProgress::default()).unwrap()
        }

        fn catalog_paths(&self) -> Vec<PathBuf> {
            let images = self.catalog.list_images().unwrap();
            let mut paths: Vec<_> = images.into_iter().map(|image| image.path).collect();
            paths.sort();
            paths
        }
    }

    #[test]
    fn test_import_leaves_files_in_place() {
        let setup = Setup::new();
        let first = setup.photo("photos/a.png", 1);
        let second = setup.photo("photos/trip/b.png", 2);
        setup.photo("photos/trip/.hidden.png", 3);
        std::fs::write(setup.path("photos/movie.mp4"), "").unwrap();
        std::fs::write(setup.path("photos/broken.jpg"), "no image").unwrap();

        let report = setup.import(setup.options("photos"));
        assert_eq!((report.added, report.unsupported), (2, 1));
        assert_eq!(report.failed.len(), 1);
        assert_eq!(report.failed[0].path, setup.path("photos/broken.jpg"));
        assert_eq!(setup.catalog_paths(), [first, second]);
        let images = setup.catalog.list_images().unwrap();
        assert!(images.iter().all(|image| image.captured_at.is_some()));
        assert_eq!((images[0].width, images[0].height), (6, 4));

        let again = setup.import(setup.options("photos"));
        assert_eq!((again.added, again.duplicates), (0, 2));

        let mut only_top = setup.options("photos/trip/..");
        only_top.include_subfolders = false;
        assert_eq!(setup.import(only_top).duplicates, 1);
    }

    #[test]
    fn test_photos_are_moved_from_a_camera() {
        let setup = Setup::new();
        let source = setup.photo("card/DCIM/100/a.png", 1);
        let movie = setup.path("card/DCIM/100/movie.mp4");
        std::fs::write(&movie, "").unwrap();
        let content = std::fs::read(&source).unwrap();

        let in_place = ImportJob::new(&setup.catalog, setup.options("card"));
        assert!(matches!(in_place, Err(ServiceError::DestinationRequired)));

        let report = setup.import(setup.options_to("card", true));
        assert_eq!((report.added, report.not_removed.len()), (1, 0));
        let stored = setup.path("library/a.png");
        assert_eq!(std::fs::read(&stored).unwrap(), content);
        assert_eq!(setup.catalog_paths(), [stored]);
        assert!(!source.exists());
        assert!(movie.exists());
    }

    #[test]
    fn test_sidecars_are_read_and_moved() {
        let setup = Setup::new();
        let photo = setup.photo("photos/a.png", 1);
        setup.photo("photos/b.png", 2);
        let sidecar = setup.path("photos/a.png.xmp");
        let text = r#"<rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
            <rdf:Description xmlns:xmp="http://ns.adobe.com/xap/1.0/" xmp:Rating="4"
                xmlns:crs="http://ns.adobe.com/camera-raw-settings/1.0/"
                crs:Exposure2012="+1.00" crs:Dehaze="+10">
                <dc:subject xmlns:dc="http://purl.org/dc/elements/1.1/">
                    <rdf:Bag><rdf:li>Rome</rdf:li></rdf:Bag></dc:subject>
            </rdf:Description></rdf:RDF>"#;
        std::fs::write(&sidecar, text).unwrap();
        std::fs::write(setup.path("photos/b.png.xmp"), "damaged").unwrap();

        let report = setup.import(setup.options_to("photos", true));
        assert_eq!((report.added, report.unsupported), (2, 0));
        assert_eq!((report.with_sidecar, report.failed_sidecars.len()), (1, 1));
        let expected = BTreeMap::from([("Lightroom or Camera Raw", 1)]);
        assert_eq!(report.foreign_edits, expected);
        assert!(!photo.exists() && !sidecar.exists());
        let copy = setup.path("library/a.png.xmp");
        assert_eq!(std::fs::read_to_string(copy).unwrap(), text);

        let stored = setup.path("library/a.png");
        let image = setup.catalog.find_by_path(&stored).unwrap().unwrap();
        assert_eq!(image.rating, 4);
        let (_, graph) = setup.catalog.get_image(image.id).unwrap();
        assert_eq!(graph, lumenark_core::EditGraph::new(image.id));
        assert_eq!(setup.catalog.keyword_names(image.id).unwrap(), [["Rome"]]);
        assert!(setup.catalog.pending_sidecars(9).unwrap().is_empty());
    }

    #[test]
    fn test_source_is_kept_by_default_and_for_duplicates() {
        let setup = Setup::new();
        let source = setup.photo("card/DCIM/a.png", 1);
        assert_eq!(setup.import(setup.options_to("card", false)).added, 1);
        assert!(source.exists());
        let report = setup.import(setup.options_to("card", true));
        assert_eq!((report.added, report.duplicates), (0, 1));
        assert!(source.exists());
    }

    #[test]
    fn test_unsafe_destinations_are_refused() {
        let setup = Setup::new();
        setup.photo("card/DCIM/a.png", 1);
        let result_for = |path: PathBuf| {
            let mut options = setup.options_to("card", false);
            options.destination.as_mut().unwrap().path = path;
            ImportJob::new(&setup.catalog, options).err()
        };
        let on_camera = result_for(setup.path("card/DCIM/library"));
        assert!(matches!(on_camera, Some(ServiceError::DestinationOnCamera)));
        let relative = result_for("library".into());
        assert!(matches!(relative, Some(ServiceError::RelativeDestination)));
        let empty = result_for(PathBuf::new());
        assert!(matches!(empty, Some(ServiceError::RelativeDestination)));
    }

    #[test]
    fn test_existing_files_are_not_overwritten() {
        let setup = Setup::new();
        setup.photo("card/1/a.png", 1);
        setup.photo("card/2/a.png", 2);
        let other = setup.photo("library/a.png", 3);
        let other_content = std::fs::read(&other).unwrap();

        assert_eq!(setup.import(setup.options_to("card", true)).added, 2);
        assert_eq!(std::fs::read(&other).unwrap(), other_content);
        let expected = ["library/a_1.png", "library/a_2.png"].map(|path| setup.path(path));
        assert_eq!(setup.catalog_paths(), expected);
    }

    #[test]
    fn test_continues_an_interrupted_import() {
        let setup = Setup::new();
        let source = setup.photo("card/a.png", 1);
        let copied = setup.photo("library/a.png", 1);
        assert_eq!(setup.import(setup.options_to("card", true)).added, 1);
        assert_eq!(setup.catalog_paths(), [copied]);
        assert!(!source.exists());
    }

    #[test]
    fn test_never_removes_the_only_file() {
        let setup = Setup::new();
        let photo = setup.photo("library/a.png", 1);
        assert_eq!(setup.import(setup.options_to("library", true)).added, 1);
        assert_eq!(setup.catalog_paths(), std::slice::from_ref(&photo));
        assert!(photo.exists());
    }

    #[test]
    fn test_folders_by_date() {
        let setup = Setup::new();
        let source = setup.photo("card/a.png", 1);
        let time = chrono::NaiveDate::from_ymd_opt(2025, 3, 9)
            .and_then(|day| day.and_hms_opt(12, 0, 0))
            .and_then(|time| time.and_local_timezone(chrono::Local).single())
            .unwrap();
        let file = File::options().write(true).open(&source).unwrap();
        file.set_modified(time.into()).unwrap();

        let mut options = setup.options_to("card", false);
        options.destination.as_mut().unwrap().by_date = true;
        setup.import(options);
        let stored = setup.path("library/2025/03/09/a.png");
        assert_eq!(setup.catalog_paths(), std::slice::from_ref(&stored));
        let modified = std::fs::metadata(stored).unwrap().modified().unwrap();
        assert_eq!(modified, time.into());
    }

    #[test]
    fn test_virtual_folders() {
        let setup = Setup::new();
        setup.photo("Italy/a.png", 1);
        setup.photo("Italy/Rome/b.png", 2);
        let trips = setup.catalog.create_folder(None, "Trips").unwrap();
        let options = ImportOptions {
            folder: Some(trips),
            recreate_folders: true,
            ..setup.options("Italy")
        };
        // The second time, the photos are only added to the folders again.
        for _ in 0..2 {
            setup.import(options.clone());
            let folders = setup.catalog.folders().unwrap();
            let names: Vec<_> = folders.iter().map(|f| f.name.as_str()).collect();
            assert_eq!(names, ["Italy", "Rome", "Trips"]);
            let id = |name| {
                folders
                    .iter()
                    .find(|f: &&Folder| f.name == name)
                    .unwrap()
                    .id
            };
            assert_eq!(folders[1].parent, Some(id("Italy")));
            let contents = setup.catalog.folder_contents().unwrap();
            assert_eq!(contents[&id("Italy")].len(), 1);
            assert_eq!(contents[&id("Rome")].len(), 1);
        }
    }

    #[test]
    fn test_moved_files_are_found_again() {
        let setup = Setup::new();
        let old = setup.photo("old/a.png", 1);
        setup.import(setup.options("old"));
        let id = setup.catalog.find_by_path(&old).unwrap().unwrap().id;
        setup.catalog.create_variant(id).unwrap();
        std::fs::rename(setup.path("old"), setup.path("new")).unwrap();

        let report = setup.import(setup.options("new"));
        assert_eq!((report.added, report.found_again), (0, 1));
        let new = setup.path("new/a.png");
        assert_eq!(setup.catalog_paths(), [new.clone(), new.clone()]);
        assert_eq!(setup.catalog.find_by_path(&new).unwrap().unwrap().id, id);
    }

    #[test]
    fn test_library_is_used_during_an_import() {
        let setup = Setup::new();
        // These tiny photos keep the catalog busy all the time, unlike real ones. On a slow
        // disk, the short wait of the window would not be enough.
        setup.catalog.set_patient().unwrap();
        for shade in 0..120 {
            setup.photo(&format!("photos/{shade}.png"), shade);
        }
        let folder = setup.catalog.create_folder(None, "Trips").unwrap();
        let options = ImportOptions {
            folder: Some(folder),
            ..setup.options("photos")
        };
        let job = ImportJob::new(&setup.catalog, options).unwrap();
        let import = std::thread::spawn(move || job.run(&ImportProgress::default()).unwrap());
        while !import.is_finished() {
            let mut library = Library::load(&setup.catalog).unwrap();
            // Every photo is added together with its folder.
            assert_eq!(library.count(Place::Unsorted), 0);
            let ids = library.photos(Place::AllPhotos, &PhotoFilter::default());
            library.set_rating(&setup.catalog, &ids, 3).unwrap();
        }
        let report = import.join().unwrap();
        assert_eq!((report.added, report.failed), (120, Vec::new()));
    }

    #[test]
    fn test_cancelled_copy_leaves_nothing_behind() {
        let setup = Setup::new();
        let source = setup.photo("card/a.png", 1);
        let progress = ImportProgress::default();
        progress.cancel();
        let job = ImportJob::new(&setup.catalog, setup.options_to("card", true)).unwrap();
        assert!(matches!(
            job.import_file(&source, Vec::new(), &progress, &mut ImportReport::default()),
            Err(ServiceError::Cancelled)
        ));
        assert!(source.exists());
        assert!(!setup.path("library/a.png").exists());
        assert!(setup.catalog_paths().is_empty());

        assert!(job.run(&progress).unwrap().is_cancelled);
    }

    #[test]
    fn test_damaged_copy_is_deleted() {
        let setup = Setup::new();
        let source = setup.photo("a.png", 1);
        let path = setup.path("copy.png");
        let copy = File::create_new(&path).unwrap();
        let progress = ImportProgress::default();
        let result = copy_verified(&source, copy, &path, "other hash", &progress);
        assert!(matches!(result, Err(ServiceError::DamagedCopy)));
        assert!(source.exists() && !path.exists());
    }

    #[test]
    fn test_camera_folders() {
        let setup = Setup::new();
        setup.photo("card/DCIM/100/a.png", 1);
        for path in ["card", "card/DCIM", "card/DCIM/100"] {
            assert!(is_on_camera(&setup.path(path)), "{path}");
        }
        assert!(!is_on_camera(&setup.path("photos")));
    }

    /// Connect a simulated camera whose storage is a folder of the setup.
    fn connect_camera(setup: &Setup, folder: &str) -> UsbCamera {
        crate::usb_camera::simulate_camera(setup.path(folder))
    }

    #[test]
    fn test_import_from_a_usb_camera() {
        let setup = Setup::new();
        let first = setup.photo("camera/DCIM/100/a.png", 1);
        let second = setup.photo("camera/DCIM/101/a.png", 2);
        let copy = setup.photo("camera/DCIM/101/copy.png", 1);
        setup.photo("camera/Music/cover.png", 3);
        let movie = setup.path("camera/DCIM/100/movie.mp4");
        std::fs::write(&movie, "").unwrap();
        let broken = setup.path("camera/DCIM/100/broken.jpg");
        std::fs::write(&broken, "no image").unwrap();
        let contents = [&first, &second].map(|path| std::fs::read(path).unwrap());
        let camera = connect_camera(&setup, "camera");

        let mut options = setup.options_to("", false);
        options.source = ImportSource::Camera(camera);
        options.recreate_folders = true;
        let without_destination = ImportOptions {
            destination: None,
            ..options.clone()
        };
        let result = ImportJob::new(&setup.catalog, without_destination);
        assert!(matches!(result, Err(ServiceError::DestinationRequired)));

        let report = setup.import(options.clone());
        assert_eq!((report.added, report.duplicates), (2, 1), "{report:?}");
        assert_eq!((report.unsupported, report.failed.len()), (1, 1));
        assert!(report.failed[0].path.ends_with("DCIM/100/broken.jpg"));
        assert!(first.exists());
        let stored = ["library/a.png", "library/a_1.png"].map(|path| setup.path(path));
        assert_eq!(setup.catalog_paths(), stored);
        for (path, content) in stored.iter().zip(&contents) {
            assert_eq!(&std::fs::read(path).unwrap(), content);
        }
        let folders = setup.catalog.folders().unwrap();
        let names: Vec<_> = folders.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(names, ["100", "101", "DCIM"]);

        // Photos that the library has already stay on the camera.
        setup.photo("camera/DCIM/101/new.png", 4);
        options.destination.as_mut().unwrap().remove_source = true;
        let report = setup.import(options);
        assert_eq!((report.added, report.duplicates), (1, 3), "{report:?}");
        assert_eq!(report.not_removed, []);
        assert!(!setup.path("camera/DCIM/101/new.png").exists());
        assert!(first.exists() && second.exists() && copy.exists());
        assert!(movie.exists() && broken.exists());

        // The temporary folder is gone.
        assert_eq!(std::fs::read_dir(setup.path("library")).unwrap().count(), 3);
    }

    #[test]
    fn test_disconnected_camera() {
        let setup = Setup::new();
        setup.photo("camera/a.png", 1);
        let camera = connect_camera(&setup, "camera");
        let mut options = setup.options_to("", false);
        options.source = ImportSource::Camera(camera.clone());
        // Without a DCIM folder, everything is imported.
        assert_eq!(setup.import(options.clone()).added, 1);

        mtp_rs::virtual_device::unregister_virtual_device(camera.location);
        let job = ImportJob::new(&setup.catalog, options).unwrap();
        assert!(job.run(&ImportProgress::default()).is_err());
    }

    #[test]
    fn test_cancelled_import_from_a_camera() {
        let setup = Setup::new();
        let source = setup.photo("camera/DCIM/a.png", 1);
        let mut options = setup.options_to("", true);
        options.source = ImportSource::Camera(connect_camera(&setup, "camera"));
        let progress = ImportProgress::default();
        progress.cancel();
        let job = ImportJob::new(&setup.catalog, options).unwrap();
        assert!(job.run(&progress).unwrap().is_cancelled);
        assert!(source.exists());
        assert!(setup.catalog_paths().is_empty());
    }

    #[test]
    fn test_creator_and_copyright_are_filled_in() {
        let setup = Setup::new();
        for (name, shade) in [("card/a.png", 1), ("card/b.png", 2)] {
            let path = setup.photo(name, shade);
            let file = File::options().write(true).open(path).unwrap();
            // In the middle of 2025.
            let time = std::time::Duration::from_secs(1_750_000_000);
            file.set_modified(std::time::UNIX_EPOCH + time).unwrap();
        }
        let sidecar = r#"<rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
            <rdf:Description xmlns:dc="http://purl.org/dc/elements/1.1/">
            <dc:creator><rdf:Seq><rdf:li>Ana</rdf:li></rdf:Seq></dc:creator>
            </rdf:Description></rdf:RDF>"#;
        std::fs::write(setup.path("card/b.png.xmp"), sidecar).unwrap();
        let options = ImportOptions {
            template: DescriptionTemplate {
                creator: "Me".into(),
                copyright: "© {year} Me".into(),
            },
            ..setup.options("card")
        };
        assert_eq!(setup.import(options).added, 2);
        for (name, creator) in [("card/a.png", "Me"), ("card/b.png", "Ana")] {
            let image = setup.catalog.find_by_path(&setup.path(name)).unwrap();
            let description = image.unwrap().description;
            assert_eq!(description.creator.as_deref(), Some(creator));
            assert_eq!(description.copyright.as_deref(), Some("© 2025 Me"));
        }
        assert_eq!(setup.catalog.pending_sidecars(9).unwrap().len(), 2);
    }

    #[test]
    fn test_descriptions_of_older_versions_are_read_later() {
        let setup = Setup::new();
        let paths = [setup.photo("a.png", 1), setup.path("missing.png")];
        for path in &paths {
            let image = ImageRef::new(
                path.clone(),
                6,
                4,
                lumenark_core::ImageFormat::Png,
                "hash".into(),
            );
            setup.catalog.insert_image(&image).unwrap();
        }
        let read = |is_cancelled| {
            let is_cancelled = std::sync::atomic::AtomicBool::new(is_cancelled);
            crate::read_missing_descriptions(&setup.catalog, &is_cancelled).unwrap()
        };
        assert_eq!((read(true), read(false), read(false)), (0, 1, 0));
        let left = setup.catalog.photos_without_description(None, 9).unwrap();
        assert_eq!(left[0].1, paths[1]);
        assert!(setup.catalog.pending_sidecars(1).unwrap().is_empty());
    }
}
