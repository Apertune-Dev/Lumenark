//! The editing session for one open image.

use apertune_catalog::Catalog;
use apertune_core::{EditGraph, ImageRef};
use apertune_image::apply_edit_graph;
use image::RgbaImage;

use crate::error::ServiceError;

/// One open image: its catalog reference, edits, and unedited pixels.
///
/// These always belong together. Replace the whole session to switch images.
pub struct ImageSession {
    pub(crate) image_ref: ImageRef,
    pub(crate) graph: EditGraph,
    pub(crate) original: RgbaImage,
}

impl ImageSession {
    /// Metadata of the open image.
    pub fn image_ref(&self) -> &ImageRef {
        &self.image_ref
    }

    /// Current edits of the open image.
    pub fn graph(&self) -> &EditGraph {
        &self.graph
    }

    /// Render the image with all edits applied. The original pixels are kept.
    pub fn render(&self) -> RgbaImage {
        let mut rendered = self.original.clone();
        apply_edit_graph(&mut rendered, &self.graph);
        rendered
    }

    /// Set the exposure and save the edit graph to the catalog, if there is one.
    ///
    /// The edit stays active in this session even if saving fails.
    pub fn set_exposure(&mut self, catalog: Option<&Catalog>, ev: f32) -> Result<(), ServiceError> {
        self.graph.set_exposure(ev);
        if let Some(catalog) = catalog {
            catalog.update_edit_graph(self.image_ref.id, &self.graph)?;
        }
        Ok(())
    }
}
