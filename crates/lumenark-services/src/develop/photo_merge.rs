//! Merging photos of the library into a new one, which is stored next to them.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use lumenark_catalog::{Catalog, CatalogError};
use lumenark_core::{DescriptionTemplate, ImageId, ImageRef};
use lumenark_image::{
    HdrOptions, MergeError, PanoramaOptions, hdr_reference, merge_hdr, merge_panorama,
    panorama_reference,
};
use tracing::info;

use crate::error::ServiceError;
use crate::import::{
    DuplicateAction, ImportComparison, ImportJob, ImportOptions, ImportProgress, ImportSource,
};

/// State of merging, which another thread can read and cancel.
#[derive(Debug, Default)]
pub struct MergeProgress {
    /// From 0 to 1, as the bits of an `f32`.
    done: AtomicU32,
    is_cancelled: AtomicBool,
}

impl MergeProgress {
    /// From 0 to 1.
    pub fn done(&self) -> f32 {
        f32::from_bits(self.done.load(Ordering::Relaxed))
    }

    /// Stop soon. No file stays behind.
    pub fn cancel(&self) {
        self.is_cancelled.store(true, Ordering::Relaxed);
    }

    pub fn is_cancelled(&self) -> bool {
        self.is_cancelled.load(Ordering::Relaxed)
    }

    /// Returns whether merging should go on.
    fn update(&self, done: f32) -> bool {
        self.done.store(done.to_bits(), Ordering::Relaxed);
        !self.is_cancelled()
    }
}

/// A photo that was made from others, and is in the library.
#[derive(Debug, Clone, PartialEq)]
pub struct MergedPhoto {
    pub id: ImageId,
    pub path: PathBuf,
    /// Photos that could not be aligned, and were used as they are.
    pub not_aligned: Vec<PathBuf>,
}

/// Merge RAW photos with different exposures. The result is a new file next to the photo with the middle exposure, and in
/// the same folders of the library.
///
/// This takes seconds to minutes, and uses the catalog with a connection of its own.
pub fn merge_photos_to_hdr(
    catalog: &Path,
    photos: &[ImageRef],
    options: HdrOptions,
    progress: &MergeProgress,
) -> Result<MergedPhoto, ServiceError> {
    let paths = files(photos)?;
    let reference = hdr_reference(&paths)?;
    merge_next_to(catalog, photos, &reference, "HDR", |target| {
        let report = merge_hdr(&paths, options, target, &|part| progress.update(part))?;
        Ok(report.not_aligned)
    })
}

/// Merge overlapping RAW photos into a wide one. The result is a new file next to the photo in the middle, and in the same folders of the
/// library.
///
/// This takes seconds to minutes, and uses the catalog with a connection of its own.
pub fn merge_photos_to_panorama(
    catalog: &Path,
    photos: &[ImageRef],
    options: PanoramaOptions,
    progress: &MergeProgress,
) -> Result<MergedPhoto, ServiceError> {
    // Most people turn the camera in one direction from photo to photo.
    let mut photos = photos.to_vec();
    photos.sort_by(|a, b| (a.captured_at, &a.path).cmp(&(b.captured_at, &b.path)));
    let paths = files(&photos)?;
    let reference = panorama_reference(&paths)?;
    merge_next_to(catalog, &photos, &reference, "Pano", |target| {
        merge_panorama(&paths, options, target, &|part| progress.update(part))?;
        Ok(Vec::new())
    })
}

/// The files of the photos in the same order. Virtual copies have the same file.
fn files(photos: &[ImageRef]) -> Result<Vec<PathBuf>, ServiceError> {
    let mut seen = HashSet::new();
    let paths = photos.iter().map(|photo| &photo.path);
    let paths: Vec<PathBuf> = paths.filter(|path| seen.insert(*path)).cloned().collect();
    match paths.iter().find(|path| !path.exists()) {
        Some(missing) => Err(ServiceError::FileMissing(missing.clone())),
        None => Ok(paths),
    }
}

/// Write a new photo with `merge` next to `reference`, and add it to the library. `merge` returns the photos that
/// could not be aligned.
fn merge_next_to(
    catalog: &Path,
    photos: &[ImageRef],
    reference: &Path,
    kind: &str,
    merge: impl FnOnce(&Path) -> Result<Vec<PathBuf>, MergeError>,
) -> Result<MergedPhoto, ServiceError> {
    let target = free_path(reference, kind);
    let not_aligned = merge(&target)?;
    let neighbor = photos.iter().find(|photo| photo.path == reference);
    let id = add_next_to(catalog, &target, neighbor.map(|photo| photo.id))?;
    info!(path = %target.display(), count = photos.len(), "Merged photos");
    Ok(MergedPhoto {
        id,
        path: target,
        not_aligned,
    })
}

/// A name like `IMG_1-HDR.dng` next to `photo` that no file has.
fn free_path(photo: &Path, kind: &str) -> PathBuf {
    let stem = photo.file_stem().unwrap_or_default().to_string_lossy();
    let mut path = photo.with_file_name(format!("{stem}-{kind}.dng"));
    let mut number = 2;
    while path.symlink_metadata().is_ok() {
        path = photo.with_file_name(format!("{stem}-{kind}-{number}.dng"));
        number += 1;
    }
    path
}

/// Add a new file to the library, and to the folders of `neighbor`.
fn add_next_to(
    catalog: &Path,
    path: &Path,
    neighbor: Option<ImageId>,
) -> Result<ImageId, ServiceError> {
    let catalog = Catalog::open(catalog)?;
    catalog.set_patient()?;
    let options = ImportOptions {
        source: ImportSource::Folder(path.parent().unwrap_or(path).to_path_buf()),
        include_subfolders: false,
        selection: Some(HashSet::from([path.to_path_buf()])),
        destination: None,
        folder: None,
        new_folder: None,
        recreate_folders: false,
        // The file has the texts of the camera.
        template: DescriptionTemplate::default(),
        custom_template: None,
        combines_pairs: false,
        adjustments: None,
        keywords: Vec::new(),
        // The same photos may have been merged before.
        duplicates: HashMap::from([(path.to_path_buf(), DuplicateAction::KeepBoth)]),
        comparison: ImportComparison::default(),
    };
    let report = ImportJob::new(&catalog, options)?.run(&ImportProgress::default())?;
    if let Some(failed) = report.failed.into_iter().next() {
        return Err(ServiceError::MergedNotAdded {
            path: failed.path,
            reason: failed.reason,
        });
    }
    let photo = catalog.list_variants(path)?.into_iter().next();
    let id = photo.ok_or(CatalogError::EntryNotFound)?.id;
    if let Some(neighbor) = neighbor {
        for (folder, photos) in catalog.folder_contents()? {
            if !photos.contains(&neighbor) {
                continue;
            }
            match catalog.add_to_folder(folder, &[id]) {
                // A shared project that the user may not add photos to, or a folder that was just deleted.
                Err(CatalogError::NotAllowed | CatalogError::EntryNotFound) => {}
                result => result?,
            }
        }
    }
    Ok(id)
}

#[cfg(test)]
mod tests {
    use lumenark_image::Renderer;

    use super::*;
    use crate::open_photo::open_image;

    const SHORT: u16 = 3;
    const LONG: u16 = 4;

    /// The values of one directory of a TIFF file, which starts at `start`. Each has a tag, a type, a number of values, and them.
    fn directory(start: usize, entries: Vec<(u16, u16, u32, Vec<u8>)>) -> Vec<u8> {
        let mut data_start = start + 2 + entries.len() * 12 + 4;
        let mut result = (entries.len() as u16).to_le_bytes().to_vec();
        let mut data = Vec::new();
        for (tag, kind, count, mut value) in entries {
            result.extend([tag.to_le_bytes(), kind.to_le_bytes()].concat());
            result.extend(count.to_le_bytes());
            if value.len() <= 4 {
                value.resize(4, 0);
                result.extend(value);
            } else {
                result.extend((data_start as u32).to_le_bytes());
                data_start += value.len();
                data.extend(value);
            }
        }
        result.extend([0; 4]);
        result.extend(data);
        result
    }

    /// A RAW photo of a grey wall that gets darker to one side, exposed for `time` hundredths of a second.
    fn write_raw(path: &Path, time: u32) {
        const SIZE: u32 = 96;
        let longs = |values: &[u32]| -> Vec<u8> {
            values
                .iter()
                .flat_map(|value| value.to_le_bytes())
                .collect()
        };
        let text = |text: &str| format!("{text}\0").into_bytes();
        let pixels: Vec<u8> = (0..SIZE * SIZE)
            .flat_map(|index| (((index % SIZE + 20) * time * 60).min(65535) as u16).to_le_bytes())
            .collect();
        let exif_start = 8 + pixels.len();
        let exif = directory(
            exif_start,
            vec![
                (33434, 5, 1, longs(&[time, 100])),
                (33437, 5, 1, longs(&[8, 1])),
                (34855, SHORT, 1, longs(&[100])),
                (36867, 2, 20, text("2026:12:28 10:00:00")),
            ],
        );
        let main_start = exif_start + exif.len();
        // The camera sees sRGB.
        let matrix = [32406, -15372, -4986, -9689, 18758, 415, 557, -2040, 10570];
        let matrix = matrix.iter().flat_map(|value: &i32| [*value as u32, 10000]);
        let main = directory(
            main_start,
            vec![
                (254, LONG, 1, longs(&[0])),
                (256, LONG, 1, longs(&[SIZE])),
                (257, LONG, 1, longs(&[SIZE])),
                (258, SHORT, 1, longs(&[16])),
                (259, SHORT, 1, longs(&[1])),
                (262, SHORT, 1, longs(&[32803])),
                (271, 2, 5, text("Test")),
                (272, 2, 5, text("Test")),
                (273, LONG, 1, longs(&[8])),
                (274, SHORT, 1, longs(&[1])),
                (277, SHORT, 1, longs(&[1])),
                (278, LONG, 1, longs(&[SIZE])),
                (279, LONG, 1, longs(&[pixels.len() as u32])),
                (33421, SHORT, 2, vec![2, 0, 2, 0]),
                (33422, 1, 4, vec![0, 1, 1, 2]),
                (34665, LONG, 1, longs(&[exif_start as u32])),
                (50706, 1, 4, vec![1, 4, 0, 0]),
                (50708, 2, 5, text("Test")),
                (50717, LONG, 1, longs(&[65535])),
                (50721, 10, 9, longs(&matrix.collect::<Vec<_>>())),
                (50728, 5, 3, longs(&[1; 6])),
                (50778, SHORT, 1, longs(&[21])),
            ],
        );
        let mut file = b"II\x2a\0".to_vec();
        file.extend((main_start as u32).to_le_bytes());
        file.extend([pixels, exif, main].concat());
        std::fs::write(path, file).unwrap();
    }

    struct Setup {
        dir: tempfile::TempDir,
        catalog: Catalog,
        photos: Vec<ImageRef>,
    }

    impl Setup {
        fn new() -> Self {
            let dir = tempfile::tempdir().unwrap();
            let catalog = Catalog::create(&dir.path().join("catalog.db")).unwrap();
            let photos = [("a", 1), ("b", 4), ("c", 16)].map(|(name, time)| {
                let path = dir.path().join(name).with_extension("dng");
                write_raw(&path, time);
                let photo = open_image(Some(&catalog), &Renderer::cpu(), &path).unwrap();
                photo.image_ref().clone()
            });
            Self {
                dir,
                catalog,
                photos: photos.to_vec(),
            }
        }

        fn merge(&self, progress: &MergeProgress) -> Result<MergedPhoto, ServiceError> {
            let options = HdrOptions::default();
            merge_photos_to_hdr(self.catalog.path(), &self.photos, options, progress)
        }

        fn files(&self) -> Vec<String> {
            let files = std::fs::read_dir(self.dir.path()).unwrap();
            let names = files.map(|file| file.unwrap().file_name().into_string().unwrap());
            let mut names: Vec<_> = names.filter(|name| name.ends_with(".dng")).collect();
            names.sort();
            names
        }
    }

    #[test]
    fn test_adds_the_merged_photo_to_the_library() {
        let setup = Setup::new();
        let read = |photo: &ImageRef| std::fs::read(&photo.path).unwrap();
        let originals: Vec<_> = setup.photos.iter().map(read).collect();
        let catalog = &setup.catalog;
        let [house, other] =
            ["House", "Other"].map(|name| catalog.create_folder(None, name).unwrap());
        catalog.add_to_folder(house, &[setup.photos[1].id]).unwrap();
        catalog.add_to_folder(other, &[setup.photos[0].id]).unwrap();

        let progress = MergeProgress::default();
        let merged = setup.merge(&progress).unwrap();
        assert_eq!(merged.path, setup.dir.path().join("b-HDR.dng"));
        assert!(progress.done() > 0.9);
        let photo = catalog.list_variants(&merged.path).unwrap().remove(0);
        assert_eq!(photo.id, merged.id);
        assert_eq!(photo.captured_at, setup.photos[1].captured_at);
        assert_eq!(photo.camera, setup.photos[1].camera);
        let contents = catalog.folder_contents().unwrap();
        assert!(contents[&house].contains(&merged.id));
        assert!(!contents[&other].contains(&merged.id));

        // The same content is another photo.
        let again = setup.merge(&progress).unwrap();
        assert_ne!(again.id, merged.id);
        let names = ["a.dng", "b-HDR-2.dng", "b-HDR.dng", "b.dng", "c.dng"];
        assert_eq!(setup.files(), names);
        assert_eq!(setup.photos.iter().map(read).collect::<Vec<_>>(), originals);
    }

    #[test]
    fn test_nothing_stays_behind() {
        let mut setup = Setup::new();
        let progress = MergeProgress::default();
        progress.cancel();
        let result = setup.merge(&progress);
        assert!(
            matches!(result, Err(ServiceError::Merge(e)) if matches!(*e, MergeError::Cancelled))
        );

        let progress = MergeProgress::default();
        std::fs::remove_file(&setup.photos[2].path).unwrap();
        let result = setup.merge(&progress);
        assert!(
            matches!(result, Err(ServiceError::FileMissing(path)) if path == setup.photos[2].path)
        );

        // A virtual copy is no other exposure.
        setup.photos.remove(2);
        setup.photos[0] = setup.photos[1].clone();
        let result = setup.merge(&progress);
        assert!(
            matches!(result, Err(ServiceError::Merge(e)) if matches!(*e, MergeError::Count(_)))
        );
        assert_eq!(setup.files(), ["a.dng", "b.dng"]);
        assert_eq!(setup.catalog.count().unwrap(), 3);
    }

    #[test]
    fn test_panorama_of_photos_that_do_not_overlap() {
        let setup = Setup::new();
        let progress = MergeProgress::default();
        let options = PanoramaOptions::default();
        let merge = |photos: &[ImageRef]| {
            merge_photos_to_panorama(setup.catalog.path(), photos, options, &progress)
        };
        // A wall without structure shows nothing that fits.
        let result = merge(&setup.photos);
        assert!(
            matches!(result, Err(ServiceError::Merge(e)) if matches!(*e, MergeError::NoOverlap(_)))
        );
        let copy = setup.photos[0].clone();
        let result = merge(&[copy.clone(), copy]);
        assert!(
            matches!(result, Err(ServiceError::Merge(e)) if matches!(*e, MergeError::Count(_)))
        );
        assert_eq!(setup.files(), ["a.dng", "b.dng", "c.dng"]);
        assert_eq!(setup.catalog.count().unwrap(), 3);
    }

    #[test]
    fn test_names_are_never_taken() {
        let dir = tempfile::tempdir().unwrap();
        let photo = dir.path().join("IMG_1.CR2");
        let names = ["IMG_1-HDR.dng", "IMG_1-HDR-2.dng", "IMG_1-HDR-3.dng"];
        for name in names {
            let path = free_path(&photo, "HDR");
            assert_eq!(path, dir.path().join(name));
            std::fs::write(path, "").unwrap();
        }
    }
}
