//! Exporting many photos, with progress.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};

use lumenark_catalog::Catalog;
use lumenark_core::{
    ExportMetadata, ImageFormat, ImageId, OutputSharpening, ResizeTarget, WatermarkConfig,
};
use lumenark_image::{EncodeOptions, Renderer};
use tracing::warn;

use crate::develop::session::ImageSession;
use crate::error::ServiceError;
use crate::export::{ExportJob, ExportOutcome, OverwritePolicy};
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
    is_cancelled: AtomicBool,
    changes: Mutex<Vec<(ImageId, PhotoExport)>>,
}

impl ExportProgress {
    /// Number of finished photos and of all photos.
    pub fn photos(&self) -> (usize, usize) {
        let total = self.total.load(Ordering::Relaxed);
        (self.done.load(Ordering::Relaxed), total)
    }

    /// Stop after the current photo. Exported files stay.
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

/// Everything an export needs, except for the photos and the folder.
#[derive(Debug, Clone)]
pub struct ExportRun {
    /// Encoding options: color space, JPEG quality, bit depth.
    pub options: EncodeOptions,
    /// File format to encode to; DNG copies the original file.
    pub format: ImageFormat,
    /// Optional resize applied before encoding.
    pub resize: Option<ResizeTarget>,
    /// Optional output sharpening applied after resizing, before encoding.
    pub output_sharpening: Option<OutputSharpening>,
    /// What to do when the destination file exists.
    pub overwrite_policy: OverwritePolicy,
    /// Optional text watermark applied before encoding.
    pub watermark: Option<WatermarkConfig>,
    /// Which metadata the files contain. Copies of originals always have all of theirs.
    pub metadata: ExportMetadata,
}

/// Names without extension for the exported files, so that no two photos get the same one.
///
/// Photos of different folders and virtual copies often have the same file name. The first one
/// keeps it, and the others get a number. The same photos in the same order always get the same
/// names, so exporting them again replaces the right files.
pub fn export_names<'a>(filenames: impl IntoIterator<Item = &'a str>) -> Vec<String> {
    let mut used = HashSet::new();
    // Windows and macOS ignore the case.
    let mut is_free = |name: &str| used.insert(name.to_lowercase());
    let names = filenames.into_iter().map(|filename| {
        let stem = stem_of(filename);
        let mut name = stem.to_string();
        let mut number = 0;
        while !is_free(&name) {
            number += 1;
            name = format!("{stem}_{number}");
        }
        name
    });
    names.collect()
}

fn stem_of(filename: &str) -> &str {
    let stem = Path::new(filename).file_stem();
    stem.and_then(|stem| stem.to_str()).unwrap_or("export")
}

/// A photo to export.
#[derive(Debug, Clone)]
pub struct ExportItem {
    pub id: ImageId,
    /// Name of the original file.
    pub filename: String,
    /// Name of the new file without extension, from [`export_names`].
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
    pub fn new(items: Vec<ExportItem>, folder: &Path, run: ExportRun) -> Self {
        let items = items.into_iter().map(|item| {
            // Looks for a free name itself. A number in front of that would be confusing.
            let name = match run.overwrite_policy {
                OverwritePolicy::Rename => stem_of(&item.filename),
                _ => &item.name,
            };
            BatchItem {
                destination: folder.join(format!("{name}.{}", run.format.as_str())),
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
            progress.change(id, PhotoExport::Running);
            let state = match self.run.export(catalog, renderer, item) {
                Ok(ExportOutcome::Written(path)) => {
                    report.written.push(path.clone());
                    PhotoExport::Written(path)
                }
                Ok(ExportOutcome::Skipped(path)) => {
                    report.skipped.push(path.clone());
                    PhotoExport::Skipped(path)
                }
                Err(e) => {
                    warn!(error = %e, "Failed to export a photo");
                    report.failed.push(e.to_string());
                    PhotoExport::Failed(e.to_string())
                }
            };
            progress.change(id, state);
            progress.done.fetch_add(1, Ordering::Relaxed);
        }
        report.remaining = items.len();
        report
    }
}

impl ExportRun {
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
            .with_output_sharpening(self.output_sharpening)
            .with_metadata(self.metadata.clone())
            .with_watermark(self.watermark.clone()))
    }

    fn export(
        &self,
        catalog: Option<&Catalog>,
        renderer: &Renderer,
        item: BatchItem,
    ) -> Result<ExportOutcome, ServiceError> {
        if let Some(job) = item.job {
            return job.run(renderer);
        }
        let catalog = catalog.ok_or(ServiceError::Cancelled)?;
        let id = item.item.id;
        let (image, _) = catalog.get_image(id)?;
        if !image.path.exists() {
            return Err(ServiceError::FileMissing(image.path));
        }
        let loaded = load_photo(renderer, &image.path)?;
        let session = open_loaded(Some(catalog), loaded, Some(id))?;
        self.job(Some(catalog), &session, &item.destination)?
            .run(renderer)
    }
}

#[cfg(test)]
mod tests {
    use image::{Rgb, RgbImage};
    use lumenark_core::ColorSpace;
    use lumenark_image::{BitDepth, OutputColor};

    use super::*;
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
            let names = export_names(shades.iter().map(|_| "a.png"));
            let mut items = Vec::new();
            for (shade, name) in shades.iter().zip(names) {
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
                    name,
                });
            }
            Self {
                dir,
                catalog,
                renderer,
                items,
            }
        }

        fn batch(&self, items: &[ExportItem], overwrite_policy: OverwritePolicy) -> ExportBatch {
            let run = ExportRun {
                options: EncodeOptions {
                    color: OutputColor::Standard(ColorSpace::Srgb),
                    jpeg_quality: 90,
                    bit_depth: BitDepth::Eight,
                    is_hdr: false,
                },
                format: ImageFormat::Png,
                resize: None,
                output_sharpening: None,
                overwrite_policy,
                watermark: None,
                metadata: ExportMetadata::default(),
            };
            ExportBatch::new(items.to_vec(), &self.dir.path().join("out"), run)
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
    fn test_names_are_unique() {
        let names = export_names(["a.jpg", "a_1.jpg", "A.CR3", "a.b.jpg", "a.jpg"]);
        assert_eq!(names, ["a", "a_1", "A_2", "a.b", "a_3"]);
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
