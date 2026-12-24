//! Small versions of photos for overviews, kept on disk.

use std::path::{Path, PathBuf};

use image::RgbaImage;
use lumenark_core::{ColorSpace, CreativeLook, EditGraph, ImageId, ImageRef, Layer, LayerType};
use lumenark_image::{
    BitDepth, DecodedImage, EncodeOptions, LinearImage, Metadata, Renderer, View, decode_image,
    decode_reduced, effect_version, encode_image, look_file_problem,
};
use tracing::warn;

use crate::error::ServiceError;
use crate::session::ImageSession;

/// Length of the longer side in pixels.
pub const THUMBNAIL_SIZE: u32 = 384;

/// Length of the longer side of a layer thumbnail in pixels.
pub const LAYER_THUMBNAIL_SIZE: u32 = 48;

const OPTIONS: EncodeOptions = EncodeOptions {
    jpeg_quality: 85,
    color_space: ColorSpace::Srgb,
    bit_depth: BitDepth::Eight,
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
    let DecodedImage { image, look, .. } = decode_reduced(path)?;
    let (width, height) = image.dimensions();
    // Larger if only a part of the photo is shown.
    let shown = graph.geometry.output_size([width, height]);
    let scale = (f64::from(THUMBNAIL_SIZE) / f64::from(shown[0].max(shown[1]))).min(1.0);
    let scaled = |length: u32| (f64::from(length) * scale).round() as u32;
    let thumbnail = image.reduced_to(scaled(width), scaled(height));
    drop(image);
    Ok(renderer.render_available(&renderer.prepare(thumbnail, look), graph)?)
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

/// Render a small preview of the cumulative edit effect up to and including
/// the layer at `layer_index` in the graph's layer stack.
///
/// The result shows what the photo looks like with the base adjustments and
/// all layers from the bottom up to `layer_index` applied. Layers above are
/// left out. Used for layer thumbnails in the layer stack panel.
///
/// `layer_index` equal to `graph.layers.len()` renders the base without any
/// layers (the background).
///
/// Rendering is done on the CPU at a small size, which is fast enough to do
/// synchronously.
pub fn render_layer_thumbnail(
    renderer: &Renderer,
    session: &ImageSession,
    layer_index: usize,
) -> Result<RgbaImage, ServiceError> {
    let graph = session.graph();
    let mut truncated = graph.clone();
    truncated.layers.truncate(layer_index);
    truncated.look = None;

    let photo_size = session.photo_size();
    let output_size = graph.geometry.output_size(photo_size);
    let long_edge = output_size[0].max(output_size[1]).max(1) as f32;
    let scale = LAYER_THUMBNAIL_SIZE as f32 / long_edge;
    let width = ((output_size[0] as f32 * scale).round() as u32).max(1);
    let height = ((output_size[1] as f32 * scale).round() as u32).max(1);

    let view = View {
        origin: [0.0, 0.0],
        size: output_size.map(|side| side as f32),
        output: [width, height],
        full_detail: false,
    };

    Ok(renderer.preview_cpu(&session.photo, &truncated, view)?)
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
