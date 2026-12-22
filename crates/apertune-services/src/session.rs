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
    ///
    /// Fails if the edits contain something the renderer does not support yet.
    pub fn render(&self) -> Result<RgbaImage, ServiceError> {
        let mut rendered = self.original.clone();
        apply_edit_graph(&mut rendered, &self.graph)?;
        Ok(rendered)
    }

    /// Set the exposure of the whole image, in EV.
    ///
    /// Call [`save`](Self::save) once the user is done, not for every slider step.
    pub fn set_exposure(&mut self, ev: f32) {
        self.graph.base.exposure = ev;
    }

    /// Save the edits to the catalog.
    pub fn save(&self, catalog: &Catalog) -> Result<(), ServiceError> {
        catalog.update_edit_graph(self.image_ref.id, &self.graph)?;
        Ok(())
    }
}
