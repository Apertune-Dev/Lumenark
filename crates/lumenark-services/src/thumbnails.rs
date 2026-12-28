//! Small versions of photos for overviews, kept on disk.

use std::path::{Path, PathBuf};

use image::RgbaImage;
use lumenark_core::{ColorSpace, CreativeLook, EditGraph, ImageId, ImageRef, Layer, LayerType};
use lumenark_image::{
    BitDepth, DecodedImage, EncodeOptions, LinearImage, Metadata, OutputColor, Renderer, Sharpness,
    decode_image, decode_reduced, effect_version, encode_image, look_file_problem,
};
use tracing::warn;

use crate::error::ServiceError;

/// Length of the longer side in pixels.
pub const THUMBNAIL_SIZE: u32 = 384;

/// Length of the longer side of a layer thumbnail in pixels.
pub const LAYER_THUMBNAIL_SIZE: u32 = 48;

const OPTIONS: EncodeOptions = EncodeOptions {
    jpeg_quality: 85,
    color: OutputColor::Standard(ColorSpace::Srgb),
    bit_depth: BitDepth::Eight,
    is_lossless: false,
    is_hdr: false,
};

/// Increase this when the same edits look different than before.
const RENDER_VERSION: u8 = 4;

/// Creates thumbnails and stores them in a folder, which can be deleted anytime.
#[derive(Clone)]
pub struct Thumbnails {
    folder: PathBuf,
}

impl Thumbnails {
    pub fn new(folder: PathBuf) -> Self {
        Self { folder }
    }

    /// Delete the thumbnails of photos that are not in the library any more.
    pub fn remove(&self, ids: &[ImageId]) {
        for id in ids {
            // There may be none, and leftovers do no harm.
            let _ = std::fs::remove_dir_all(self.folder.join(id.to_string()));
        }
    }

    /// Get the thumbnail of a photo with its edits. Creating a new one is slow.
    pub fn load(
        &self,
        renderer: &Renderer,
        image: &ImageRef,
        graph: &EditGraph,
    ) -> Result<RgbaImage, ServiceError> {
        // Each photo has a folder, which contains the thumbnail of its latest edits.
        let folder = self.folder.join(image.id.to_string());
        let path = folder.join(format!("{}.jpg", key(image, graph)?));
        if path.exists() {
            match decode_image(&path) {
                Ok(thumbnail) => return Ok(thumbnail.image.to_rgba8()),
                Err(e) => warn!(error = %e, "Thumbnail is damaged, creating it again"),
            }
        }

        let thumbnail = create_thumbnail(renderer, &image.path, graph)?;
        // Different if an effect failed for the first time.
        let path = folder.join(format!("{}.jpg", key(image, graph)?));
        if let Err(e) = store(&thumbnail, &folder, &path) {
            warn!(error = %e, "Failed to store thumbnail");
        }
        Ok(thumbnail.to_rgba8())
    }
}

/// Changes whenever the thumbnail has to look different.
fn key(image: &ImageRef, graph: &EditGraph) -> Result<String, ServiceError> {
    let mut hasher = blake3::Hasher::new();
    hasher.update(&[RENDER_VERSION]);
    hasher.update(image.file_hash.as_bytes());
    hasher.update(
        graph
            .to_json()
            .map_err(lumenark_catalog::CatalogError::from)?
            .as_bytes(),
    );
    add_effects(&mut hasher, &graph.layers);
    // The thumbnail is rendered without files that are missing.
    let look = graph.look.as_ref().and_then(CreativeLook::file);
    for file in [graph.profile.file(), look].into_iter().flatten() {
        hasher.update(&[look_file_problem(file).is_none().into()]);
    }
    Ok(hasher.finalize().to_hex()[..16].to_string())
}

/// Add the versions of all plugins that a thumbnail depends on. It is rendered without those that
/// are not available.
fn add_effects(hasher: &mut blake3::Hasher, layers: &[Layer]) {
    for layer in layers {
        if let LayerType::Effect(effect) = &layer.layer_type {
            let version = effect_version(&effect.plugin).unwrap_or_default();
            hasher.update(version.as_bytes());
            hasher.update(b";");
        }
        add_effects(hasher, layer.children());
    }
}

/// Render a small version of the photo at `path`.
pub(crate) fn create_thumbnail(
    renderer: &Renderer,
    path: &Path,
    graph: &EditGraph,
) -> Result<LinearImage, ServiceError> {
    render_small(renderer, decode_reduced(path)?, graph)
}

/// Render a small version of a new photo without edits, and measure how sharp the photo is.
pub(crate) fn create_thumbnail_and_sharpness(
    renderer: &Renderer,
    path: &Path,
) -> Result<(LinearImage, Option<Sharpness>), ServiceError> {
    let photo = decode_reduced(path)?;
    // Blur is not visible any more in the thumbnail.
    let sharpness = Sharpness::new(&photo.image);
    let thumbnail = render_small(renderer, photo, &EditGraph::new(ImageId::new()))?;
    Ok((thumbnail, sharpness))
}

fn render_small(
    renderer: &Renderer,
    photo: DecodedImage,
    graph: &EditGraph,
) -> Result<LinearImage, ServiceError> {
    let DecodedImage { image, look, .. } = photo;
    let (width, height) = image.dimensions();
    // Larger if only a part of the photo is shown.
    let shown = graph.geometry.output_size([width, height]);
    let scale = (f64::from(THUMBNAIL_SIZE) / f64::from(shown[0].max(shown[1]))).min(1.0);
    let scaled = |length: u32| (f64::from(length) * scale).round() as u32;
    let thumbnail = image.reduced_to(scaled(width), scaled(height));
    drop(image);
    Ok(renderer.render_available(&renderer.prepare(thumbnail, look), graph)?)
}

/// Small pictures of the same photo with different edits, to choose between them.
pub fn compare_edits(
    renderer: &Renderer,
    path: &Path,
    edits: &[EditGraph],
) -> Result<Vec<RgbaImage>, ServiceError> {
    let pictures = edits.iter();
    let pictures = pictures.map(|graph| Ok(create_thumbnail(renderer, path, graph)?.to_rgba8()));
    pictures.collect()
}

/// Store a thumbnail and delete the outdated ones of the same photo.
fn store(thumbnail: &LinearImage, folder: &Path, path: &Path) -> Result<(), ServiceError> {
    std::fs::create_dir_all(folder)?;
    for entry in std::fs::read_dir(folder)? {
        std::fs::remove_file(entry?.path())?;
    }
    encode_image(thumbnail, &Metadata::default(), path, OPTIONS)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use image::{Rgb, RgbImage};
    use lumenark_core::ImageFormat;

    use super::*;

    #[test]
    fn test_thumbnail_shows_edits_and_is_stored() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("photo.png");
        RgbImage::from_pixel(1000, 500, Rgb([100; 3]))
            .save(&path)
            .unwrap();
        let image = ImageRef::new(path.clone(), 1000, 500, ImageFormat::Png, "hash".into());
        let thumbnails = Thumbnails::new(dir.path().join("cache"));
        let renderer = Renderer::cpu();
        let mut graph = EditGraph::new(image.id);

        let plain = thumbnails.load(&renderer, &image, &graph).unwrap();
        assert_eq!(plain.dimensions(), (384, 192));
        assert_eq!(plain.get_pixel(9, 9).0, [100, 100, 100, 255]);

        graph.geometry.size = [0.5, 1.0];
        let cropped = thumbnails.load(&renderer, &image, &graph).unwrap();
        assert_eq!(cropped.dimensions(), (384, 384));

        graph.base.light.exposure = 1.0;
        let edited = thumbnails.load(&renderer, &image, &graph).unwrap();
        assert!(edited.get_pixel(9, 9)[0] > 120);

        // Only the latest one is kept. It does not need the photo.
        let folder = dir.path().join("cache").join(image.id.to_string());
        assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 1);
        std::fs::remove_file(&path).unwrap();
        thumbnails.load(&renderer, &image, &graph).unwrap();
        graph.base.light.exposure = 2.0;
        assert!(thumbnails.load(&renderer, &image, &graph).is_err());
        thumbnails.remove(&[image.id]);
        assert!(!folder.exists());
    }
}
