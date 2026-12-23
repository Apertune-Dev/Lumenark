//! Small versions of photos for overviews, kept on disk.

use std::path::{Path, PathBuf};

use image::RgbaImage;
use lumenark_core::{Adjustments, EditGraph, ImageId, ImageRef};
use lumenark_image::{Metadata, Renderer, decode_image, decode_reduced, encode_image};
use tracing::warn;

use crate::error::ServiceError;

/// Length of the longer side in pixels.
pub const THUMBNAIL_SIZE: u32 = 384;

const JPEG_QUALITY: u8 = 85;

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
                Ok(thumbnail) => return Ok(thumbnail.image),
                Err(e) => warn!(error = %e, "Thumbnail is damaged, creating it again"),
            }
        }

        let thumbnail = create(renderer, &image.path, graph)?;
        if let Err(e) = store(&thumbnail, &folder, &path) {
            warn!(error = %e, "Failed to store thumbnail");
        }
        Ok(thumbnail)
    }
}

/// Changes whenever the thumbnail has to look different.
fn key(image: &ImageRef, graph: &EditGraph) -> Result<String, ServiceError> {
    let mut hasher = blake3::Hasher::new();
    hasher.update(image.file_hash.as_bytes());
    hasher.update(
        graph
            .to_json()
            .map_err(lumenark_catalog::CatalogError::from)?
            .as_bytes(),
    );
    Ok(hasher.finalize().to_hex()[..16].to_string())
}

fn create(renderer: &Renderer, path: &Path, graph: &EditGraph) -> Result<RgbaImage, ServiceError> {
    let photo = decode_reduced(path)?;
    let (width, height) = photo.dimensions();
    let scale = (f64::from(THUMBNAIL_SIZE) / f64::from(width.max(height))).min(1.0);
    let scaled = |length: u32| ((f64::from(length) * scale).round() as u32).max(1);
    let thumbnail = image::imageops::thumbnail(&photo, scaled(width), scaled(height));
    drop(photo);

    if graph.layers.is_empty() && graph.base == Adjustments::default() {
        return Ok(thumbnail);
    }
    Ok(renderer.render_full(&renderer.prepare(thumbnail), graph)?)
}

/// Store a thumbnail and delete the outdated ones of the same photo.
fn store(thumbnail: &RgbaImage, folder: &Path, path: &Path) -> Result<(), ServiceError> {
    std::fs::create_dir_all(folder)?;
    for entry in std::fs::read_dir(folder)? {
        std::fs::remove_file(entry?.path())?;
    }
    encode_image(thumbnail, &Metadata::default(), path, JPEG_QUALITY)?;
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
