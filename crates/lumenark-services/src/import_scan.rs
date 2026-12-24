//! Looking at the photos of a folder or a camera before importing them.
//!
//! The scan runs on threads of its own until it is dropped, because a camera cannot be opened
//! twice, and because thumbnails are only created for photos that are visible.

use std::collections::{HashMap, HashSet};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;

use chrono::NaiveDateTime;
use image::RgbaImage;
use lumenark_catalog::Catalog;
use lumenark_core::{EditGraph, ImageFormat, ImageId, ImageRef, compute_file_hash};
use lumenark_image::{Renderer, photo_info};
use tracing::warn;

use crate::error::ServiceError;
use crate::import::supported_format;
use crate::pairs::pair_files;
use crate::photo_import::{FailedFile, ImportProgress, ImportSource, find_photos};
use crate::thumbnails::{THUMBNAIL_SIZE, create_thumbnail};
use crate::usb_camera::{CameraConnection, CameraFile, UsbCamera};

/// How many thumbnails are created at the same time. Each needs memory for a complete photo.
const WORKERS: usize = 3;
/// Files store times with a precision of up to two seconds.
const TIME_TOLERANCE_SECONDS: i64 = 2;

/// A photo that can be imported.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportCandidate {
    /// Identifies the photo in [`crate::ImportOptions::selection`]. Photos on a camera have no
    /// path on disk, so theirs starts with the name of the camera.
    pub path: PathBuf,
    /// The JPEG that belongs to a RAW photo. It is imported if the selection contains it.
    pub companion: Option<PathBuf>,
    pub format: ImageFormat,
    /// Whether the library has the photo and its companion. `None` until its content was compared.
    pub is_imported: Option<bool>,
}

impl ImportCandidate {
    pub fn name(&self) -> String {
        let name = self.path.file_name().unwrap_or_default();
        name.to_string_lossy().into_owned()
    }

    /// All files of the photo.
    pub fn files(&self) -> impl Iterator<Item = &PathBuf> {
        std::iter::once(&self.path).chain(&self.companion)
    }
}

/// What to look at before an import.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScanOptions {
    pub source: ImportSource,
    /// Only for folders. A camera is always searched completely.
    pub include_subfolders: bool,
    /// Show the RAW and JPEG file of a photo as one.
    pub combines_pairs: bool,
}

/// News from a running scan. The numbers are positions in the list of candidates.
#[derive(Debug)]
pub enum ScanUpdate {
    /// All photos, sorted by path. Comes once, before everything else.
    Found {
        candidates: Vec<ImportCandidate>,
        /// Files in formats that are not supported.
        unsupported: usize,
        /// Folders that could not be read.
        failed: Vec<FailedFile>,
    },
    Checked {
        index: usize,
        is_imported: bool,
    },
    /// `None` if it could not be created.
    Thumbnail {
        index: usize,
        image: Option<RgbaImage>,
    },
    /// The source cannot be read. Nothing else follows.
    Failed(ServiceError),
}

/// A list of photos that grows while the user looks at it. Dropping it ends the scan soon.
pub struct ImportScan {
    shared: Arc<Shared>,
    updates: Receiver<ScanUpdate>,
    thread: Option<JoinHandle<()>>,
}

struct Shared {
    /// Only used to stop reading from the source.
    progress: ImportProgress,
    work: Mutex<Work>,
    /// There is something to do, or the scan ends.
    has_changed: Condvar,
}

#[derive(Default)]
struct Work {
    /// Photos that need a thumbnail, the most important one first.
    wanted: Vec<usize>,
    /// Thumbnails that are being created.
    running: HashSet<usize>,
}

/// What a worker does next.
enum Step {
    Thumbnail(usize),
    /// Compare the content of the next photo with the library.
    Check,
}

impl ImportScan {
    /// Look at the source on another thread, after the `previous` scan has ended.
    ///
    /// Calls `on_change` from there whenever there is an update.
    pub fn start(
        catalog: &Catalog,
        renderer: Arc<Renderer>,
        options: ScanOptions,
        previous: Option<Self>,
        on_change: impl Fn() + Send + Sync + 'static,
    ) -> Self {
        let shared = Arc::new(Shared {
            progress: ImportProgress::default(),
            work: Mutex::default(),
            has_changed: Condvar::new(),
        });
        let (sender, updates) = channel();
        let scanner = Scanner {
            catalog: catalog.path().to_path_buf(),
            renderer,
            shared: Arc::clone(&shared),
            updates: sender,
            on_change: Arc::new(on_change),
            combines_pairs: options.combines_pairs,
        };
        let thread = std::thread::spawn(move || {
            if let Some(previous) = previous {
                previous.stop();
            }
            let result = match options.source {
                ImportSource::Folder(folder) => {
                    scanner.scan_folder(&folder, options.include_subfolders)
                }
                ImportSource::Camera(camera) => scanner.scan_camera(&camera),
            };
            if let Err(e) = result
                && !scanner.shared.progress.is_cancelled()
            {
                scanner.send(ScanUpdate::Failed(e));
            }
        });
        Self {
            shared,
            updates,
            thread: Some(thread),
        }
    }

    pub fn next_update(&self) -> Option<ScanUpdate> {
        self.updates.try_recv().ok()
    }

    /// Create thumbnails of these photos next, instead of those that were requested before.
    pub fn request_thumbnails(&self, wanted: Vec<usize>) {
        let mut work = self.shared.lock();
        if work.wanted != wanted {
            work.wanted = wanted;
            self.shared.has_changed.notify_all();
        }
    }

    /// End the scan and wait until the camera can be used again. This can take a moment.
    pub fn stop(mut self) {
        self.shared.cancel();
        if let Some(thread) = self.thread.take()
            && thread.join().is_err()
        {
            warn!("Looking for photos ended because of a bug");
        }
    }
}

impl Drop for ImportScan {
    fn drop(&mut self) {
        self.shared.cancel();
    }
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, Work> {
        // The list is complete at any time.
        self.work.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn cancel(&self) {
        self.progress.cancel();
        // With the lock, so that no worker misses it between its check and waiting.
        let _work = self.lock();
        self.has_changed.notify_all();
    }

    /// Wait for something to do. `None` if the scan ends.
    fn next_step(&self, can_check: bool) -> Option<Step> {
        let mut work = self.lock();
        loop {
            if self.progress.is_cancelled() {
                return None;
            }
            let Work { wanted, running } = &mut *work;
            if let Some(position) = wanted.iter().position(|index| !running.contains(index)) {
                let index = wanted.remove(position);
                running.insert(index);
                return Some(Step::Thumbnail(index));
            }
            if can_check {
                return Some(Step::Check);
            }
            let changed = self.has_changed.wait(work);
            work = changed.unwrap_or_else(PoisonError::into_inner);
        }
    }
}

struct Scanner {
    catalog: PathBuf,
    renderer: Arc<Renderer>,
    shared: Arc<Shared>,
    updates: Sender<ScanUpdate>,
    on_change: Arc<dyn Fn() + Send + Sync>,
    combines_pairs: bool,
}

impl Scanner {
    fn send(&self, update: ScanUpdate) {
        // Fails only if nobody is interested any more.
        if self.updates.send(update).is_ok() {
            (self.on_change)();
        }
    }

    fn scan_folder(&self, folder: &Path, include_subfolders: bool) -> Result<(), ServiceError> {
        let mut found = find_photos(folder, include_subfolders, &self.shared.progress)?;
        found.files.sort();
        let catalog = Catalog::open(&self.catalog)?;
        let companions = self.companions(&found.files);
        let hidden: HashSet<_> = companions.values().collect();
        found.files.retain(|path| !hidden.contains(path));
        let mut candidates = Vec::new();
        for path in &found.files {
            let companion = companions.get(path).cloned();
            let is_known = catalog.has_file(path)?
                && (companion.as_ref()).map_or(Ok(true), |path| catalog.has_file(path))?;
            candidates.push(ImportCandidate {
                path: path.clone(),
                companion,
                format: supported_format(path)?,
                is_imported: is_known.then_some(true),
            });
        }
        let is_unchecked = |index: &usize| candidates[*index].is_imported.is_none();
        let mut unchecked = (0..candidates.len())
            .filter(is_unchecked)
            .collect::<Vec<_>>();
        // The first one is checked first.
        unchecked.reverse();
        self.send(ScanUpdate::Found {
            candidates: candidates.clone(),
            unsupported: found.unsupported,
            failed: found.failed,
        });

        let files = &found.files;
        std::thread::scope(|scope| {
            for _ in 1..WORKERS {
                let worker = self.clone_for_worker();
                scope.spawn(move || {
                    while let Some(Step::Thumbnail(index)) = worker.shared.next_step(false) {
                        worker.create_thumbnail(index, &files[index]);
                    }
                });
            }
            // One file after the other, because memory cards and disks are slower otherwise.
            while let Some(step) = self.shared.next_step(!unchecked.is_empty()) {
                match step {
                    Step::Thumbnail(index) => self.create_thumbnail(index, &files[index]),
                    Step::Check => {
                        if let Some(index) = unchecked.pop() {
                            let mut files = candidates[index].files();
                            let is_imported = files.all(|path| has_content(&catalog, path));
                            self.send(ScanUpdate::Checked { index, is_imported });
                        }
                    }
                }
            }
        });
        Ok(())
    }

    fn clone_for_worker(&self) -> Self {
        Self {
            catalog: self.catalog.clone(),
            renderer: Arc::clone(&self.renderer),
            shared: Arc::clone(&self.shared),
            updates: self.updates.clone(),
            on_change: Arc::clone(&self.on_change),
            combines_pairs: self.combines_pairs,
        }
    }

    /// The JPEG files that are a part of a RAW photo, by the RAW file.
    fn companions(&self, files: &[PathBuf]) -> HashMap<PathBuf, PathBuf> {
        if !self.combines_pairs {
            return HashMap::new();
        }
        let pairs = pair_files(files).into_iter();
        pairs.map(|(jpeg, raw)| (raw, jpeg)).collect()
    }

    fn create_thumbnail(&self, index: usize, path: &Path) {
        let graph = EditGraph::new(ImageId::new());
        // A damaged file must not end the scan.
        let create = AssertUnwindSafe(|| create_thumbnail(&self.renderer, path, &graph));
        let image = catch_unwind(create).unwrap_or_else(|_| {
            let error = std::io::Error::other("decoding failed because of a bug");
            Err(error.into())
        });
        self.send_thumbnail(index, image.map(|image| image.to_rgba8()));
    }

    fn send_thumbnail(&self, index: usize, image: Result<RgbaImage, ServiceError>) {
        let image = image.inspect_err(|e| warn!(error = %e, "No thumbnail"));
        let image = image.ok();
        let image = image.map(|image| self.renderer.display().convert_srgb(image));
        self.send(ScanUpdate::Thumbnail { index, image });
        self.shared.lock().running.remove(&index);
    }

    fn scan_camera(&self, camera: &UsbCamera) -> Result<(), ServiceError> {
        let connection = CameraConnection::open(camera)?;
        let (files, unreadable) = connection.find_files(&self.shared.progress)?;
        let count = files.len();
        let known = KnownPhotos::new(Catalog::open(&self.catalog)?.list_images()?);
        let photos = files.into_iter().filter_map(|file| {
            let format = supported_format(Path::new(file.name())).ok()?;
            Some((file.display_path(camera), format, file))
        });
        let mut photos: Vec<_> = photos.collect();
        let unsupported = count - photos.len();
        let paths: Vec<_> = photos.iter().map(|(path, ..)| path.clone()).collect();
        let companions = self.companions(&paths);
        // Whether the library has the JPEG files, which are not photos of their own.
        let mut hidden = HashMap::new();
        let jpegs: HashSet<_> = companions.values().collect();
        photos.retain(|(path, _, file)| {
            let is_photo = !jpegs.contains(path);
            if !is_photo {
                hidden.insert(path.clone(), known.contains(file));
            }
            is_photo
        });
        let candidates = photos.iter().map(|(path, format, file)| {
            let companion = companions.get(path).cloned();
            let has_companion = companion.as_ref().is_none_or(|path| hidden[path]);
            ImportCandidate {
                path: path.clone(),
                companion,
                format: *format,
                is_imported: Some(known.contains(file) && has_companion),
            }
        });
        let candidates = candidates.collect();
        self.send(ScanUpdate::Found {
            unsupported,
            candidates,
            failed: camera.unreadable_files(unreadable).into_iter().collect(),
        });
        // Only one thread can use the camera.
        while let Some(Step::Thumbnail(index)) = self.shared.next_step(false) {
            let image = connection.thumbnail(&photos[index].2);
            if matches!(image, Err(ServiceError::CameraDisconnected)) {
                return Err(ServiceError::CameraDisconnected);
            }
            let image = image.and_then(|bytes| read_thumbnail(&bytes));
            self.send_thumbnail(index, image);
        }
        Ok(())
    }
}

/// Whether the library has a file with the same content, like an import checks it.
fn has_content(catalog: &Catalog, path: &Path) -> bool {
    let find = || -> Result<bool, ServiceError> {
        let hash = compute_file_hash(path)?;
        let same = catalog.find_by_hash(&hash)?;
        if same.iter().any(|image| image.path.exists()) {
            return Ok(true);
        }
        let photo = catalog.photo_with_companion_hash(&hash)?;
        let companion = photo.and_then(|photo| photo.companion);
        Ok(companion.is_some_and(|path| path.exists()))
    };
    // The import tells the user about files that cannot be read.
    find().unwrap_or_else(|e| {
        warn!(path = %path.display(), error = %e, "Failed to compare photo");
        false
    })
}

/// Read the small picture that a camera has made.
fn read_thumbnail(bytes: &[u8]) -> Result<RgbaImage, ServiceError> {
    let image = image::load_from_memory(bytes);
    let image = image.map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    if image.width().max(image.height()) <= THUMBNAIL_SIZE {
        return Ok(image.to_rgba8());
    }
    let thumbnail = image.thumbnail(THUMBNAIL_SIZE, THUMBNAIL_SIZE);
    Ok(thumbnail.to_rgba8())
}

/// The time in the file of a photo.
fn original_time(path: &Path) -> Option<NaiveDateTime> {
    photo_info(path).ok()?.exif.captured_at
}

/// Photos of the library by their name, to recognize those on a camera. Comparing the content
/// would take as long as importing everything.
struct KnownPhotos(HashMap<String, Vec<(PathBuf, NaiveDateTime)>>);

impl KnownPhotos {
    fn new(images: Vec<ImageRef>) -> Self {
        let mut photos = HashMap::<_, Vec<_>>::new();
        for image in images {
            let Some(time) = image.captured_at else {
                continue;
            };
            for path in std::iter::once(image.path).chain(image.companion) {
                let name = path.file_name().unwrap_or_default().to_string_lossy();
                let same_name = photos.entry(name.to_lowercase()).or_default();
                same_name.push((path, time));
            }
        }
        Self(photos)
    }

    /// Whether name, size, and time are the same. Cameras use names again, and all RAW files of
    /// some have the same size. If in doubt, the photo counts as new, because nobody should
    /// miss it. The import compares the content.
    fn contains(&self, file: &CameraFile) -> bool {
        let same_name = self.0.get(&file.name().to_lowercase());
        let Some(file_time) = file.time() else {
            return false;
        };
        same_name.into_iter().flatten().any(|(path, time)| {
            let is_same = |time: NaiveDateTime| {
                (file_time - time).num_seconds().abs() <= TIME_TOLERANCE_SECONDS
            };
            std::fs::metadata(path).is_ok_and(|data| data.len() == file.size())
                // The user may have changed the time in the library.
                && (is_same(*time) || original_time(path).is_some_and(is_same))
        })
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use image::{Rgb, RgbImage};

    use super::*;
    use crate::photo_import::{Destination, ImportJob, ImportOptions, ImportReport};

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
            self.dir.path().join(path.split('/').collect::<PathBuf>())
        }

        fn photo(&self, path: &str, shade: u8) -> PathBuf {
            let path = self.path(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            RgbImage::from_pixel(60, 40, Rgb([shade; 3]))
                .save(&path)
                .unwrap();
            path
        }

        fn scan(&self, source: ImportSource, previous: Option<ImportScan>) -> ImportScan {
            let renderer = Arc::new(Renderer::cpu());
            let options = ScanOptions {
                source,
                include_subfolders: true,
                combines_pairs: true,
            };
            ImportScan::start(&self.catalog, renderer, options, previous, || {})
        }

        fn import(&self, source: ImportSource, selection: &[&Path]) -> ImportReport {
            let options = ImportOptions {
                source,
                include_subfolders: true,
                selection: Some(selection.iter().map(|path| path.to_path_buf()).collect()),
                destination: Some(Destination {
                    path: self.path("library"),
                    ..Destination::default()
                }),
                folder: None,
                new_folder: Some("Trip".into()),
                recreate_folders: false,
                template: Default::default(),
                combines_pairs: true,
                adjustments: None,
                keywords: Vec::new(),
            };
            let job = ImportJob::new(&self.catalog, options).unwrap();
            job.run(&ImportProgress::default()).unwrap()
        }
    }

    fn next(scan: &ImportScan) -> ScanUpdate {
        let start = Instant::now();
        loop {
            if let Some(update) = scan.next_update() {
                return update;
            }
            assert!(start.elapsed() < Duration::from_secs(20), "no update");
            std::thread::sleep(Duration::from_millis(2));
        }
    }

    fn candidates(scan: &ImportScan) -> (Vec<ImportCandidate>, usize) {
        match next(scan) {
            ScanUpdate::Found {
                candidates,
                unsupported,
                ..
            } => (candidates, unsupported),
            update => panic!("{update:?}"),
        }
    }

    #[test]
    fn test_photos_of_a_folder() {
        let setup = Setup::new();
        let known = setup.photo("card/a.png", 1);
        let same = setup.photo("card/sub/b.PNG", 1);
        let new = setup.photo("card/sub/c.png", 2);
        let broken = setup.path("card/sub/d.jpg");
        std::fs::write(&broken, "no image").unwrap();
        std::fs::write(setup.path("card/movie.mp4"), "").unwrap();
        std::fs::write(setup.path("card/a.png.xmp"), "").unwrap();
        let source = || ImportSource::Folder(setup.path("card"));
        assert_eq!(setup.import(source(), &[&known]).added, 1);
        assert!(!setup.path("library/c.png").exists(), "not selected");
        let folders = setup.catalog.folders().unwrap();
        assert_eq!(folders[0].name, "Trip");
        assert_eq!(
            setup.catalog.folder_contents().unwrap()[&folders[0].id].len(),
            1
        );

        let scan = setup.scan(source(), None);
        let (found, unsupported) = candidates(&scan);
        let paths: Vec<_> = found.iter().map(|found| &found.path).collect();
        assert_eq!(
            (paths, unsupported),
            (vec![&known, &same, &new, &broken], 1)
        );
        assert_eq!(found[1].name(), "b.PNG");
        let formats = [found[1].format, found[3].format];
        assert_eq!(formats, [ImageFormat::Png, ImageFormat::Jpeg]);
        for expected in [true, true, false, false].into_iter().enumerate() {
            let ScanUpdate::Checked { index, is_imported } = next(&scan) else {
                panic!("nothing else was requested");
            };
            assert_eq!((index, is_imported), expected);
        }

        scan.request_thumbnails(vec![2, 3]);
        for _ in 0..2 {
            let ScanUpdate::Thumbnail { index, image } = next(&scan) else {
                panic!("everything is checked");
            };
            assert_eq!(
                image.map(|image| image.dimensions()),
                (index == 2).then_some((60, 40))
            );
        }
        let scan = setup.scan(ImportSource::Folder(setup.path("missing")), Some(scan));
        assert!(matches!(next(&scan), ScanUpdate::Failed(_)));
        scan.stop();

        // Files that disappear in the meantime are reported.
        std::fs::remove_file(&new).unwrap();
        let report = setup.import(source(), &[&new]);
        assert_eq!((report.added, report.failed.len()), (0, 1));
    }

    #[test]
    fn test_photos_of_a_camera() {
        let setup = Setup::new();
        setup.photo("camera/DCIM/a.png", 1);
        setup.photo("camera/DCIM/b.png", 2);
        std::fs::write(setup.path("camera/DCIM/movie.mp4"), "").unwrap();
        let camera = crate::usb_camera::simulate_camera(setup.path("camera"));
        let source = || ImportSource::Camera(camera.clone());
        let scan = setup.scan(source(), None);
        let (found, unsupported) = candidates(&scan);
        assert_eq!((found.len(), unsupported), (2, 1));
        assert!(found.iter().all(|found| found.is_imported == Some(false)));
        // The simulated camera has no thumbnails.
        scan.request_thumbnails(vec![1]);
        let update = next(&scan);
        assert!(matches!(
            update,
            ScanUpdate::Thumbnail {
                index: 1,
                image: None
            }
        ));
        // The camera can be used again right after this.
        scan.stop();

        let missing = PathBuf::from("Camera/DCIM/x.png");
        let report = setup.import(source(), &[&found[1].path, &missing]);
        assert_eq!((report.added, report.failed.len()), (1, 1), "{report:?}");
        assert_eq!(report.failed[0].path, missing);
        assert!(setup.path("library/b.png").exists());
        assert!(!setup.path("library/a.png").exists());

        let scan = setup.scan(source(), None);
        let (found, _) = candidates(&scan);
        let is_imported: Vec<_> = found.iter().map(|found| found.is_imported).collect();
        assert_eq!(is_imported, [Some(false), Some(true)]);
        scan.stop();
        // Another photo with the same name and size.
        setup.photo("camera/DCIM/b.png", 3);
        let path = setup.path("camera/DCIM/b.png");
        let file = std::fs::File::options().write(true).open(path).unwrap();
        file.set_modified(std::time::UNIX_EPOCH + Duration::from_secs(1_600_000_000))
            .unwrap();
        let (found, _) = candidates(&setup.scan(source(), None));
        assert_eq!(found[1].is_imported, Some(false));
    }

    #[test]
    fn test_raw_and_jpeg_are_shown_as_one() {
        let setup = Setup::new();
        for folder in ["card", "camera/DCIM"] {
            let jpeg = setup.photo(&format!("{folder}/a.jpg"), 1);
            setup.photo(&format!("{folder}/b.jpg"), 2);
            std::fs::write(jpeg.with_extension("dng"), crate::pairs::sample_raw(1)).unwrap();
        }
        let camera = crate::usb_camera::simulate_camera(setup.path("camera"));
        for source in [
            ImportSource::Folder(setup.path("card")),
            ImportSource::Camera(camera),
        ] {
            let scan = setup.scan(source.clone(), None);
            let (found, _) = candidates(&scan);
            scan.stop();
            let names: Vec<_> = found.iter().map(ImportCandidate::name).collect();
            assert_eq!(names, ["a.dng", "b.jpg"]);
            assert!(found[0].companion.as_ref().unwrap().ends_with("a.jpg"));
            assert_eq!(found[1].companion, None);

            // Only the RAW file at first, so the photo is not complete.
            let is_first = setup.catalog.count().unwrap() == 0;
            let report = setup.import(source.clone(), &[&found[0].path]);
            assert_eq!(report.added, usize::from(is_first), "{report:?}");
            let files: Vec<_> = found[0].files().map(PathBuf::as_path).collect();
            let report = setup.import(source, &files);
            assert_eq!(report.combined, usize::from(is_first), "{report:?}");
            assert!(report.failed.is_empty());
        }
        let photo = setup.catalog.find_by_path(&setup.path("library/a.dng"));
        let companion = photo.unwrap().unwrap().companion;
        assert_eq!(companion, Some(setup.path("library/a.jpg")));
        let scan = setup.scan(ImportSource::Folder(setup.path("card")), None);
        candidates(&scan);
        for expected in [(0, true), (1, false)] {
            let ScanUpdate::Checked { index, is_imported } = next(&scan) else {
                panic!("nothing else was requested");
            };
            assert_eq!((index, is_imported), expected);
        }
    }

    #[test]
    fn test_thumbnails_of_cameras_are_small() {
        let mut bytes = std::io::Cursor::new(Vec::new());
        let image = RgbImage::from_pixel(1000, 500, Rgb([9; 3]));
        image
            .write_to(&mut bytes, image::ImageFormat::Jpeg)
            .unwrap();
        let thumbnail = read_thumbnail(bytes.get_ref()).unwrap();
        assert_eq!(thumbnail.dimensions(), (384, 192));
        assert!(read_thumbnail(b"no image").is_err());
    }
}
