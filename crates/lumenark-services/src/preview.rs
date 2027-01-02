//! Side-effect-free preview rendering for frontends that return encoded images.

use std::sync::Arc;

use lumenark_core::{ColorSpace, EditGraph, ImageFormat, ImageRef, compute_file_hash};
use lumenark_image::{
    BitDepth, EncodeOptions, ImageError, Metadata, OutputColor, Renderer, View,
    decode_image_strict, encode_image_to_memory,
};

use crate::develop::{DenoiseJob, NetworkProgress};
use crate::error::ServiceError;
use crate::thumbnails::THUMBNAIL_SIZE;

pub const DEFAULT_PREVIEW_EDGE: u32 = 1_024;
pub const MAX_PREVIEW_EDGE: u32 = 2_048;
pub const DEFAULT_JPEG_QUALITY: u8 = 85;
pub const MAX_PREVIEW_BYTES: usize = 4 * 1024 * 1024;
pub const MAX_THUMBNAIL_BYTES: usize = 1024 * 1024;

/// Encoded formats exposed by the MCP frontend.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreviewFormat {
    Jpeg,
    Png,
}

impl From<PreviewFormat> for ImageFormat {
    fn from(format: PreviewFormat) -> Self {
        match format {
            PreviewFormat::Jpeg => Self::Jpeg,
            PreviewFormat::Png => Self::Png,
        }
    }
}

/// Validated rendering and response limits for one preview.
#[derive(Debug, Clone, Copy)]
pub struct PreviewOptions {
    max_edge: u32,
    format: PreviewFormat,
    jpeg_quality: u8,
    max_bytes: usize,
}

impl PreviewOptions {
    /// Options for an interactive preview. The MCP frontend exposes only the
    /// edge, format, and quality; the encoded-byte limit stays fixed.
    pub fn new(max_edge: u32, format: PreviewFormat, jpeg_quality: u8) -> Self {
        Self {
            max_edge,
            format,
            jpeg_quality,
            max_bytes: MAX_PREVIEW_BYTES,
        }
    }

    /// Fixed thumbnail policy shared with the desktop's thumbnail size.
    pub fn thumbnail() -> Self {
        Self {
            max_edge: THUMBNAIL_SIZE,
            format: PreviewFormat::Jpeg,
            jpeg_quality: DEFAULT_JPEG_QUALITY,
            max_bytes: MAX_THUMBNAIL_BYTES,
        }
    }

    /// Override the encoded-byte limit for an embedding application or test.
    /// MCP does not expose this to clients.
    pub fn with_max_bytes(mut self, max_bytes: usize) -> Self {
        self.max_bytes = max_bytes;
        self
    }

    fn validate(self) -> Result<(), ServiceError> {
        if !(1..=MAX_PREVIEW_EDGE).contains(&self.max_edge) {
            return Err(ServiceError::InvalidParameter(format!(
                "max_edge must be between 1 and {MAX_PREVIEW_EDGE}"
            )));
        }
        if !(1..=100).contains(&self.jpeg_quality) {
            return Err(ServiceError::InvalidParameter(
                "JPEG quality must be between 1 and 100".to_string(),
            ));
        }
        if self.max_bytes == 0 {
            return Err(ServiceError::InvalidParameter(
                "the encoded-byte limit must be positive".to_string(),
            ));
        }
        Ok(())
    }
}

/// An owned catalog snapshot and its rendering policy. Slow work does not need
/// access to the catalog or its locks.
pub struct PreviewJob {
    image: ImageRef,
    graph: EditGraph,
    options: PreviewOptions,
}

/// Encoded pixels and their actual properties.
pub struct EncodedPreview {
    pub bytes: Vec<u8>,
    pub format: PreviewFormat,
    pub width: u32,
    pub height: u32,
    /// The validated policy to recheck at the protocol boundary.
    pub max_edge: u32,
}

/// Inspect the encoded header instead of trusting its requested format and dimensions.
/// This does not decode pixels or allocate a full image.
pub fn validate_encoded_preview(preview: &EncodedPreview) -> Result<(), ServiceError> {
    let expected = match preview.format {
        PreviewFormat::Jpeg => image::ImageFormat::Jpeg,
        PreviewFormat::Png => image::ImageFormat::Png,
    };
    let reader = image::ImageReader::new(std::io::Cursor::new(preview.bytes.as_slice()))
        .with_guessed_format()
        .map_err(ImageError::Io)?;
    let actual = reader
        .format()
        .ok_or_else(|| ImageError::UnsupportedFormat("unknown encoded format".into()))?;
    if actual != expected {
        return Err(ImageError::UnsupportedFormat(format!(
            "expected {expected:?}, got {actual:?}"
        ))
        .into());
    }
    let (width, height) = reader
        .into_dimensions()
        .map_err(|source| ImageError::EncodeMemory { source })?;
    if (width, height) != (preview.width, preview.height) {
        return Err(ImageError::InvalidDimensions { width, height }.into());
    }
    Ok(())
}

impl PreviewJob {
    pub fn new(
        image: ImageRef,
        graph: EditGraph,
        options: PreviewOptions,
    ) -> Result<Self, ServiceError> {
        options.validate()?;
        Ok(Self {
            image,
            graph,
            options,
        })
    }

    /// Decode, strictly render, and encode without persistent writes.
    pub fn run(self, renderer: &Renderer) -> Result<EncodedPreview, ServiceError> {
        let path = self.image.path.clone();
        if self.image.file_hash.is_empty() || compute_file_hash(&path)? != self.image.file_hash {
            return Err(ServiceError::DifferentFile(path));
        }

        let decoded = decode_image_strict(&path, &self.graph.profile)?;
        let dimensions = [decoded.image.width(), decoded.image.height()];
        if (self.image.width != 0 && self.image.width != dimensions[0])
            || (self.image.height != 0 && self.image.height != dimensions[1])
        {
            return Err(ServiceError::DifferentFile(path));
        }

        let shown = self.graph.geometry.output_size(dimensions);
        let longest = shown[0].max(shown[1]).max(1);
        let scale = (f64::from(self.options.max_edge) / f64::from(longest)).min(1.0);
        let output = shown
            .map(|side| (f64::from(side) * scale).round() as u32)
            .map(|side| side.max(1));
        let view = View {
            output,
            ..View::full(shown)
        };
        let mut photo = Arc::new(renderer.prepare(decoded.image, decoded.look));
        // Nobody sees noise in thumbnails.
        if self.options.max_edge > THUMBNAIL_SIZE
            && let Some(job) = DenoiseJob::new(Arc::clone(&photo), &self.graph)
        {
            photo = job.run(renderer, &NetworkProgress::default())?.into_photo();
        }
        let rendered = renderer.render_view(&photo, &self.graph, view)?;
        let (width, height) = (rendered.width(), rendered.height());
        let pixels = u64::from(width)
            .checked_mul(u64::from(height))
            .ok_or(ImageError::InvalidDimensions { width, height })?;
        let max_pixels = u64::from(self.options.max_edge) * u64::from(self.options.max_edge);
        if width.max(height) > self.options.max_edge || pixels > max_pixels {
            return Err(ImageError::InvalidDimensions { width, height }.into());
        }

        let bytes = encode_image_to_memory(
            &rendered,
            &Metadata::default(),
            self.options.format.into(),
            EncodeOptions {
                color: OutputColor::Standard(ColorSpace::Srgb),
                jpeg_quality: self.options.jpeg_quality,
                bit_depth: BitDepth::Eight,
                is_lossless: false,
                is_hdr: false,
            },
        )?;
        if bytes.len() > self.options.max_bytes {
            return Err(ServiceError::PreviewTooLarge {
                actual: bytes.len(),
                limit: self.options.max_bytes,
            });
        }
        let preview = EncodedPreview {
            bytes,
            format: self.options.format,
            width,
            height,
            max_edge: self.options.max_edge,
        };
        validate_encoded_preview(&preview)?;
        Ok(preview)
    }
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use image::{Rgba, RgbaImage};
    use lumenark_core::{CreativeLook, ImageId, LookStyle, Repair, RepairKind};
    use lumenark_image::ImageError;

    use super::*;

    fn source(folder: &Path, width: u32, height: u32) -> (PathBuf, ImageRef) {
        let path = folder.join("source.png");
        RgbaImage::from_pixel(width, height, Rgba([100, 120, 140, 255]))
            .save(&path)
            .unwrap();
        let hash = compute_file_hash(&path).unwrap();
        let image = ImageRef::new(path.clone(), width, height, ImageFormat::Png, hash);
        (path, image)
    }

    fn job(image: &ImageRef, graph: &EditGraph, options: PreviewOptions) -> PreviewJob {
        PreviewJob::new(image.clone(), graph.clone(), options).unwrap()
    }

    #[test]
    fn preview_preserves_aspect_ratio_crop_and_original() {
        let dir = tempfile::tempdir().unwrap();
        let (path, image) = source(dir.path(), 100, 50);
        let original = std::fs::read(&path).unwrap();
        let graph = EditGraph::new(image.id);
        let rendered = job(
            &image,
            &graph,
            PreviewOptions::new(50, PreviewFormat::Png, DEFAULT_JPEG_QUALITY),
        )
        .run(&Renderer::cpu())
        .unwrap();
        assert_eq!((rendered.width, rendered.height), (50, 25));
        assert_eq!(std::fs::read(&path).unwrap(), original);

        let rendered = job(
            &image,
            &graph,
            PreviewOptions::new(200, PreviewFormat::Png, DEFAULT_JPEG_QUALITY),
        )
        .run(&Renderer::cpu())
        .unwrap();
        assert_eq!((rendered.width, rendered.height), (100, 50));

        let mut cropped = graph.clone();
        cropped.geometry.size = [0.5, 1.0];
        let rendered = job(
            &image,
            &cropped,
            PreviewOptions::new(50, PreviewFormat::Png, DEFAULT_JPEG_QUALITY),
        )
        .run(&Renderer::cpu())
        .unwrap();
        assert_eq!((rendered.width, rendered.height), (50, 50));
        let decoded = image::load_from_memory(&rendered.bytes).unwrap();
        assert_eq!((decoded.width(), decoded.height()), (50, 50));
    }

    #[test]
    fn preview_rejects_changed_hash_and_dimensions() {
        let dir = tempfile::tempdir().unwrap();
        let (path, image) = source(dir.path(), 100, 50);
        let graph = EditGraph::new(image.id);
        RgbaImage::from_pixel(100, 50, Rgba([1, 2, 3, 255]))
            .save(&path)
            .unwrap();
        assert!(matches!(
            job(
                &image,
                &graph,
                PreviewOptions::new(50, PreviewFormat::Png, DEFAULT_JPEG_QUALITY),
            )
            .run(&Renderer::cpu()),
            Err(ServiceError::DifferentFile(_))
        ));

        let (path, image) = source(dir.path(), 100, 50);
        let mut wrong_dimensions = image.clone();
        wrong_dimensions.width += 1;
        assert!(matches!(
            job(
                &wrong_dimensions,
                &graph,
                PreviewOptions::new(50, PreviewFormat::Png, DEFAULT_JPEG_QUALITY),
            )
            .run(&Renderer::cpu()),
            Err(ServiceError::DifferentFile(_))
        ));
        assert!(path.exists());
    }

    #[test]
    fn preview_rejects_an_unverifiable_source_hash() {
        let dir = tempfile::tempdir().unwrap();
        let (_, image) = source(dir.path(), 100, 50);
        let graph = EditGraph::new(image.id);
        let mut missing_hash = image.clone();
        missing_hash.file_hash.clear();
        assert!(matches!(
            job(
                &missing_hash,
                &graph,
                PreviewOptions::new(50, PreviewFormat::Png, 85)
            )
            .run(&Renderer::cpu()),
            Err(ServiceError::DifferentFile(_))
        ));
    }

    #[test]
    fn preview_rejects_unrenderable_repairs() {
        let dir = tempfile::tempdir().unwrap();
        let (_, image) = source(dir.path(), 100, 50);
        let mut graph = EditGraph::new(image.id);
        graph.repairs.push(Repair {
            kind: RepairKind::Heal,
            points: vec![[-0.5, 3.0]],
            radius: 0.02,
            softness: 0.2,
            offset: [0.0, 0.0],
        });
        assert!(matches!(
            job(
                &image,
                &graph,
                PreviewOptions::new(50, PreviewFormat::Png, 85)
            )
            .run(&Renderer::cpu()),
            Err(ServiceError::Image(ImageError::UnrenderableRepair {
                index: 0
            }))
        ));
    }

    #[test]
    fn preview_enforces_exact_encoded_byte_limit() {
        let dir = tempfile::tempdir().unwrap();
        let (_, image) = source(dir.path(), 100, 50);
        let graph = EditGraph::new(image.id);
        let options = PreviewOptions::new(50, PreviewFormat::Png, DEFAULT_JPEG_QUALITY);
        let encoded = job(&image, &graph, options).run(&Renderer::cpu()).unwrap();
        let exact = encoded.bytes.len();

        assert!(
            job(&image, &graph, options.with_max_bytes(exact))
                .run(&Renderer::cpu())
                .is_ok()
        );
        assert!(matches!(
            job(&image, &graph, options.with_max_bytes(exact - 1))
                .run(&Renderer::cpu()),
            Err(ServiceError::PreviewTooLarge { actual, limit })
                if actual == exact && limit == exact - 1
        ));
    }

    #[test]
    fn preview_validates_options_and_strict_editing() {
        let dir = tempfile::tempdir().unwrap();
        let (_, image) = source(dir.path(), 100, 50);
        let graph = EditGraph::new(image.id);
        for options in [
            PreviewOptions::new(0, PreviewFormat::Png, DEFAULT_JPEG_QUALITY),
            PreviewOptions::new(
                MAX_PREVIEW_EDGE + 1,
                PreviewFormat::Png,
                DEFAULT_JPEG_QUALITY,
            ),
            PreviewOptions::new(50, PreviewFormat::Jpeg, 0),
            PreviewOptions::new(50, PreviewFormat::Jpeg, 101),
            PreviewOptions::new(50, PreviewFormat::Png, DEFAULT_JPEG_QUALITY).with_max_bytes(0),
        ] {
            assert!(matches!(
                PreviewJob::new(image.clone(), graph.clone(), options),
                Err(ServiceError::InvalidParameter(_))
            ));
        }

        let mut missing_look = graph.clone();
        missing_look.look = Some(CreativeLook::new(
            "Missing",
            LookStyle::Table {
                file: "not-registered".to_string(),
            },
        ));
        assert!(matches!(
            job(
                &image,
                &missing_look,
                PreviewOptions::new(50, PreviewFormat::Png, DEFAULT_JPEG_QUALITY),
            )
            .run(&Renderer::cpu()),
            Err(ServiceError::Image(ImageError::LookFile { .. }))
        ));
    }

    #[test]
    fn thumbnail_policy_uses_existing_size() {
        let dir = tempfile::tempdir().unwrap();
        let (_, image) = source(dir.path(), 1000, 500);
        let graph = EditGraph::new(ImageId::new());
        let rendered = job(&image, &graph, PreviewOptions::thumbnail())
            .run(&Renderer::cpu())
            .unwrap();
        assert_eq!(rendered.format, PreviewFormat::Jpeg);
        assert_eq!((rendered.width, rendered.height), (THUMBNAIL_SIZE, 192));
        assert_eq!(
            image::guess_format(&rendered.bytes).unwrap(),
            image::ImageFormat::Jpeg
        );

        let small_dir = tempfile::tempdir().unwrap();
        let (_, small) = source(small_dir.path(), 100, 50);
        let small_graph = EditGraph::new(small.id);
        let rendered = job(&small, &small_graph, PreviewOptions::thumbnail())
            .run(&Renderer::cpu())
            .unwrap();
        assert_eq!((rendered.width, rendered.height), (100, 50));
    }
}
