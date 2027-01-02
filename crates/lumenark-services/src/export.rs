//! Exporting edited images.
//!
//! One photo is exported here. [`batch`] exports many with progress, [`destination`] finds their
//! folders and names, [`queue`] keeps the photos that
//! wait until the next start, [`preset`] has named settings, and [`watermark`] has logos and fonts.

use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use lumenark_catalog::{Catalog, PhotoMetadata};
use lumenark_core::{
    CustomMetadataField, EditGraph, ExportMetadata, ImageFormat, ImageId, MetadataParts,
    OutputSharpening, ResizeTarget, WatermarkConfig,
};
use lumenark_image::{
    EncodeOptions, ExifInfo, LinearImage, Metadata, Photo, Renderer, Watermark, copy_file,
    encode_hdr_image, encode_image, encode_image_to_memory, resize_image, sharpen_for_export,
};
use same_file::Handle;
use serde::{Deserialize, Serialize};
use tracing::info;

use crate::develop::network::OnProgress;
use crate::develop::session::ImageSession;
use crate::develop::{DenoiseJob, NetworkProgress};
use crate::error::ServiceError;
use crate::metadata::custom_metadata::custom_metadata_projection;
use crate::metadata::sidecar::metadata_of;
use crate::metadata::xmp;

mod batch;
mod destination;
pub(crate) mod enlarge;
mod preset;
mod queue;
pub(crate) mod watermark;

pub use batch::{
    BatchExportReport, ExportBatch, ExportItem, ExportProgress, ExportRun, PhotoExport,
};
pub use destination::{ExportDestination, ExportTargets};
pub use preset::{
    BuiltinExportPreset, BuiltinExportPresetKind, ExportPreset, builtin_preset_descriptors,
    builtin_presets, find_export_preset, rename_export_preset, was_lossless,
};
pub use queue::{ExportFiles, ExportQueueFile, StoredPhoto, StoredQueue};
pub use watermark::{
    LOGO_FOLDER, LOGO_FORMATS, WatermarkPreview, add_logo, font_families, logo_folder,
    preview_watermark,
};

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

/// An exported photo that is not in a file.
pub(crate) struct Picture {
    pub size: (u32, u32),
    pub bytes: Vec<u8>,
    /// What the catalog knows about the photo.
    pub known: PhotoMetadata,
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

fn format_of(path: &Path) -> Option<ImageFormat> {
    ImageFormat::from_extension(path.extension()?.to_str()?)
}

/// An export of the edits as they are now, which can run on another thread.
pub struct ExportJob {
    photo: Arc<Photo>,
    /// What must happen to the photo first, unless the session already shows it.
    denoise: Option<DenoiseJob>,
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
    /// Whether a network enlarges a photo that is smaller than `resize`.
    enlarges: bool,
    /// Optional output sharpening applied after resizing, before encoding.
    output_sharpening: Option<OutputSharpening>,
    /// Optional watermark applied after sharpening, before encoding.
    watermark: Option<WatermarkConfig>,
    /// Folder with the logos for watermarks. `None` without a catalog.
    logos: Option<PathBuf>,
    /// Which of the metadata the file contains.
    parts: MetadataParts,
    /// What the catalog knows about the photo.
    current: PhotoMetadata,
    /// Stable custom definitions and this variant's values, before export selection.
    custom: Vec<CustomMetadataField>,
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
            for image in images {
                originals.push(image.path);
                originals.extend(image.companion);
            }
        }
        let id = session.image_ref.id;
        // The rating and others could have changed in the library in the meantime.
        let stored = catalog.map(|catalog| catalog.get_image(id)).transpose()?;
        let image = stored.map_or_else(|| session.image_ref.clone(), |(image, _)| image);
        let current = metadata_of(catalog, (&image, &session.graph))?;
        let custom = match catalog {
            Some(catalog) => custom_metadata_projection(catalog, id)?,
            None => Vec::new(),
        };
        Ok(Self {
            parts: MetadataParts::ALL,
            current,
            custom,
            id,
            photo: Arc::clone(&session.photo),
            denoise: session.denoise_job(),
            metadata: Arc::clone(&session.metadata),
            graph: session.graph.clone(),
            originals,
            source_path: session.image_ref.path.clone(),
            source_format: session.image_ref.format,
            destination: destination.to_path_buf(),
            options,
            resize,
            enlarges: false,
            output_sharpening: None,
            watermark: None,
            logos: catalog.map(watermark::logo_folder),
            policy,
        })
    }

    /// Set output sharpening to apply after resizing, before encoding.
    pub fn with_output_sharpening(mut self, sharpening: Option<OutputSharpening>) -> Self {
        self.output_sharpening = sharpening;
        self
    }

    /// Whether a network enlarges photos that are smaller than the chosen size, instead of leaving
    /// them as they are. This can take minutes.
    pub fn with_enlargement(mut self, enlarges: bool) -> Self {
        self.enlarges = enlarges;
        self
    }

    /// Choose which metadata the file contains. The default is everything except for edits.
    pub fn with_metadata(mut self, metadata: ExportMetadata) -> Self {
        let selected =
            metadata.custom_field_ids(self.custom.iter().map(|field| field.definition.id));
        self.custom
            .retain(|field| selected.contains(&field.definition.id));
        self.parts = metadata.parts();
        self
    }

    /// Leave out the edits, for files that do not show them.
    fn without_edits(mut self) -> Self {
        self.parts.edits = false;
        self.denoise = None;
        self.graph.enlargement = None;
        self
    }

    /// Set a watermark to apply after sharpening, before encoding.
    pub fn with_watermark(mut self, watermark: Option<WatermarkConfig>) -> Self {
        self.watermark = watermark;
        self
    }

    /// Render and write the file.
    pub fn run(self, renderer: &Renderer) -> Result<ExportOutcome, ServiceError> {
        self.run_while(renderer, &|_| true)
    }

    /// Like [`run`](Self::run), but slow steps tell how much of them is done, and stop with
    /// [`ServiceError::Cancelled`] when `on_progress` returns `false`. No file stays behind then.
    pub(crate) fn run_while(
        mut self,
        renderer: &Renderer,
        on_progress: OnProgress<'_>,
    ) -> Result<ExportOutcome, ServiceError> {
        // With another name, it is not in danger.
        if self.policy != OverwritePolicy::Rename
            && is_original(&self.originals, &self.destination)?
        {
            return Err(ServiceError::WouldOverwriteOriginal(self.destination));
        }
        let Some(path) = resolve_destination(&self.destination, self.policy, &self.originals)?
        else {
            info!(path = %self.destination.display(), "Skipped export (file exists)");
            return Ok(ExportOutcome::Skipped(self.destination));
        };

        // DNG export copies the original RAW file instead of encoding pixels.
        if format_of(&path) == Some(ImageFormat::Dng) {
            return self.copy_as_dng(&path);
        }

        // Before the slow steps, because something can be missing.
        let watermark = self.load_watermark()?;
        self.check_size(format_of(&path))?;
        self.remove_noise(renderer)?;
        // Files with highlights that are brighter than white need the photo twice.
        let share = if self.options.is_hdr { 0.5 } else { 1.0 };
        let image = renderer.render_full(&self.photo, &self.graph)?;
        let image = self.finish(image, watermark.as_ref(), &|done| on_progress(done * share))?;
        let metadata = self.exported_metadata()?;
        if self.options.is_hdr {
            let bright = renderer.render_full_bright(&self.photo, &self.graph)?;
            let bright = self.finish(bright, watermark.as_ref(), &|done| {
                on_progress(share + done * share)
            })?;
            encode_hdr_image(Some(&image), &bright, &metadata, &path, self.options)?;
        } else {
            encode_image(&image, &metadata, &path, self.options)?;
        }
        info!(path = %path.display(), "Exported image");
        Ok(ExportOutcome::Written(path))
    }

    /// Rendering a large photo can take a minute, only to fail then.
    fn check_size(&self, format: Option<ImageFormat>) -> Result<(), ServiceError> {
        if let Some(enlargement) = self.graph.enlargement {
            let [width, height] = self.graph.geometry.output_size(self.photo.size());
            let longest_side = enlarge::longest_side(format);
            let old = (width, height);
            enlarge::check_edited_size(old, enlargement, self.resize, self.enlarges, longest_side)?;
        }
        Ok(())
    }

    /// Render into memory, with the same steps as a file. `on_progress` can stop the networks.
    fn picture(
        mut self,
        renderer: &Renderer,
        format: ImageFormat,
        on_progress: OnProgress<'_>,
    ) -> Result<Picture, ServiceError> {
        let watermark = self.load_watermark()?;
        self.check_size(Some(format))?;
        if let Some(job) = self.denoise.take() {
            self.photo = job.run_while(renderer, on_progress)?.into_photo();
        }
        let image = renderer.render_full(&self.photo, &self.graph)?;
        let image = self.finish(image, watermark.as_ref(), on_progress)?;
        let metadata = self.exported_metadata()?;
        Ok(Picture {
            size: (image.width(), image.height()),
            bytes: encode_image_to_memory(&image, &metadata, format, self.options)?,
            known: self.current,
        })
    }

    /// Remove the noise if the edits ask for it. An export never shows less than the edits.
    fn remove_noise(&mut self, renderer: &Renderer) -> Result<(), ServiceError> {
        if let Some(job) = self.denoise.take() {
            self.photo = job.run(renderer, &NetworkProgress::default())?.into_photo();
        }
        Ok(())
    }

    fn load_watermark(&self) -> Result<Option<Watermark>, ServiceError> {
        let Some(config) = &self.watermark else {
            return Ok(None);
        };
        watermark::load(self.logos.as_deref(), config)
    }

    /// Everything that happens to the pixels after the edits.
    fn finish(
        &self,
        mut image: LinearImage,
        watermark: Option<&Watermark>,
        on_progress: OnProgress<'_>,
    ) -> Result<LinearImage, ServiceError> {
        if let Some(enlargement) = self.graph.enlargement {
            let longest_side = enlarge::longest_side(format_of(&self.destination));
            image = enlarge::enlarge_edited(
                image,
                enlargement,
                self.resize,
                self.enlarges,
                longest_side,
                on_progress,
            )?;
        } else if let Some(target) = self.resize {
            let enlarged = if self.enlarges {
                let format = format_of(&self.destination);
                enlarge::enlarge(&image, target, enlarge::longest_side(format), on_progress)?
            } else {
                None
            };
            image = enlarged.unwrap_or_else(|| resize_image(&image, target));
        }
        if let Some(sharpening) = self.output_sharpening {
            sharpen_for_export(&mut image, &sharpening);
        }
        if let Some(watermark) = watermark {
            watermark.apply(&mut image);
        }
        Ok(image)
    }

    fn exported_metadata(&self) -> Result<Metadata, ServiceError> {
        let description = self.current.description.clone();
        let mut parts = self.parts;
        // The photo still contains it.
        parts.location &= !description.location_is_removed;
        let xmp = xmp::for_export_with_custom(&self.current, parts, self.id, &self.custom)?;
        let current = ExifInfo {
            camera_maker: None,
            camera: None,
            iso: None,
            captured_at: self.current.captured_at,
            capture_time_details: self.current.capture_time_details.clone(),
            capture_time_is_estimated: self.current.capture_time_is_estimated,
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
        copy_file(&self.source_path, path)?;
        info!(path = %path.display(), "Exported DNG (copied original)");
        Ok(ExportOutcome::Written(path.to_path_buf()))
    }
}

/// The path to write to, or `None` if the export must be skipped.
fn resolve_destination(
    destination: &Path,
    policy: OverwritePolicy,
    originals: &[PathBuf],
) -> Result<Option<PathBuf>, ServiceError> {
    // Originals can be missing for some time.
    let is_free = |path: &Path| !path.exists() && !originals.iter().any(|other| other == path);
    if is_free(destination) {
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
                if is_free(&candidate) {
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
