//! Exporting many photos, with progress.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};

use lumenark_catalog::Catalog;
use lumenark_core::{
    ExportMetadata, ImageFormat, ImageId, ImageRef, OutputSharpening, ResizeTarget, WatermarkConfig,
};
use lumenark_image::{EncodeOptions, Renderer, Shot};
use tracing::warn;

use crate::develop::session::ImageSession;
use crate::error::ServiceError;
use crate::export::destination::{ExportDestination, stem_of};
use crate::export::{ExportJob, ExportOutcome, OverwritePolicy, Picture};
use crate::library::camera_jpeg::open_camera_jpeg;
use crate::open_photo::{load_photo, open_loaded};

/// What happened to a photo of an export so far.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PhotoExport {
    /// Not exported yet. Stays like this if the export was cancelled.
    Waiting,
    Running,
    Written(PathBuf),
    /// The file existed and was left as it was.
    Skipped(PathBuf),
    /// Why there is no file.
    Failed(String),
}

/// Progress of an export, shared between threads.
#[derive(Debug, Default)]
pub struct ExportProgress {
    done: AtomicUsize,
    total: AtomicUsize,
    /// How much of the current photo is enlarged, as the bits of an `f32`.
    part: AtomicU32,
    is_cancelled: AtomicBool,
    changes: Mutex<Vec<(ImageId, PhotoExport)>>,
}

impl ExportProgress {
    /// Number of finished photos and of all photos.
    pub fn photos(&self) -> (usize, usize) {
        let total = self.total.load(Ordering::Relaxed);
        (self.done.load(Ordering::Relaxed), total)
    }

    /// How much of the current photo is enlarged, from 0 to 1. Always 0 for other photos.
    pub fn part(&self) -> f32 {
        f32::from_bits(self.part.load(Ordering::Relaxed))
    }

    /// Stop after the current photo, or while it is enlarged. Exported files stay.
    pub fn cancel(&self) {
        self.is_cancelled.store(true, Ordering::Relaxed);
    }

    pub fn is_cancelled(&self) -> bool {
        self.is_cancelled.load(Ordering::Relaxed)
    }

    /// What happened since the last call, in this order.
    pub fn take_changes(&self) -> Vec<(ImageId, PhotoExport)> {
        let mut changes = self.changes.lock().unwrap_or_else(PoisonError::into_inner);
        std::mem::take(&mut changes)
    }

    fn change(&self, id: ImageId, state: PhotoExport) {
        let mut changes = self.changes.lock().unwrap_or_else(PoisonError::into_inner);
        changes.push((id, state));
    }
}

/// The result of an export.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BatchExportReport {
    pub written: Vec<PathBuf>,
    /// Files that existed.
    pub skipped: Vec<PathBuf>,
    /// Why photos were not exported.
    pub failed: Vec<String>,
    /// Photos that were not started, because the user cancelled.
    pub remaining: usize,
}

/// Everything an export needs, except for the photos.
#[derive(Debug, Clone)]
pub struct ExportRun {
    pub destination: ExportDestination,
    /// The chosen folder, for destinations that need one.
    pub folder: PathBuf,
    /// Encoding options: color space, JPEG quality, bit depth.
    pub options: EncodeOptions,
    /// File format to encode to; DNG copies the original file.
    pub format: ImageFormat,
    /// Whether to export the JPEG of RAW and JPEG pairs without edits, instead of the RAW photo.
    /// Copies of originals are always the RAW file.
    pub uses_camera_jpeg: bool,
    /// Optional resize applied before encoding.
    pub resize: Option<ResizeTarget>,
    /// Whether a network enlarges photos that are smaller than `resize`.
    pub enlarges: bool,
    /// Optional output sharpening applied after resizing, before encoding.
    pub output_sharpening: Option<OutputSharpening>,
    /// What to do when the destination file exists.
    pub overwrite_policy: OverwritePolicy,
    /// Optional watermark applied before encoding.
    pub watermark: Option<WatermarkConfig>,
    /// Which metadata the files contain. Copies of originals always have all of theirs.
    pub metadata: ExportMetadata,
}

/// A photo to export.
#[derive(Debug, Clone)]
pub struct ExportItem {
    pub id: ImageId,
    /// Name of the original file.
    pub filename: String,
    /// Folder of the new file and its name without extension, from [`ExportTargets`].
    ///
    /// [`ExportTargets`]: crate::export::ExportTargets
    pub folder: PathBuf,
    pub name: String,
}

struct BatchItem {
    item: ExportItem,
    destination: PathBuf,
    /// Set for a photo that is open.
    job: Option<ExportJob>,
}

/// An export of one or many photos, which can run on another thread.
pub struct ExportBatch {
    items: Vec<BatchItem>,
    run: ExportRun,
}

impl ExportBatch {
    pub fn new(items: Vec<ExportItem>, mut run: ExportRun) -> Self {
        run.overwrite_policy = run.destination.policy(run.overwrite_policy);
        let items = items.into_iter().map(|item| {
            // Looks for a free name itself. A number in front of that would be confusing.
            let name = match run.overwrite_policy {
                OverwritePolicy::Rename => stem_of(&item.filename),
                _ => &item.name,
            };
            BatchItem {
                destination: item.folder.join(format!("{name}.{}", run.format.as_str())),
                item,
                job: None,
            }
        });
        Self {
            items: items.collect(),
            run,
        }
    }

    /// Export this photo with its edits as they are now, which may not be saved yet. Ignored if
    /// the photo is not part of the export.
    pub fn use_session(
        &mut self,
        catalog: Option<&Catalog>,
        session: &ImageSession,
    ) -> Result<(), ServiceError> {
        let id = session.image_ref().id;
        // It is read later, because that is slow.
        if let Some(catalog) = catalog
            && self.run.takes_camera_jpeg(&catalog.get_image(id)?.0)
        {
            return Ok(());
        }
        if let Some(item) = self.items.iter_mut().find(|item| item.item.id == id) {
            item.job = Some(self.run.job(catalog, session, &item.destination)?);
        }
        Ok(())
    }

    /// Export all photos. A photo that fails does not stop the others.
    pub fn run(
        self,
        catalog: Option<&Catalog>,
        renderer: &Renderer,
        progress: &ExportProgress,
    ) -> BatchExportReport {
        let mut report = BatchExportReport::default();
        progress.total.store(self.items.len(), Ordering::Relaxed);
        let mut items = self.items.into_iter();
        while !progress.is_cancelled()
            && let Some(item) = items.next()
        {
            let id = item.item.id;
            progress.part.store(0, Ordering::Relaxed);
            progress.change(id, PhotoExport::Running);
            let state = match self.run.export(catalog, renderer, item, progress) {
                Ok(ExportOutcome::Written(path)) => {
                    report.written.push(path.clone());
                    PhotoExport::Written(path)
                }
                Ok(ExportOutcome::Skipped(path)) => {
                    report.skipped.push(path.clone());
                    PhotoExport::Skipped(path)
                }
                Err(ServiceError::Cancelled) if progress.is_cancelled() => {
                    progress.change(id, PhotoExport::Waiting);
                    report.remaining = 1;
                    break;
                }
                Err(e) => {
                    warn!(error = %e, "Failed to export a photo");
                    report.failed.push(e.to_string());
                    PhotoExport::Failed(e.to_string())
                }
            };
            progress.change(id, state);
            progress.part.store(0, Ordering::Relaxed);
            progress.done.fetch_add(1, Ordering::Relaxed);
        }
        report.remaining += items.len();
        report
    }
}

impl ExportRun {
    fn takes_camera_jpeg(&self, image: &ImageRef) -> bool {
        self.uses_camera_jpeg && self.format != ImageFormat::Dng && image.companion.is_some()
    }

    fn job(
        &self,
        catalog: Option<&Catalog>,
        session: &ImageSession,
        destination: &Path,
    ) -> Result<ExportJob, ServiceError> {
        let policy = self.overwrite_policy;
        let options = self.options.clone();
        let job =
            ExportJob::with_resize(catalog, session, destination, options, self.resize, policy)?;
        Ok(job
            .with_enlargement(self.enlarges)
            .with_output_sharpening(self.output_sharpening)
            .with_metadata(self.metadata.clone())
            .with_watermark(self.watermark.clone()))
    }

    fn export(
        &self,
        catalog: Option<&Catalog>,
        renderer: &Renderer,
        item: BatchItem,
        progress: &ExportProgress,
    ) -> Result<ExportOutcome, ServiceError> {
        let on_progress = |done: f32| {
            progress.part.store(done.to_bits(), Ordering::Relaxed);
            !progress.is_cancelled()
        };
        if let Some(job) = item.job {
            self.create_folder(&item.destination)?;
            return job.run_while(renderer, &on_progress);
        }
        let catalog = catalog.ok_or(ServiceError::Cancelled)?;
        let id = item.item.id;
        let (_, job) = self.open(catalog, renderer, id, &item.destination)?;
        self.create_folder(&item.destination)?;
        job.run_while(renderer, &on_progress)
    }

    /// Open a photo of the catalog, or its JPEG.
    fn open(
        &self,
        catalog: &Catalog,
        renderer: &Renderer,
        id: ImageId,
        destination: &Path,
    ) -> Result<(ImageSession, ExportJob), ServiceError> {
        let (image, _) = catalog.get_image(id)?;
        if self.takes_camera_jpeg(&image) {
            let session = open_camera_jpeg(renderer, &image)?;
            let job = self.job(Some(catalog), &session, destination)?;
            return Ok((session, job.without_edits()));
        }
        if !image.path.exists() {
            return Err(ServiceError::FileMissing(image.path));
        }
        let loaded = load_photo(renderer, &image.path)?;
        let session = open_loaded(Some(catalog), loaded, Some(id))?;
        let job = self.job(Some(catalog), &session, destination)?;
        Ok((session, job))
    }

    /// Export a photo with its saved edits into memory. Also returns what its camera stored. Networks can need minutes
    /// for the edits, so they ask `goes_on` again and again.
    pub(crate) fn picture(
        &self,
        catalog: &Catalog,
        renderer: &Renderer,
        id: ImageId,
        goes_on: &(dyn Fn() -> bool + Sync),
    ) -> Result<(Picture, Shot), ServiceError> {
        let (session, job) = self.open(catalog, renderer, id, Path::new(""))?;
        Ok((
            job.picture(renderer, self.format, &|_| goes_on())?,
            session.shot().clone(),
        ))
    }

    /// Create the folder of a file inside of the chosen one. That one must exist: its drive could
    /// have been removed.
    fn create_folder(&self, file: &Path) -> Result<(), ServiceError> {
        if self.destination == ExportDestination::LibraryFolders
            && self.folder.is_dir()
            && let Some(folder) = file.parent()
        {
            std::fs::create_dir_all(folder)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use image::{Rgb, RgbImage};
    use lumenark_catalog::Companion;
    use lumenark_core::{ColorSpace, MetadataChoice, MetadataParts, WatermarkKind};
    use lumenark_image::{BitDepth, OutputColor, photo_info};

    use super::*;
    use crate::export::{ExportTargets, add_logo, logo_folder};
    use crate::library::Library;
    use crate::open_photo::open_image;

    struct Setup {
        dir: tempfile::TempDir,
        catalog: Catalog,
        renderer: Renderer,
        items: Vec<ExportItem>,
    }

    impl Setup {
        /// Photos with the same name in different folders.
        fn new(shades: &[u8]) -> Self {
            let dir = tempfile::tempdir().unwrap();
            std::fs::create_dir(dir.path().join("out")).unwrap();
            let catalog = Catalog::create(&dir.path().join("test.lumcat")).unwrap();
            let renderer = Renderer::cpu();
            let mut items = Vec::new();
            for shade in shades {
                let folder = dir.path().join(shade.to_string());
                std::fs::create_dir(&folder).unwrap();
                let path = folder.join("a.png");
                RgbImage::from_pixel(6, 4, Rgb([*shade; 3]))
                    .save(&path)
                    .unwrap();
                let session = open_image(Some(&catalog), &renderer, &path).unwrap();
                items.push(ExportItem {
                    id: session.image_ref().id,
                    filename: "a.png".into(),
                    folder: PathBuf::new(),
                    name: String::new(),
                });
            }
            let mut setup = Self {
                dir,
                catalog,
                renderer,
                items,
            };
            setup.choose(ExportDestination::Folder);
            setup
        }

        fn out(&self) -> PathBuf {
            self.dir.path().join("out")
        }

        fn choose(&mut self, destination: ExportDestination) {
            let library = Library::load(&self.catalog).unwrap();
            let out = self.out();
            let format = ImageFormat::Png;
            let mut targets = ExportTargets::new(&library, None, destination, &out, None, format);
            for item in &mut self.items {
                (item.folder, item.name) = targets.find(item.id, &item.filename, None);
            }
        }

        fn batch(&self, items: &[ExportItem], overwrite_policy: OverwritePolicy) -> ExportBatch {
            self.batch_to(ExportDestination::Folder, items, overwrite_policy)
        }

        fn batch_to(
            &self,
            destination: ExportDestination,
            items: &[ExportItem],
            overwrite_policy: OverwritePolicy,
        ) -> ExportBatch {
            let run = ExportRun {
                destination,
                folder: self.out(),
                options: EncodeOptions {
                    color: OutputColor::Standard(ColorSpace::Srgb),
                    jpeg_quality: 90,
                    bit_depth: BitDepth::Eight,
                    is_lossless: false,
                    is_hdr: false,
                },
                format: ImageFormat::Png,
                uses_camera_jpeg: false,
                resize: None,
                enlarges: false,
                output_sharpening: None,
                overwrite_policy,
                watermark: None,
                metadata: ExportMetadata::default(),
            };
            ExportBatch::new(items.to_vec(), run)
        }

        fn export(&self, items: &[ExportItem], policy: OverwritePolicy) -> BatchExportReport {
            let progress = ExportProgress::default();
            let batch = self.batch(items, policy);
            batch.run(Some(&self.catalog), &self.renderer, &progress)
        }

        /// The shades of all exported files, by name.
        fn files(&self) -> Vec<(String, u8)> {
            let files = std::fs::read_dir(self.dir.path().join("out")).unwrap();
            let mut files: Vec<_> = files
                .map(|file| {
                    let file = file.unwrap();
                    let image = image::open(file.path()).unwrap().to_rgb8();
                    let name = file.file_name().into_string().unwrap();
                    (name, image.get_pixel(0, 0)[0])
                })
                .collect();
            files.sort();
            files
        }
    }

    fn files(expected: &[(&str, u8)]) -> Vec<(String, u8)> {
        let files = expected.iter();
        files
            .map(|(name, shade)| (name.to_string(), *shade))
            .collect()
    }

    #[test]
    fn test_photos_with_the_same_name_do_not_replace_each_other() {
        let setup = Setup::new(&[10, 100, 200]);
        let expected = files(&[("a.png", 10), ("a_1.png", 100), ("a_2.png", 200)]);
        for _ in 0..2 {
            // The second time, every photo replaces its own file.
            let report = setup.export(&setup.items, OverwritePolicy::Overwrite);
            assert_eq!((report.written.len(), report.failed.len()), (3, 0));
            assert_eq!(setup.files(), expected);
        }
        let report = setup.export(&setup.items, OverwritePolicy::Skip);
        assert_eq!((report.written.len(), report.skipped.len()), (0, 3));

        let report = setup.export(&setup.items[..1], OverwritePolicy::Rename);
        assert!(report.written[0].ends_with("a_3.png"));
    }

    #[test]
    fn test_enlarged_files() {
        let setup = Setup::new(&[100]);
        let small = image::open(setup.dir.path().join("100").join("a.png")).unwrap();
        let export = |enlarges, is_hdr| {
            let mut batch = setup.batch(&setup.items, OverwritePolicy::Overwrite);
            batch.run.resize = Some(ResizeTarget::Percent(300));
            batch.run.enlarges = enlarges;
            if is_hdr {
                batch.run.format = ImageFormat::Jpeg;
                batch.run.options.is_hdr = true;
                for item in &mut batch.items {
                    item.destination.set_extension("jpg");
                }
            }
            let progress = ExportProgress::default();
            let report = batch.run(Some(&setup.catalog), &setup.renderer, &progress);
            assert_eq!((report.failed, progress.part()), (Vec::new(), 0.0));
            image::open(&report.written[0]).unwrap()
        };
        let size = |image: &image::DynamicImage| (image.width(), image.height());
        let expected = (small.width() * 3, small.height() * 3);
        assert_eq!(size(&export(false, false)), size(&small));
        let large = export(true, false);
        assert_eq!(size(&large), expected);
        assert!(large.to_rgb8().get_pixel(1, 1)[0].abs_diff(100) <= 3);
        assert_eq!(size(&export(true, true)), expected);
    }

    #[test]
    fn test_files_with_megapixels() {
        let setup = Setup::new(&[100]);
        // A tall photo with 1.2 megapixels instead of the tiny one.
        let original = setup.dir.path().join("100").join("a.png");
        let export = |tenths| {
            image::RgbImage::new(1000, 1200).save(&original).unwrap();
            let mut batch = setup.batch(&setup.items, OverwritePolicy::Overwrite);
            batch.run.resize = Some(ResizeTarget::Megapixels { tenths });
            let progress = ExportProgress::default();
            let report = batch.run(Some(&setup.catalog), &setup.renderer, &progress);
            assert!(report.failed.is_empty(), "{:?}", report.failed);
            image::image_dimensions(&report.written[0]).unwrap()
        };
        assert_eq!(export(3), (500, 600));
        assert_eq!(export(50), (1000, 1200), "not enlarged");
    }

    #[test]
    fn test_logo_is_in_the_files_or_there_are_none() {
        let setup = Setup::new(&[100]);
        let original = setup.dir.path().join("100").join("a.png");
        image::RgbImage::new(200, 100).save(&original).unwrap();
        let before = std::fs::read(&original).unwrap();
        let logo = setup.dir.path().join("Studio.png");
        let green = image::Rgba([0, 255, 0, 255]);
        image::RgbaImage::from_pixel(20, 20, green)
            .save(&logo)
            .unwrap();
        let folder = logo_folder(&setup.catalog);
        let watermark = WatermarkConfig {
            kind: WatermarkKind::Logo,
            logo: Some(add_logo(&folder, &logo).unwrap()),
            opacity: 1.0,
            ..WatermarkConfig::default()
        };
        let export = |format: ImageFormat, is_hdr| {
            let mut run = setup.batch(&setup.items, OverwritePolicy::Overwrite).run;
            run.watermark = Some(watermark.clone());
            run.format = format;
            run.options.is_hdr = is_hdr;
            let batch = ExportBatch::new(setup.items.clone(), run);
            batch.run(
                Some(&setup.catalog),
                &setup.renderer,
                &ExportProgress::default(),
            )
        };
        for is_hdr in [false, true] {
            let report = export(ImageFormat::Jpeg, is_hdr);
            assert!(report.failed.is_empty(), "{:?}", report.failed);
            let image = image::open(&report.written[0]).unwrap().to_rgb8();
            // 30 pixels at the bottom right, with a margin of 4.
            assert!(image.get_pixel(180, 80)[1] > 200, "{is_hdr}");
            assert!(image.get_pixel(160, 60)[1] < 30, "{is_hdr}");
            std::fs::remove_file(&report.written[0]).unwrap();
        }
        assert_eq!(std::fs::read(&original).unwrap(), before);

        std::fs::remove_dir_all(&folder).unwrap();
        let report = export(ImageFormat::Jpeg, false);
        assert_eq!(report.written.len(), 0);
        assert!(
            report.failed[0].contains("Studio.png"),
            "{:?}",
            report.failed
        );
        assert!(setup.files().is_empty(), "no file without the watermark");
    }

    #[test]
    fn test_stopping_while_enlarging_leaves_no_file() {
        let setup = Setup::new(&[100]);
        let mut run = setup.batch(&setup.items, OverwritePolicy::Error).run;
        run.resize = Some(ResizeTarget::Percent(200));
        run.enlarges = true;
        let path = setup.dir.path().join("large.png");
        let id = setup.items[0].id;
        let (_, job) = run
            .open(&setup.catalog, &setup.renderer, id, &path)
            .unwrap();
        let result = job.run_while(&setup.renderer, &|_| false);
        assert!(matches!(result, Err(ServiceError::Cancelled)));
        assert!(!path.exists());
    }

    #[test]
    fn test_folders_of_the_library_are_created() {
        let mut setup = Setup::new(&[10, 100]);
        let folder = setup.catalog.create_folder(None, "Italy").unwrap();
        let id = setup.items[1].id;
        setup.catalog.add_to_folder(folder, &[id]).unwrap();
        let destination = ExportDestination::LibraryFolders;
        setup.choose(destination);
        let export = || {
            let policy = OverwritePolicy::Overwrite;
            let batch = setup.batch_to(destination, &setup.items, policy);
            let progress = ExportProgress::default();
            batch.run(Some(&setup.catalog), &setup.renderer, &progress)
        };
        let expected = [
            setup.out().join("a.png"),
            setup.out().join("Italy").join("a.png"),
        ];
        assert_eq!(export().written, expected);

        // The drive was removed. Nothing is written to its empty mount point.
        std::fs::remove_dir_all(setup.out()).unwrap();
        assert_eq!(export().failed.len(), 2);
        assert!(!setup.out().exists());
    }

    #[test]
    fn test_nothing_is_replaced_next_to_originals() {
        let mut setup = Setup::new(&[10, 100]);
        let destination = ExportDestination::Originals;
        setup.choose(destination);
        let folder = |shade: &str| setup.dir.path().join(shade);
        // The user has this file, but it is not in the library.
        std::fs::write(folder("100").join("a_1.png"), "mine").unwrap();
        let originals = ["10", "100"].map(|shade| folder(shade).join("a.png"));
        let before = originals
            .each_ref()
            .map(|path| std::fs::read(path).unwrap());
        let export = |policy| {
            let batch = setup.batch_to(destination, &setup.items, policy);
            let progress = ExportProgress::default();
            batch.run(Some(&setup.catalog), &setup.renderer, &progress)
        };
        let files = |names: [&str; 2]| [folder("10").join(names[0]), folder("100").join(names[1])];
        let report = export(OverwritePolicy::Overwrite);
        assert_eq!(report.written, files(["a_1.png", "a_2.png"]));
        let report = export(OverwritePolicy::Skip);
        assert_eq!(report.skipped, files(["a_1.png", "a_1.png"]));
        assert_eq!(export(OverwritePolicy::Error).failed.len(), 2);

        let after = originals
            .each_ref()
            .map(|path| std::fs::read(path).unwrap());
        assert!(before == after);
        let own = std::fs::read(folder("100").join("a_1.png")).unwrap();
        assert_eq!(own, b"mine");
    }

    /// The edits are enough. Nobody has to turn it on in the export as well.
    #[test]
    fn test_enlarged_edits_are_exported_with_their_size() {
        let setup = Setup::new(&[100, 50]);
        let photo = setup.dir.path().join("100").join("a.png");
        let mut session = open_image(Some(&setup.catalog), &setup.renderer, &photo).unwrap();
        session.set_enlargement(Some(lumenark_core::Enlargement {
            times: 3,
            ..Default::default()
        }));
        session.finish_step();
        session.save(&setup.catalog).unwrap();
        let sizes = |resize| {
            let mut batch = setup.batch(&setup.items, OverwritePolicy::Overwrite);
            batch.run.resize = resize;
            let progress = ExportProgress::default();
            let report = batch.run(Some(&setup.catalog), &setup.renderer, &progress);
            assert_eq!(report.failed, [""; 0]);
            let sizes = report.written.iter();
            let sizes = sizes.map(|path| image::image_dimensions(path).unwrap());
            sizes.collect::<Vec<_>>()
        };
        assert_eq!(sizes(None), [(18, 12), (6, 4)]);
        assert_eq!(sizes(Some(ResizeTarget::LongEdge(12))), [(12, 8), (6, 4)]);
        assert_eq!(sizes(Some(ResizeTarget::LongEdge(3))), [(3, 2), (3, 2)]);

        // Pictures for a Hub run the network as well, and can be stopped.
        let run = setup.batch(&setup.items, OverwritePolicy::Error).run;
        let id = setup.items[0].id;
        let picture = |goes_on: bool| run.picture(&setup.catalog, &setup.renderer, id, &|| goes_on);
        assert_eq!(picture(true).unwrap().0.size, (18, 12));
        assert!(matches!(picture(false), Err(ServiceError::Cancelled)));
    }

    /// Other networks and rendering can take a minute, only to fail then.
    #[test]
    fn test_size_is_checked_before_anything_else() {
        let setup = Setup::new(&[100]);
        let path = setup.dir.path().join("wide.png");
        RgbImage::new(16_400, 2).save(&path).unwrap();
        let mut session = open_image(Some(&setup.catalog), &setup.renderer, &path).unwrap();
        session.set_ai_denoise(Some(Default::default()));
        session.set_enlargement(Some(lumenark_core::Enlargement {
            times: 4,
            ..Default::default()
        }));
        session.finish_step();
        session.save(&setup.catalog).unwrap();
        assert!(session.denoise_job().is_some());
        let run = setup.batch(&setup.items, OverwritePolicy::Error).run;
        let id = session.image_ref().id;
        // The removal of the noise would be the first to ask whether to go on.
        let result = run.picture(&setup.catalog, &setup.renderer, id, &|| false);
        assert!(matches!(
            result,
            Err(ServiceError::TooLargeToEnlarge { width: 65_600, .. })
        ));
    }

    #[test]
    fn test_camera_jpeg_is_exported_without_edits() {
        let mut setup = Setup::new(&[10, 100]);
        // The second photo has no JPEG.
        let photo = setup.dir.path().join("10").join("a.png");
        let path = setup.dir.path().join("10").join("a.jpg");
        RgbImage::from_pixel(9, 5, Rgb([200; 3]))
            .save(&path)
            .unwrap();
        let file_hash = "b".into();
        let companion = Companion { path, file_hash };
        setup.catalog.set_companion(&photo, &companion).unwrap();
        for item in &mut setup.items {
            item.filename = "a.CR3".into();
        }
        setup.catalog.set_rating(&[setup.items[0].id], 4).unwrap();
        let mut session = open_image(Some(&setup.catalog), &setup.renderer, &photo).unwrap();
        session.graph_mut().geometry.quarter_turns = 1;
        session.set_enlargement(Some(Default::default()));
        session.save(&setup.catalog).unwrap();

        let mut batch = setup.batch(&setup.items, OverwritePolicy::Overwrite);
        batch.run.uses_camera_jpeg = true;
        batch.run.metadata = ExportMetadata {
            choice: MetadataChoice::Custom,
            custom: MetadataParts {
                edits: true,
                ..MetadataParts::ALL
            },
            ..ExportMetadata::default()
        };
        batch.use_session(Some(&setup.catalog), &session).unwrap();
        let progress = ExportProgress::default();
        let report = batch.run(Some(&setup.catalog), &setup.renderer, &progress);
        assert_eq!(report.failed, [""; 0]);
        let sizes = report.written.iter();
        let sizes = sizes.map(|path| image::image_dimensions(path).unwrap());
        assert_eq!(sizes.collect::<Vec<_>>(), [(9, 5), (6, 4)]);
        assert_eq!(setup.files()[0], ("a.png".into(), 200));
        let xmp = photo_info(&report.written[0]).unwrap().xmp.unwrap();
        assert!(
            xmp.contains("Rating") && !xmp.contains("EditGraph"),
            "{xmp}"
        );

        std::fs::remove_file(&companion.path).unwrap();
        let mut batch = setup.batch(&setup.items[..1], OverwritePolicy::Overwrite);
        batch.run.uses_camera_jpeg = true;
        let report = batch.run(Some(&setup.catalog), &setup.renderer, &progress);
        assert!(report.failed[0].contains("a.jpg"), "{:?}", report.failed);
    }

    #[test]
    fn test_second_file_of_a_pair_is_an_original() {
        let setup = Setup::new(&[10]);
        let photo = setup.dir.path().join("10").join("a.png");
        let companion = Companion {
            path: setup.out().join("a.png"),
            file_hash: "b".into(),
        };
        std::fs::write(&companion.path, "camera").unwrap();
        setup.catalog.set_companion(&photo, &companion).unwrap();
        let report = setup.export(&setup.items, OverwritePolicy::Overwrite);
        assert_eq!((report.written.len(), report.failed.len()), (0, 1));
        assert_eq!(std::fs::read(&companion.path).unwrap(), b"camera");

        // Its place stays free if the file is missing for some time.
        std::fs::remove_file(&companion.path).unwrap();
        let report = setup.export(&setup.items, OverwritePolicy::Rename);
        assert_eq!(report.written, [setup.out().join("a_1.png")]);
    }

    #[test]
    fn test_failed_photos_can_be_retried() {
        let setup = Setup::new(&[10, 100]);
        let original = setup.dir.path().join("10").join("a.png");
        let moved = setup.dir.path().join("moved.png");
        std::fs::rename(&original, &moved).unwrap();
        let progress = ExportProgress::default();
        let batch = setup.batch(&setup.items, OverwritePolicy::Overwrite);
        let report = batch.run(Some(&setup.catalog), &setup.renderer, &progress);
        assert_eq!((report.written.len(), report.failed.len()), (1, 1));
        assert!(report.failed[0].contains(&original.display().to_string()));
        assert_eq!(progress.photos(), (2, 2));
        let changes = progress.take_changes();
        let [first, second] = [&setup.items[0], &setup.items[1]].map(|item| item.id);
        assert_eq!(changes[0], (first, PhotoExport::Running));
        assert!(matches!(&changes[1], (id, PhotoExport::Failed(_)) if *id == first));
        assert_eq!(changes[2], (second, PhotoExport::Running));
        assert!(matches!(&changes[3], (id, PhotoExport::Written(_)) if *id == second));
        assert!(progress.take_changes().is_empty());

        // It does not replace the photo that was exported before.
        std::fs::rename(&moved, &original).unwrap();
        setup.export(&setup.items[..1], OverwritePolicy::Overwrite);
        assert_eq!(setup.files(), files(&[("a.png", 10), ("a_1.png", 100)]));
    }

    #[test]
    fn test_cancelled_export_starts_no_photo() {
        let setup = Setup::new(&[10, 100]);
        let progress = ExportProgress::default();
        progress.cancel();
        let batch = setup.batch(&setup.items, OverwritePolicy::Overwrite);
        let report = batch.run(Some(&setup.catalog), &setup.renderer, &progress);
        assert_eq!(report.remaining, 2);
        assert!(progress.take_changes().is_empty() && setup.files().is_empty());
    }

    #[test]
    fn test_open_photo_is_exported_with_unsaved_edits() {
        let setup = Setup::new(&[10, 100]);
        let path = setup.dir.path().join("100").join("a.png");
        let mut session = open_image(Some(&setup.catalog), &setup.renderer, &path).unwrap();
        session.graph_mut().geometry.quarter_turns = 1;
        let mut batch = setup.batch(&setup.items, OverwritePolicy::Overwrite);
        batch.use_session(Some(&setup.catalog), &session).unwrap();
        let progress = ExportProgress::default();
        let report = batch.run(Some(&setup.catalog), &setup.renderer, &progress);
        let sizes = report
            .written
            .iter()
            .map(|path| image::image_dimensions(path).unwrap());
        assert_eq!(sizes.collect::<Vec<_>>(), [(6, 4), (4, 6)]);
    }
}
