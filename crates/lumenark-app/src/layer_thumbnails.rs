//! Cached thumbnails for layers in the layer stack panel.
//!
//! Each layer gets a small preview showing the cumulative edit effect up to
//! and including that layer. Any edit invalidates all of them. They are rendered
//! one after the other in the background, and the old ones stay until then.

use std::collections::HashMap;
use std::sync::Arc;

use eframe::egui;
use lumenark_core::{EditGraph, LayerId};
use lumenark_services::{ImageSession, Renderer};

use crate::background::Background;
use crate::tasks::TaskError;

/// Display size of a layer thumbnail in points.
pub const LAYER_THUMB_SIZE: f32 = 36.0;

/// A cached layer thumbnail.
struct Entry {
    /// `None` if rendering failed.
    texture: Option<egui::TextureHandle>,
    /// The revision of the edits it shows.
    revision: u64,
}

struct Running {
    work: Background<egui::ColorImage>,
    layer_id: LayerId,
    revision: u64,
}

/// Cache of layer thumbnails, keyed by layer ID.
#[derive(Default)]
pub struct LayerThumbnailCache {
    entries: HashMap<LayerId, Entry>,
    running: Option<Running>,
    /// The latest edits and their number.
    graph: Option<EditGraph>,
    revision: u64,
}

impl LayerThumbnailCache {
    pub fn new() -> Self {
        Self::default()
    }

    /// Get the latest thumbnail for a layer, and start rendering a new one if it is stale.
    ///
    /// `layer_count` is how many layers from the bottom it shows. Returns `None` if there is
    /// none yet, or if rendering failed.
    pub fn get(
        &mut self,
        ctx: &egui::Context,
        renderer: &Arc<Renderer>,
        session: &ImageSession,
        layer_id: LayerId,
        layer_count: usize,
    ) -> Option<egui::TextureHandle> {
        self.receive(ctx);
        if self.graph.as_ref() != Some(session.graph()) {
            self.graph = Some(session.graph().clone());
            self.revision += 1;
        }
        let entry = self.entries.get(&layer_id);
        let is_stale = entry.is_none_or(|entry| entry.revision != self.revision);
        if is_stale && self.running.is_none() {
            let job = session.render_job();
            let renderer = Arc::clone(renderer);
            let work = Background::start(ctx, move || {
                let image = job.layer_thumbnail(&renderer, layer_count)?;
                let size = [image.width() as usize, image.height() as usize];
                let image = egui::ColorImage::from_rgba_unmultiplied(size, image.as_raw());
                Ok::<_, TaskError>(image)
            });
            self.running = Some(Running {
                work,
                layer_id,
                revision: self.revision,
            });
        }
        entry?.texture.clone()
    }

    fn receive(&mut self, ctx: &egui::Context) {
        let Some(result) = self.running.as_ref().and_then(|r| r.work.result()) else {
            return;
        };
        let Some(running) = self.running.take() else {
            return;
        };
        let texture = result
            .ok()
            .map(|image| ctx.load_texture("layer_thumbnail", image, egui::TextureOptions::LINEAR));
        let entry = Entry {
            texture,
            revision: running.revision,
        };
        self.entries.insert(running.layer_id, entry);
    }

    /// Remove thumbnails for layers that no longer exist.
    pub fn retain(&mut self, graph: &EditGraph) {
        // The background has no layer.
        let mut ids = std::collections::HashSet::from([LayerId::nil()]);
        collect_layer_ids(&graph.layers, &mut ids);
        self.entries.retain(|id, _| ids.contains(id));
    }

    /// Render all again. The old ones are shown until then.
    pub fn invalidate(&mut self) {
        self.graph = None;
    }

    /// Clear all cached thumbnails, for example when a different photo opens.
    pub fn clear(&mut self) {
        self.entries.clear();
        self.running = None;
        self.graph = None;
    }
}

/// Collect all layer IDs in the stack, including nested groups.
fn collect_layer_ids(
    layers: &[lumenark_core::Layer],
    ids: &mut std::collections::HashSet<LayerId>,
) {
    for layer in layers {
        ids.insert(layer.id);
        collect_layer_ids(layer.children(), ids);
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use lumenark_core::ImageId;

    use super::*;

    #[test]
    fn test_earlier_thumbnail_stays_until_the_next_is_ready() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("photo.png");
        image::RgbImage::new(40, 20).save(&path).unwrap();
        let renderer = Arc::new(Renderer::cpu());
        let mut session = lumenark_services::open_image(None, &renderer, &path).unwrap();
        let ctx = egui::Context::default();
        let mut cache = LayerThumbnailCache::new();
        let id = LayerId::nil();
        assert!(cache.get(&ctx, &renderer, &session, id, 0).is_none());
        let mut first = None;
        for _ in 0..500 {
            first = cache.get(&ctx, &renderer, &session, id, 0);
            if first.is_some() {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(first.is_some());
        assert!(cache.running.is_none(), "nothing is stale");

        session.graph_mut().base.light.exposure = 1.0;
        cache.retain(session.graph());
        assert!(cache.get(&ctx, &renderer, &session, id, 0) == first);
        assert!(cache.running.is_some());

        cache.retain(&EditGraph::new(ImageId::new()));
        assert!(cache.entries.contains_key(&id), "the background stays");
    }
}
