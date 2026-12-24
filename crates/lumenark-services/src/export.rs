//! Exporting edited images.

use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use lumenark_catalog::{Catalog, PhotoMetadata};
use lumenark_core::{
    EditGraph, ExportMetadata, ImageFormat, ImageId, MetadataParts, OutputSharpening, ResizeTarget,
    WatermarkConfig,
};
use lumenark_image::{
    EncodeOptions, ExifInfo, Metadata, Photo, Renderer, apply_watermark, encode_image,
    resize_image, sharpen_for_export,
};
use same_file::Handle;
use serde::{Deserialize, Serialize};
use tracing::info;

use crate::error::ServiceError;
use crate::import::load_photo;
use crate::session::ImageSession;
use crate::sidecar::metadata_of;
use crate::xmp;

/// How to handle the case where the export destination already exists.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OverwritePolicy {
    /// Return an error if the destination exists (let the caller decide).
    #[default]
    Error,
    /// Automatically rename with `_1`, `_2`, etc. suffix until a free name is found.
    Rename,
    /// Silently skip the export if the destination exists.
    Skip,
    /// Overwrite the existing file (only allowed for non-originals).
    Overwrite,
}

/// What an export did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExportOutcome {
    /// The image was written to this path.
    Written(PathBuf),
    /// The destination already existed and was left as it was.
    Skipped(PathBuf),
}

/// Render the session's edits and write the result to `destination`.
///
/// Fails without writing anything if `destination` is an original image.
/// Overwriting a previous export is allowed.
pub fn export_image(
    catalog: Option<&Catalog>,
    renderer: &Renderer,
    session: &ImageSession,
    destination: &Path,
    options: EncodeOptions,
) -> Result<(), ServiceError> {
    export_image_with_policy(
        catalog,
        renderer,
        session,
        destination,
        options,
        OverwritePolicy::Overwrite,
    )?;
    Ok(())
}

/// Export with an explicit choice for a destination that already exists.
pub fn export_image_with_policy(
    catalog: Option<&Catalog>,
    renderer: &Renderer,
    session: &ImageSession,
    destination: &Path,
    options: EncodeOptions,
    policy: OverwritePolicy,
) -> Result<ExportOutcome, ServiceError> {
    ExportJob::new(catalog, session, destination, options, policy)?.run(renderer)
}

/// An export of the edits as they are now, which can run on another thread.
pub struct ExportJob {
    photo: Arc<Photo>,
    metadata: Arc<Metadata>,
    graph: EditGraph,
    /// Files that must not be overwritten.
    originals: Vec<PathBuf>,
    /// Path of the original source file, for DNG copy export.
    source_path: PathBuf,
    /// Format of the original source file.
    source_format: ImageFormat,
    destination: PathBuf,
    options: EncodeOptions,
    /// Optional resize to apply before encoding.
    resize: Option<ResizeTarget>,
    /// Optional output sharpening applied after resizing, before encoding.
    output_sharpening: Option<OutputSharpening>,
    /// Optional text watermark applied after sharpening, before encoding.
    watermark: Option<WatermarkConfig>,
    /// Which of the metadata the file contains.
    parts: MetadataParts,
    /// What the catalog knows about the photo.
    current: PhotoMetadata,
    id: ImageId,
    policy: OverwritePolicy,
}

impl ExportJob {
    /// Collect everything the export needs. This is fast.
    pub fn new(
        catalog: Option<&Catalog>,
        session: &ImageSession,
        destination: &Path,
        options: EncodeOptions,
        policy: OverwritePolicy,
    ) -> Result<Self, ServiceError> {
        Self::with_resize(catalog, session, destination, options, None, policy)
    }

    /// Collect everything the export needs, with an optional resize.
    pub fn with_resize(
        catalog: Option<&Catalog>,
        session: &ImageSession,
        destination: &Path,
        options: EncodeOptions,
        resize: Option<ResizeTarget>,
        policy: OverwritePolicy,
    ) -> Result<Self, ServiceError> {
        let mut originals = vec![session.image_ref.path.clone()];
        if let Some(catalog) = catalog {
            let images = catalog.list_images()?;
            originals.extend(images.into_iter().map(|image| image.path));
        }
        let id = session.image_ref.id;
        // The rating and others could have changed in the library in the meantime.
        let stored = catalog.map(|catalog| catalog.get_image(id)).transpose()?;
        let image = stored.map_or_else(|| session.image_ref.clone(), |(image, _)| image);
        let current = metadata_of(catalog, (&image, &session.graph))?;
        Ok(Self {
            parts: MetadataParts::ALL,
            current,
            id,
            photo: Arc::clone(&session.photo),
            metadata: Arc::clone(&session.metadata),
            graph: session.graph.clone(),
            originals,
            source_path: session.image_ref.path.clone(),
            source_format: session.image_ref.format,
            destination: destination.to_path_buf(),
            options,
            resize,
            output_sharpening: None,
            watermark: None,
            policy,
        })
    }

    /// Set output sharpening to apply after resizing, before encoding.
    pub fn with_output_sharpening(mut self, sharpening: Option<OutputSharpening>) -> Self {
        self.output_sharpening = sharpening;
        self
    }

    /// Choose which metadata the file contains. The default is everything except for edits.
    pub fn with_metadata(mut self, metadata: ExportMetadata) -> Self {
        self.parts = metadata.parts();
        self
    }

    /// Set a text watermark to apply after sharpening, before encoding.
    pub fn with_watermark(mut self, watermark: Option<WatermarkConfig>) -> Self {
        self.watermark = watermark;
        self
    }

    /// Render and write the file.
    pub fn run(self, renderer: &Renderer) -> Result<ExportOutcome, ServiceError> {
        if is_original(&self.originals, &self.destination)? {
            return Err(ServiceError::WouldOverwriteOriginal(self.destination));
        }
        let Some(path) = resolve_destination(&self.destination, self.policy)? else {
            info!(path = %self.destination.display(), "Skipped export (file exists)");
            return Ok(ExportOutcome::Skipped(self.destination));
        };

        // DNG export copies the original RAW file instead of encoding pixels.
        let destination_format = ImageFormat::from_extension(
            path.extension()
                .and_then(|e| e.to_str())
                .unwrap_or_default(),
        );
        if destination_format == Some(ImageFormat::Dng) {
            return self.copy_as_dng(&path);
        }

        let mut image = renderer.render_full(&self.photo, &self.graph)?;
        if let Some(target) = self.resize {
            image = resize_image(&image, target);
        }
        if let Some(sharpening) = self.output_sharpening {
            sharpen_for_export(&mut image, &sharpening);
        }
        if let Some(watermark) = &self.watermark {
            apply_watermark(&mut image, watermark)?;
        }
        encode_image(&image, &self.exported_metadata()?, &path, self.options)?;
        info!(path = %path.display(), "Exported image");
        Ok(ExportOutcome::Written(path))
    }

    fn exported_metadata(&self) -> Result<Metadata, ServiceError> {
        let description = self.current.description.clone();
        let mut parts = self.parts;
        // The photo still contains it.
        parts.location &= !description.location_is_removed;
        let xmp = xmp::for_export(&self.current, parts, self.id)?;
        let current = ExifInfo {
            captured_at: self.current.captured_at,
            location: description.location,
            title: description.title,
            creator: description.creator,
            copyright: description.copyright,
            description: description.caption,
            rating: Some(self.current.rating),
        };
        Ok(self.metadata.for_export(parts, &current, xmp))
    }

    /// Copy the original RAW file to the destination as a DNG export.
    ///
    /// DNG is a RAW container format; encoding processed pixels to DNG is not
    /// possible without the original sensor data. This copies the source file
    /// unchanged, which is the "original RAW format (copy)" the spec requires.
    fn copy_as_dng(&self, path: &Path) -> Result<ExportOutcome, ServiceError> {
        if !self.source_format.is_raw() {
            return Err(ServiceError::CannotExportDngFromNonRaw(
                self.source_path.clone(),
            ));
        }
        std::fs::copy(&self.source_path, path)?;
        info!(path = %path.display(), "Exported DNG (copied original)");
        Ok(ExportOutcome::Written(path.to_path_buf()))
    }
}

/// The result of exporting one photo in a batch.
#[derive(Debug, Clone)]
pub struct BatchExportEntry {
    /// The photo that was exported.
    pub image_id: ImageId,
    /// The file name of the photo.
    pub filename: String,
    /// What happened to this photo.
    pub outcome: Result<ExportOutcome, String>,
}

/// The result of a batch export.
#[derive(Debug, Clone)]
pub struct BatchExportReport {
    /// One entry per photo that was processed.
    pub entries: Vec<BatchExportEntry>,
}

impl BatchExportReport {
    /// How many photos were written to disk.
    pub fn written(&self) -> usize {
        self.entries
            .iter()
            .filter(|e| matches!(e.outcome, Ok(ExportOutcome::Written(_))))
            .count()
    }

    /// How many photos were skipped because the file already existed.
    pub fn skipped(&self) -> usize {
        self.entries
            .iter()
            .filter(|e| matches!(e.outcome, Ok(ExportOutcome::Skipped(_))))
            .count()
    }

    /// How many photos failed.
    pub fn failed(&self) -> usize {
        self.entries.iter().filter(|e| e.outcome.is_err()).count()
    }
}

/// Everything a batch export run needs, except the photos and the folder.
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

/// Export multiple photos from the catalog to a folder.
///
/// Each photo is loaded, its saved edits are restored, and it is exported
/// with the given run settings. This is slow for many photos; call it on a
/// background thread.
///
/// Returns a report even when some photos fail; only a catalog error that
/// prevents reading the photo list at all is returned as `Err`.
pub fn export_photos(
    catalog: &Catalog,
    renderer: &Renderer,
    image_ids: &[ImageId],
    destination_folder: &Path,
    run: &ExportRun,
) -> Result<BatchExportReport, ServiceError> {
    let mut entries = Vec::with_capacity(image_ids.len());
    for &id in image_ids {
        let result = export_one_photo(catalog, renderer, id, destination_folder, run);
        let (filename, outcome) = match result {
            Ok((filename, outcome)) => (filename, Ok(outcome)),
            Err(e) => {
                let filename = catalog
                    .get_image(id)
                    .map(|(image, _)| image.filename.clone())
                    .unwrap_or_else(|_| format!("{id}"));
                (filename, Err(e.to_string()))
            }
        };
        entries.push(BatchExportEntry {
            image_id: id,
            filename,
            outcome,
        });
    }
    Ok(BatchExportReport { entries })
}

/// Export a single photo by ID, loading it from disk first.
fn export_one_photo(
    catalog: &Catalog,
    renderer: &Renderer,
    id: ImageId,
    destination_folder: &Path,
    run: &ExportRun,
) -> Result<(String, ExportOutcome), ServiceError> {
    use crate::import::open_loaded;

    let (image_ref, _graph) = catalog.get_image(id)?;
    let filename = image_ref.filename.clone();

    // Load and decode the photo, then restore its saved edits.
    let loaded = load_photo(renderer, &image_ref.path)?;
    let session = open_loaded(Some(catalog), loaded, Some(id))?;

    // Build the destination path from the folder + filename + format extension.
    let stem = Path::new(&filename)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("export");
    let destination = destination_folder.join(format!("{stem}.{}", run.format.as_str()));

    let job = ExportJob::with_resize(
        Some(catalog),
        &session,
        &destination,
        run.options,
        run.resize,
        run.overwrite_policy,
    )?
    .with_output_sharpening(run.output_sharpening)
    .with_metadata(run.metadata)
    .with_watermark(run.watermark.clone());
    let outcome = job.run(renderer)?;
    Ok((filename, outcome))
}

/// The path to write to, or `None` if the export must be skipped.
fn resolve_destination(
    destination: &Path,
    policy: OverwritePolicy,
) -> Result<Option<PathBuf>, ServiceError> {
    if !destination.exists() {
        return Ok(Some(destination.to_path_buf()));
    }

    match policy {
        OverwritePolicy::Error => Err(ServiceError::DestinationExists(destination.to_path_buf())),
        OverwritePolicy::Skip => Ok(None),
        OverwritePolicy::Overwrite => Ok(Some(destination.to_path_buf())),
        OverwritePolicy::Rename => {
            let stem = destination
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("export");
            let ext = destination
                .extension()
                .and_then(|s| s.to_str())
                .unwrap_or("jpg");
            let parent = destination.parent().unwrap_or(Path::new("."));

            for i in 1..1000u32 {
                let candidate = parent.join(format!("{}_{}.{}", stem, i, ext));
                if !candidate.exists() {
                    return Ok(Some(candidate));
                }
            }
            Err(ServiceError::DestinationExists(destination.to_path_buf()))
        }
    }
}

/// Whether `destination` is one of `originals`.
///
/// Also finds originals that are reached through another path: a relative path,
/// a symbolic link, or a hard link.
fn is_original(originals: &[PathBuf], destination: &Path) -> Result<bool, ServiceError> {
    if originals.iter().any(|original| original == destination) {
        return Ok(true);
    }
    // Only an existing file can be the same file under another path.
    let existing = match Handle::from_path(destination) {
        Ok(handle) => handle,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(false),
        Err(e) => return Err(e.into()),
    };
    // An original that cannot be opened (e.g. on a disconnected drive) is not
    // the destination, which could be opened.
    let is_same = |path: &PathBuf| Handle::from_path(path).is_ok_and(|handle| handle == existing);
    Ok(originals.iter().any(is_same))
}
