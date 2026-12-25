//! Thumbnails on the graphics card, loaded when they are needed.

use std::collections::HashMap;
use std::sync::Arc;

use eframe::egui;
use image::RgbaImage;
use lumenark_core::ImageId;
use lumenark_image::ImageError;
use lumenark_services::{ServiceError, Thumbnails};

use crate::app::LumenarkApp;
use crate::tasks::{TaskError, TaskResult};

/// How many thumbnails are created at the same time. Each needs memory for a
/// complete photo.
const MAX_RUNNING: usize = 3;
/// How many thumbnails are kept, which is more than fit on a screen.
const MAX_KEPT: usize = 600;

/// What the background task found out about a photo.
pub struct LoadedThumbnail {
    /// `None` if it could not be created.
    pub image: Option<RgbaImage>,
    pub is_missing: bool,
}

#[derive(Default)]
struct Entry {
    texture: Option<egui::TextureHandle>,
    /// Whether the thumbnail was requested since the last change of the photo.
    is_current: bool,
    has_failed: bool,
    /// When it was last shown.
    last_use: u64,
}

pub struct ThumbnailTextures {
    storage: Thumbnails,
    entries: HashMap<ImageId, Entry>,
    running: usize,
    frame: u64,
}

impl ThumbnailTextures {
    pub fn new(storage: Thumbnails) -> Self {
        Self {
            storage,
            entries: HashMap::new(),
            running: 0,
            frame: 0,
        }
    }

    pub fn get(&self, id: ImageId) -> Option<&egui::TextureHandle> {
        self.entries.get(&id)?.texture.as_ref()
    }

    /// Whether there is no thumbnail because creating it failed.
    pub fn has_failed(&self, id: ImageId) -> bool {
        self.entries.get(&id).is_some_and(|entry| entry.has_failed)
    }

    /// Whether any thumbnail worker is still running.
    pub fn is_running(&self) -> bool {
        self.running > 0
    }

    /// Forget photos that are not in the library any more.
    pub fn remove(&mut self, ids: &[ImageId]) {
        self.storage.remove(ids);
        for id in ids {
            self.entries.remove(id);
        }
    }

    /// Load the thumbnail again. The old one is shown until then.
    pub fn invalidate(&mut self, id: ImageId) {
        if let Some(entry) = self.entries.get_mut(&id) {
            entry.is_current = false;
        }
    }

    /// Load all thumbnails again, for example because files were found again.
    pub fn invalidate_all(&mut self) {
        for entry in self.entries.values_mut() {
            entry.is_current = false;
        }
    }

    pub fn finish(
        &mut self,
        ctx: &egui::Context,
        id: ImageId,
        result: Result<LoadedThumbnail, TaskError>,
    ) -> Result<(), TaskError> {
        self.running -= 1;
        // A removed or evicted photo must not be reinserted by an old result.
        let Some(entry) = self.entries.get_mut(&id) else {
            return Ok(());
        };
        let loaded = match result {
            Ok(loaded) => loaded,
            Err(e) => {
                entry.has_failed = true;
                return Err(e);
            }
        };
        entry.has_failed = loaded.image.is_none();
        if let Some(image) = loaded.image {
            let size = [image.width() as usize, image.height() as usize];
            let pixels = egui::ColorImage::from_rgba_unmultiplied(size, &image);
            let options = egui::TextureOptions::LINEAR;
            entry.texture = Some(ctx.load_texture("thumbnail", pixels, options));
        }
        Ok(())
    }

    /// Forget the thumbnails that were not shown for the longest time.
    fn limit(&mut self) {
        if self.entries.len() <= MAX_KEPT {
            return;
        }
        let mut uses: Vec<_> = self.entries.values().map(|entry| entry.last_use).collect();
        uses.sort_unstable();
        let oldest = uses[uses.len() - MAX_KEPT / 2];
        let frame = self.frame;
        self.entries
            .retain(|_, entry| entry.last_use >= oldest || entry.last_use == frame);
    }
}

impl LumenarkApp {
    /// Load missing thumbnails for photos that are visible now.
    pub(crate) fn request_thumbnails(&mut self, ctx: &egui::Context, visible: &[ImageId]) {
        let Some(catalog) = &self.catalog else { return };
        let thumbnails = &mut self.library.thumbnails;
        thumbnails.frame += 1;
        for &id in visible {
            let entry = thumbnails.entries.entry(id).or_default();
            entry.last_use = thumbnails.frame;
            if entry.is_current || thumbnails.running >= MAX_RUNNING {
                continue;
            }
            entry.is_current = true;
            let Ok((image, graph)) = catalog.get_image(id) else {
                entry.has_failed = true;
                continue;
            };
            thumbnails.running += 1;
            let storage = thumbnails.storage.clone();
            let renderer = Arc::clone(&self.renderer);
            let work = move || {
                if image.format.is_video() {
                    return Ok(LoadedThumbnail {
                        is_missing: !image.path.exists(),
                        image: None,
                    });
                }
                let is_missing = !image.path.exists();
                let image = match storage.load(&renderer, &image, &graph) {
                    Ok(image) => Some(renderer.display().convert_srgb(image)),
                    Err(e @ ServiceError::Image(ImageError::LensCorrection)) => {
                        return Err(e);
                    }
                    Err(e) => {
                        tracing::warn!(error = %e, "No thumbnail");
                        None
                    }
                };
                Ok(LoadedThumbnail { image, is_missing })
            };
            self.tasks
                .run(ctx, work, move |result| TaskResult::Thumbnail {
                    id,
                    result,
                });
        }
        thumbnails.limit();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removed_thumbnail_result_is_not_reinserted() {
        let dir = tempfile::tempdir().unwrap();
        let mut textures = ThumbnailTextures::new(Thumbnails::new(dir.path().join("cache")));
        let id = ImageId::new();
        textures.entries.insert(id, Entry::default());
        textures.running = 1;
        textures.remove(&[id]);
        textures
            .finish(
                &egui::Context::default(),
                id,
                Ok(LoadedThumbnail {
                    image: None,
                    is_missing: false,
                }),
            )
            .unwrap();
        assert!(!textures.entries.contains_key(&id));
        assert_eq!(textures.running, 0);
    }

    #[test]
    fn lens_error_is_returned_and_marks_the_entry_as_failed() {
        let dir = tempfile::tempdir().unwrap();
        let mut textures = ThumbnailTextures::new(Thumbnails::new(dir.path().join("cache")));
        let id = ImageId::new();
        textures.entries.insert(id, Entry::default());
        textures.running = 1;
        let error = Box::new(ServiceError::Image(ImageError::LensCorrection)) as TaskError;

        let result = textures.finish(&egui::Context::default(), id, Err(error));
        assert!(result.is_err());
        assert!(textures.entries[&id].has_failed);
        assert_eq!(textures.running, 0);
    }
}
