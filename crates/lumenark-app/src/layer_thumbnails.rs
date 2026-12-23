//! Cached thumbnails for layers in the layer stack panel.
//!
//! Each layer gets a small preview showing the cumulative edit effect up to
//! and including that layer. Thumbnails are cached by a hash of the graph
//! state; any edit invalidates all of them. Rendering is done on the CPU at
//! a small size, which is fast enough to do synchronously.

use std::collections::HashMap;

use eframe::egui;
use lumenark_core::{EditGraph, LayerId};
use lumenark_image::Renderer;
use lumenark_services::ImageSession;

/// Display size of a layer thumbnail in points.
pub const LAYER_THUMB_SIZE: f32 = 36.0;

/// A cached layer thumbnail.
struct Entry {
    texture: egui::TextureHandle,
    /// Hash of the graph state when this thumbnail was rendered.
    graph_hash: u64,
}

/// Cache of layer thumbnails, keyed by layer ID.
#[derive(Default)]
pub struct LayerThumbnailCache {
    entries: HashMap<LayerId, Entry>,
}

impl LayerThumbnailCache {
    pub fn new() -> Self {
        Self::default()
    }

    /// Get the thumbnail for a layer, rendering it if the cache is stale.
    ///
    /// `layer_index` is the position in the graph's layer stack
    /// (`graph.layers.len()` for the background). Returns `None` if rendering
    /// failed.
    pub fn get(
        &mut self,
        ctx: &egui::Context,
        renderer: &Renderer,
        session: &ImageSession,
        layer_id: LayerId,
        layer_index: usize,
    ) -> Option<egui::TextureHandle> {
        let graph = session.graph();
        let graph_hash = hash_graph(graph);

        // Return the cached thumbnail if it matches the current graph.
        if let Some(entry) = self.entries.get(&layer_id)
            && entry.graph_hash == graph_hash
        {
            return Some(entry.texture.clone());
        }

        // Render a new thumbnail.
        let image =
            lumenark_services::render_layer_thumbnail(renderer, session, layer_index).ok()?;

        let size = [image.width() as usize, image.height() as usize];
        let pixels = egui::ColorImage::from_rgba_unmultiplied(size, image.as_raw());
        let texture = ctx.load_texture("layer_thumbnail", pixels, egui::TextureOptions::LINEAR);

        self.entries.insert(
            layer_id,
            Entry {
                texture: texture.clone(),
                graph_hash,
            },
        );
        Some(texture)
    }

    /// Remove thumbnails for layers that no longer exist.
    pub fn retain(&mut self, graph: &EditGraph) {
        let mut ids: std::collections::HashSet<LayerId> = std::collections::HashSet::new();
        collect_layer_ids(&graph.layers, &mut ids);
        self.entries.retain(|id, _| ids.contains(id));
    }

    /// Clear all cached thumbnails, for example when a different photo opens.
    pub fn clear(&mut self) {
        self.entries.clear();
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

/// Hash the graph state for cache invalidation.
///
/// Uses a simple FNV-style hash over the serialized graph. Any change to
/// the graph invalidates all thumbnails, which is conservative but correct.
fn hash_graph(graph: &EditGraph) -> u64 {
    let Ok(json) = graph.to_json() else {
        return 0;
    };
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in json.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}
