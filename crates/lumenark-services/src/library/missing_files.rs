//! Photos whose files were moved, renamed, or deleted outside of the application.

use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;

use lumenark_catalog::{Catalog, Companion};
use lumenark_core::{ImageId, compute_file_hash};
use tracing::info;

use crate::error::ServiceError;
use crate::import::photo_import::{FailedFile, ImportProgress, find_photos};
use crate::library::project_folders::InsideCheck;

/// Find all photos without a file, except for those of others that have not arrived yet. Can be
/// slow for network drives.
pub fn missing_photos(catalog: &Catalog) -> Result<HashSet<ImageId>, ServiceError> {
    let mut files = FileCheck::default();
    let awaited = catalog.awaited_photos()?;
    let images = catalog.list_images()?.into_iter();
    let images = images.filter(|image| !awaited.contains_key(&image.id));
    let missing = images.filter(|image| files.is_missing(&image.path));
    Ok(missing.map(|image| image.id).collect())
}

/// Checks files, but none in folders that do not exist.
#[derive(Default)]
struct FileCheck {
    folders: HashMap<PathBuf, bool>,
}

impl FileCheck {
    fn is_missing(&mut self, path: &Path) -> bool {
        let Some(folder) = path.parent() else {
            return true;
        };
        let has_folder = match self.folders.get(folder) {
            Some(exists) => *exists,
            None => {
                let exists = folder.is_dir();
                self.folders.insert(folder.to_path_buf(), exists);
                exists
            }
        };
        !has_folder || !path.is_file()
    }
}

/// Where to look for missing files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileSearch {
    /// The user knows the new file of a photo. Other files that were moved in the same way are
    /// found as well.
    File { photo: ImageId, path: PathBuf },
    /// Look for all missing files in a folder and its subfolders.
    Folder(PathBuf),
    /// Look in a folder for the missing files of the folder that it was before.
    Moved { from: PathBuf, to: PathBuf },
}

/// What a search did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FileSearchReport {
    /// Photos that have a file again, with their virtual copies.
    pub found: Vec<ImageId>,
    /// Number of files of these photos.
    pub found_files: usize,
    /// JPEG files that belong to RAW photos.
    pub found_companions: usize,
    /// Photos without a file, each once.
    pub still_missing: usize,
    /// Files and folders that could not be read.
    pub failed: Vec<FailedFile>,
    pub is_cancelled: bool,
}

/// A missing file.
struct Missing {
    path: PathBuf,
    file_hash: String,
    /// The entries of the photo. Empty if this is the JPEG of a RAW photo.
    photos: Vec<ImageId>,
}

impl Missing {
    fn is_companion(&self) -> bool {
        self.photos.is_empty()
    }
}

/// Look for missing files, and connect them with their photos. Nothing changes on disk.
pub fn find_missing_files(
    catalog: &Catalog,
    search: &FileSearch,
    progress: &ImportProgress,
) -> Result<FileSearchReport, ServiceError> {
    let mut report = FileSearchReport::default();
    let moved = match search {
        FileSearch::Folder(_) | FileSearch::Moved { .. } => None,
        FileSearch::File { photo, path } => Some(relocate_photo(catalog, *photo, path)?),
    };
    let missing = match search {
        FileSearch::Moved { from, .. } => {
            let mut before = InsideCheck::new(from);
            missing_files(catalog, |path| before.contains(path))?
        }
        _ => missing_files(catalog, |_| true)?,
    };
    if missing.is_empty() && matches!(search, FileSearch::Moved { .. }) {
        // It was not moved, or had no photos.
        return Ok(report);
    }
    progress.total.store(missing.len(), Ordering::Relaxed);
    let by_name = match search {
        FileSearch::Folder(folder) | FileSearch::Moved { to: folder, .. } => {
            files_by_name(folder, progress, &mut report)?
        }
        FileSearch::File { .. } => HashMap::new(),
    };
    if let Some(moved) = &moved {
        report.found_files += 1;
        report.found.extend(&moved.photos);
    }

    for file in missing {
        if progress.is_cancelled() {
            break;
        }
        let candidates = match &moved {
            Some(moved) => moved.candidates(catalog, &file)?,
            None => named_like(&by_name, &file.path),
        };
        let is_found = connect_first(catalog, &file, &candidates, &mut report.failed)?;
        match (is_found, file.is_companion()) {
            (true, true) => report.found_companions += 1,
            (true, false) => {
                report.found_files += 1;
                report.found.extend(&file.photos);
            }
            (false, true) => {}
            (false, false) => report.still_missing += 1,
        }
        progress.done.fetch_add(1, Ordering::Relaxed);
    }
    report.is_cancelled = progress.is_cancelled();
    info!(
        found = report.found_files,
        missing = report.still_missing,
        "Search for missing files finished"
    );
    Ok(report)
}

/// All missing files at places that are `wanted`. Those of photos come first, because a JPEG can be next to its RAW file.
fn missing_files(
    catalog: &Catalog,
    mut wanted: impl FnMut(&Path) -> bool,
) -> Result<Vec<Missing>, ServiceError> {
    let mut check = FileCheck::default();
    let mut photos = HashMap::<PathBuf, Missing>::new();
    let mut companions = HashSet::new();
    for image in catalog.list_images()? {
        if wanted(&image.path) && check.is_missing(&image.path) {
            let missing = photos.entry(image.path.clone()).or_insert(Missing {
                path: image.path.clone(),
                file_hash: image.file_hash,
                photos: Vec::new(),
            });
            missing.photos.push(image.id);
        }
        if (image.companion.as_ref()).is_some_and(|path| wanted(path) && check.is_missing(path)) {
            companions.insert(image.path);
        }
    }
    let mut missing: Vec<_> = photos.into_values().collect();
    for photo in companions {
        if let Some(companion) = catalog.companion_of(&photo)? {
            missing.push(Missing {
                path: companion.path,
                file_hash: companion.file_hash,
                photos: Vec::new(),
            });
        }
    }
    missing.sort_by(|a, b| (a.is_companion(), &a.path).cmp(&(b.is_companion(), &b.path)));
    Ok(missing)
}

/// How the user moved a photo.
struct Moved {
    /// The photo and its virtual copies.
    photos: Vec<ImageId>,
    /// The folder that was moved, before and after.
    folders: [PathBuf; 2],
}

/// Use the file that the user chose for a photo.
fn relocate_photo(catalog: &Catalog, id: ImageId, path: &Path) -> Result<Moved, ServiceError> {
    let (image, _) = catalog.get_image(id)?;
    if path != image.path {
        if catalog.has_file(path)? {
            return Err(ServiceError::FileOfOtherPhoto(path.to_path_buf()));
        }
        if compute_file_hash(path)? != image.file_hash {
            return Err(ServiceError::DifferentFile(path.to_path_buf()));
        }
        catalog.update_path(&image.path, path)?;
    }
    let photos = catalog.list_variants(path)?;
    Ok(Moved {
        photos: photos.iter().map(|image| image.id).collect(),
        folders: moved_folder(&image.path, path),
    })
}

/// The outermost folders that differ, so that everything inside of them has the same path.
fn moved_folder(old: &Path, new: &Path) -> [PathBuf; 2] {
    let mut folders = [old, new].map(|path| path.parent().unwrap_or(path));
    while let [Some(old_name), Some(new_name)] = folders.map(Path::file_name)
        && old_name == new_name
        && let [Some(old), Some(new)] = folders.map(Path::parent)
    {
        folders = [old, new];
    }
    folders.map(Path::to_path_buf)
}

impl Moved {
    /// Where a missing file should be now.
    fn candidates(&self, catalog: &Catalog, file: &Missing) -> Result<Vec<PathBuf>, ServiceError> {
        let [old, new] = &self.folders;
        let inside = file.path.strip_prefix(old).ok();
        let mut candidates: Vec<_> = inside.map(|inside| new.join(inside)).into_iter().collect();
        if file.is_companion()
            && let Some(photo) = catalog.photo_with_companion(&file.path)?
            && let Some(extension) = file.path.extension()
        {
            // The files may have a new name.
            candidates.push(photo.path.with_extension(extension));
        }
        Ok(candidates)
    }
}

/// All photos in a folder by their name in lower case.
fn files_by_name(
    folder: &Path,
    progress: &ImportProgress,
    report: &mut FileSearchReport,
) -> Result<HashMap<String, Vec<PathBuf>>, ServiceError> {
    let found = find_photos(folder, true, &[], progress)?;
    report.failed.extend(found.failed);
    let mut by_name = HashMap::<_, Vec<_>>::new();
    for path in found.files {
        by_name.entry(name_of(&path)).or_default().push(path);
    }
    Ok(by_name)
}

fn name_of(path: &Path) -> String {
    let name = path.file_name().unwrap_or_default();
    name.to_string_lossy().to_lowercase()
}

/// Files with the same name, those with the most similar path first.
fn named_like(by_name: &HashMap<String, Vec<PathBuf>>, path: &Path) -> Vec<PathBuf> {
    let mut files = by_name.get(&name_of(path)).cloned().unwrap_or_default();
    let same_end = |other: &Path| {
        let parts = path.components().rev().zip(other.components().rev());
        parts.take_while(|(a, b)| a == b).count()
    };
    files.sort_by_cached_key(|file| (Reverse(same_end(file)), file.clone()));
    files
}

/// Use the first of the files that has the right content and is not in the library yet.
fn connect_first(
    catalog: &Catalog,
    file: &Missing,
    candidates: &[PathBuf],
    failed: &mut Vec<FailedFile>,
) -> Result<bool, ServiceError> {
    for path in candidates {
        if !path.is_file() || catalog.has_file(path)? {
            continue;
        }
        match compute_file_hash(path) {
            Ok(hash) if hash == file.file_hash => {}
            Ok(_) => continue,
            Err(e) => {
                failed.push(FailedFile {
                    path: path.clone(),
                    reason: e.to_string(),
                });
                continue;
            }
        }
        if !file.is_companion() {
            catalog.update_path(&file.path, path)?;
        } else if let Some(photo) = catalog.photo_with_companion(&file.path)? {
            let companion = Companion {
                path: path.clone(),
                file_hash: file.file_hash.clone(),
            };
            catalog.set_companion(&photo.path, &companion)?;
        }
        return Ok(true);
    }
    Ok(false)
}

#[cfg(test)]
mod tests {
    use lumenark_core::{EditGraph, ImageFormat, ImageRef};

    use super::*;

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

        fn write(&self, path: &str, content: &str) -> PathBuf {
            let path = self.path(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, content).unwrap();
            path
        }

        /// Add a photo with its path as content.
        fn photo(&self, path: &str) -> ImageId {
            let file = self.write(path, path);
            let hash = compute_file_hash(&file).unwrap();
            let image = ImageRef::new(file, 60, 40, ImageFormat::Jpeg, hash);
            self.catalog.insert_image(&image).unwrap();
            image.id
        }

        fn rename(&self, from: &str, to: &str) {
            let to = self.path(to);
            std::fs::create_dir_all(to.parent().unwrap()).unwrap();
            std::fs::rename(self.path(from), to).unwrap();
        }

        fn search(&self, search: &FileSearch) -> Result<FileSearchReport, ServiceError> {
            find_missing_files(&self.catalog, search, &ImportProgress::default())
        }

        fn choose(&self, photo: ImageId, path: &str) -> Result<FileSearchReport, ServiceError> {
            let path = self.path(path);
            self.search(&FileSearch::File { photo, path })
        }

        fn path_of(&self, id: ImageId) -> PathBuf {
            self.catalog.get_image(id).unwrap().0.path
        }

        fn missing(&self) -> HashSet<ImageId> {
            missing_photos(&self.catalog).unwrap()
        }
    }

    #[test]
    fn test_choosing_one_file_finds_the_others() {
        let setup = Setup::new();
        let ids = ["2025/a.jpg", "2025/trip/b.jpg", "2026/c.jpg", "2026/d.jpg"]
            .map(|path| setup.photo(&format!("old/{path}")));
        let [a, b, c, d] = ids;
        let other = setup.photo("elsewhere/e.jpg");
        let copy = setup.catalog.create_variant(a).unwrap().id;
        let mut graph = EditGraph::new(b);
        graph.base.light.exposure = 1.0;
        setup.catalog.update_edit_graph(b, &graph).unwrap();
        assert!(setup.missing().is_empty());

        setup.rename("old", "disk/new");
        setup.write("disk/new/2026/d.jpg", "changed");
        std::fs::remove_file(setup.path("elsewhere/e.jpg")).unwrap();
        assert_eq!(setup.missing(), HashSet::from([a, b, c, d, copy, other]));

        let report = setup.choose(a, "disk/new/2025/a.jpg").unwrap();
        assert_eq!((report.found_files, report.still_missing), (3, 2));
        assert_eq!(
            HashSet::from([a, b, c, copy]),
            report.found.into_iter().collect()
        );
        assert_eq!(setup.missing(), HashSet::from([d, other]));
        assert_eq!(setup.path_of(b), setup.path("disk/new/2025/trip/b.jpg"));
        assert_eq!(setup.path_of(copy), setup.path_of(a));
        assert_eq!(setup.catalog.get_image(b).unwrap().1, graph);
    }

    #[test]
    fn test_wrong_files_are_refused() {
        let setup = Setup::new();
        let (a, b) = (setup.photo("a.jpg"), setup.photo("b.jpg"));
        std::fs::remove_file(setup.path("a.jpg")).unwrap();
        setup.write("c.jpg", "another photo");
        let result = setup.choose(a, "c.jpg");
        assert!(matches!(result, Err(ServiceError::DifferentFile(_))));
        // Even with the same content.
        setup.write("b.jpg", "a.jpg");
        let result = setup.choose(a, "b.jpg");
        assert!(matches!(result, Err(ServiceError::FileOfOtherPhoto(_))));
        assert_eq!(setup.missing(), HashSet::from([a]));
        assert_eq!(setup.path_of(b), setup.path("b.jpg"));
    }

    #[test]
    fn test_searching_a_folder() {
        let setup = Setup::new();
        let (a, b) = (setup.photo("1/IMG.jpg"), setup.photo("2/IMG.jpg"));
        let renamed = setup.photo("2/c.jpg");
        setup.rename("1/IMG.jpg", "new/x/img.JPG");
        setup.rename("2/IMG.jpg", "new/2/IMG.jpg");
        setup.write("new/1/IMG.jpg", "another photo");
        // A copy, which is less similar.
        setup.write("new/0/IMG.jpg", "2/IMG.jpg");
        setup.rename("2/c.jpg", "new/d.jpg");
        let report = setup
            .search(&FileSearch::Folder(setup.path("new")))
            .unwrap();
        assert_eq!((report.found_files, report.still_missing), (2, 1));
        assert_eq!(setup.path_of(a), setup.path("new/x/img.JPG"));
        assert_eq!(setup.path_of(b), setup.path("new/2/IMG.jpg"));
        assert_eq!(setup.missing(), HashSet::from([renamed]));
        assert!(
            setup
                .search(&FileSearch::Folder(setup.path("none")))
                .is_err()
        );

        let progress = ImportProgress::default();
        progress.cancel();
        let search = FileSearch::Folder(setup.path("new"));
        let report = find_missing_files(&setup.catalog, &search, &progress).unwrap();
        assert!(report.is_cancelled && report.found.is_empty());
    }

    #[test]
    fn test_moved_folder_of_a_project() {
        let setup = Setup::new();
        let (a, b) = (
            setup.photo("smith/Originals/a.jpg"),
            setup.photo("smith/b.jpg"),
        );
        let changed = setup.photo("smith/c.jpg");
        let other = setup.photo("jones/d.jpg");
        let search = FileSearch::Moved {
            from: setup.path("smith"),
            to: setup.path("disk/smith 2"),
        };
        // It is still there, so its photos stay with it.
        setup.write("disk/smith 2/b.jpg", "smith/b.jpg");
        let report = setup.search(&search).unwrap();
        assert_eq!(report, FileSearchReport::default());
        assert_eq!(setup.path_of(b), setup.path("smith/b.jpg"));

        std::fs::remove_dir_all(setup.path("disk")).unwrap();
        setup.rename("smith", "disk/smith 2");
        setup.write("disk/smith 2/c.jpg", "changed");
        // Files of other folders are not looked for.
        setup.rename("jones/d.jpg", "disk/smith 2/d.jpg");
        let report = setup.search(&search).unwrap();
        assert_eq!((report.found_files, report.still_missing), (2, 1));
        assert_eq!(setup.path_of(a), setup.path("disk/smith 2/Originals/a.jpg"));
        assert_eq!(setup.missing(), HashSet::from([changed, other]));
    }

    #[test]
    fn test_companions_are_found() {
        let setup = Setup::new();
        let pair = |name: &str| {
            let raw = setup.photo(&format!("{name}.nef"));
            let path = setup.write(&format!("{name}.jpg"), &format!("jpeg of {name}"));
            let file_hash = compute_file_hash(&path).unwrap();
            let companion = Companion { path, file_hash };
            let photo = setup.path_of(raw);
            setup.catalog.set_companion(&photo, &companion).unwrap();
            raw
        };
        let companion = |id| setup.catalog.get_image(id).unwrap().0.companion;
        let (a, b) = (pair("old/a"), pair("old/b"));
        setup.rename("old/a.nef", "new/renamed.nef");
        setup.rename("old/a.jpg", "new/renamed.jpg");
        setup.rename("old/b.nef", "new/b.nef");
        setup.rename("old/b.jpg", "new/b.jpg");
        let report = setup.choose(a, "new/renamed.nef").unwrap();
        assert_eq!((report.found_files, report.found_companions), (2, 2));
        assert_eq!(companion(a), Some(setup.path("new/renamed.jpg")));
        assert_eq!(companion(b), Some(setup.path("new/b.jpg")));

        // Only the JPEG was moved.
        setup.rename("new/b.jpg", "jpeg/b.jpg");
        assert!(setup.missing().is_empty());
        let report = setup
            .search(&FileSearch::Folder(setup.path("jpeg")))
            .unwrap();
        assert_eq!((report.found_files, report.found_companions), (0, 1));
        assert_eq!(companion(b), Some(setup.path("jpeg/b.jpg")));
    }

    #[test]
    fn test_moved_folder() {
        for (old, new, expected) in [
            ("/a/x/1.jpg", "/b/x/1.jpg", ["/a", "/b"]),
            ("/a/x/1.jpg", "/a/y/1.jpg", ["/a/x", "/a/y"]),
            ("/a/1.jpg", "/a/2.jpg", ["/", "/"]),
        ] {
            let folders = moved_folder(Path::new(old), Path::new(new));
            assert_eq!(folders, expected.map(PathBuf::from));
        }
    }
}
