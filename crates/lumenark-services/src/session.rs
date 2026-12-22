//! The editing session for one open image.

use image::RgbaImage;
use lumenark_catalog::Catalog;
use lumenark_core::{EditGraph, ImageRef};
use lumenark_image::{Histogram, HistogramTask, Photo, Preview, Renderer, View};

use crate::error::ServiceError;

/// One open image: its catalog reference, edits, and unedited photo.
///
/// These always belong together. Replace the whole session to switch images.
pub struct ImageSession {
    pub(crate) image_ref: ImageRef,
    pub(crate) graph: EditGraph,
    pub(crate) photo: Photo,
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

    /// Mutable access to the edit graph for layer operations.
    ///
    /// Call [`save`](Self::save) once the user is done, not for every change.
    pub fn graph_mut(&mut self) -> &mut EditGraph {
        &mut self.graph
    }

    /// Width and height of the photo in pixels.
    pub fn size(&self) -> [u32; 2] {
        self.photo.size()
    }

    /// Render the visible part of the image with all edits applied.
    ///
    /// Fails if the edits contain something the renderer does not support yet.
    pub fn preview(&self, renderer: &Renderer, view: View) -> Result<Preview, ServiceError> {
        Ok(renderer.preview(&self.photo, &self.graph, view)?)
    }

    /// Render the whole image at full resolution with all edits applied.
    pub fn render_full(&self, renderer: &Renderer) -> Result<RgbaImage, ServiceError> {
        Ok(renderer.render_full(&self.photo, &self.graph)?)
    }

    /// Start calculating the histogram of the whole image with all edits applied.
    pub fn start_histogram(&self, renderer: &Renderer) -> Result<HistogramTask, ServiceError> {
        Ok(renderer.start_histogram(&self.photo, &self.graph)?)
    }

    /// The finished histogram, or the task again if it is not ready.
    pub fn finish_histogram(
        &self,
        renderer: &Renderer,
        task: HistogramTask,
    ) -> Result<Result<Histogram, HistogramTask>, ServiceError> {
        Ok(renderer.finish_histogram(&self.photo, &self.graph, task)?)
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

    /// Replace the edit graph, used when switching between virtual copies.
    ///
    /// Also updates the image reference so saves go to the correct variant.
    pub fn replace_graph(&mut self, image_ref: ImageRef, graph: EditGraph) {
        self.image_ref = image_ref;
        self.graph = graph;
    }
}
