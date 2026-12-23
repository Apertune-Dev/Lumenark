//! The editing session for one open image.

use std::sync::Arc;

use lumenark_catalog::Catalog;
use lumenark_core::{
    ADJUSTMENT_RANGE, Adjustments, EditGraph, Geometry, ImageRef, LayerId, LayerType, MaskShape,
    WhiteBalance,
};
use lumenark_image::{
    Histogram, HistogramTask, LinearImage, Metadata, Photo, Preview, Renderer, View,
};

use crate::error::ServiceError;

/// Steps that can be undone. A step is small, except for long brush strokes.
const MAX_UNDO_STEPS: usize = 100;

/// One open image: its catalog reference, edits, and unedited photo.
///
/// These always belong together. Replace the whole session to switch images.
pub struct ImageSession {
    pub(crate) image_ref: ImageRef,
    pub(crate) graph: EditGraph,
    /// Shared with exports that run in the background.
    pub(crate) photo: Arc<Photo>,
    /// Metadata of the file, for exports.
    pub(crate) metadata: Arc<Metadata>,
    history: History,
}

/// What a preview shows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shown {
    pub geometry: Geometry,
    /// The layer whose mask is colored red.
    pub mask: Option<LayerId>,
    /// Leave out all edits except the geometry.
    pub is_unedited: bool,
}

/// Finds a subject, which can run on another thread.
pub struct SubjectSearch {
    photo: Arc<Photo>,
    area: [[f32; 2]; 2],
}

impl SubjectSearch {
    /// The mask of the subject. This is slow.
    pub fn run(self) -> Result<MaskShape, ServiceError> {
        let image = self.photo.find_subject(self.area);
        Ok(MaskShape::Subject {
            area: self.area,
            image: image.ok_or(ServiceError::NoSubject)?.into(),
        })
    }
}

/// Edits before and after the current ones.
struct History {
    /// Edits at the end of the latest step.
    current: EditGraph,
    undo: Vec<EditGraph>,
    redo: Vec<EditGraph>,
}

impl History {
    fn new(graph: &EditGraph) -> Self {
        Self {
            current: graph.clone(),
            undo: Vec::new(),
            redo: Vec::new(),
        }
    }
}

impl ImageSession {
    pub(crate) fn new(
        image_ref: ImageRef,
        graph: EditGraph,
        photo: Photo,
        metadata: Metadata,
    ) -> Self {
        Self {
            history: History::new(&graph),
            image_ref,
            graph,
            photo: Arc::new(photo),
            metadata: Arc::new(metadata),
        }
    }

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
    /// Call [`finish_step`](Self::finish_step) and [`save`](Self::save) once the
    /// user is done, not for every change.
    pub fn graph_mut(&mut self) -> &mut EditGraph {
        &mut self.graph
    }

    /// Width and height of the result in pixels, after cropping and turning.
    pub fn size(&self) -> [u32; 2] {
        self.graph.geometry.output_size(self.photo_size())
    }

    /// Width and height of the whole photo in pixels.
    pub fn photo_size(&self) -> [u32; 2] {
        self.photo.size()
    }

    /// Crop, straighten, turn, or flip the photo. A crop that reaches beyond the photo is
    /// reduced.
    pub fn set_geometry(&mut self, geometry: Geometry) {
        self.graph.geometry = geometry.fitted(self.photo_size());
    }

    /// Render the visible part of the image.
    ///
    /// `geometry` can differ from the saved one, to show more than the crop. The mask of the layer `shown_mask`, if it has one, is colored red. Fails if
    /// the edits contain something the renderer does not support yet.
    pub fn preview(
        &self,
        renderer: &Renderer,
        view: View,
        shown: &Shown,
    ) -> Result<Preview, ServiceError> {
        let mask = shown
            .mask
            .and_then(|id| self.graph.layer(id))
            .and_then(|layer| layer.mask.as_ref());
        if shown.is_unedited {
            let mut unedited = EditGraph::new(self.graph.image_id);
            unedited.geometry = shown.geometry;
            return Ok(renderer.preview(&self.photo, &unedited, view, mask)?);
        }
        if shown.geometry != self.graph.geometry {
            let mut graph = self.graph.clone();
            graph.geometry = shown.geometry;
            return Ok(renderer.preview(&self.photo, &graph, view, mask)?);
        }
        Ok(renderer.preview(&self.photo, &self.graph, view, mask)?)
    }

    /// Prepare to find a subject in an area, given as its top left and bottom right corner
    /// in fractions of the photo.
    pub fn subject_search(&self, area: [[f32; 2]; 2]) -> SubjectSearch {
        SubjectSearch {
            photo: Arc::clone(&self.photo),
            area,
        }
    }

    /// Brightness of the unedited photo at a position given as fractions of its
    /// size, for setting up luminance range masks.
    pub fn luminance_at(&self, position: [f32; 2]) -> f32 {
        self.photo.luminance_at(position)
    }

    /// Render the whole image at full resolution with all edits applied.
    pub fn render_full(&self, renderer: &Renderer) -> Result<LinearImage, ServiceError> {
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

    /// Set the adjustments of the whole image.
    ///
    /// Call [`finish_step`](Self::finish_step) and [`save`](Self::save) once the
    /// user is done, not for every slider step.
    pub fn set_adjustments(&mut self, adjustments: Adjustments) {
        self.graph.base = adjustments;
    }

    /// Set the white balance of the whole image so that the color at a position,
    /// given as fractions of its size, becomes grey.
    ///
    /// Returns `false` if the photo is too dark there.
    ///
    /// `layer` gets what is missing after the white balance of the background.
    pub fn pick_white_balance(&mut self, position: [f32; 2], layer: Option<LayerId>) -> bool {
        let Some([temperature, tint]) = self.photo.neutral_white_balance(position) else {
            return false;
        };
        let base = self.graph.base.white_balance;
        let layer = layer.and_then(|id| self.graph.layer_mut(id));
        if let Some(layer) = layer {
            let LayerType::Adjustments(adjustments) = &mut layer.layer_type else {
                return false;
            };
            let rest = |wanted: f32, base: f32| {
                (wanted - base).clamp(*ADJUSTMENT_RANGE.start(), *ADJUSTMENT_RANGE.end())
            };
            adjustments.white_balance.temperature = rest(temperature, base.temperature);
            adjustments.white_balance.tint = rest(tint, base.tint);
        } else {
            self.graph.base.white_balance = WhiteBalance { temperature, tint };
        }
        true
    }

    /// Combine all changes since the last call into one step that can be undone.
    ///
    /// Does nothing if there were none.
    pub fn finish_step(&mut self) {
        if self.graph == self.history.current {
            return;
        }
        let before = std::mem::replace(&mut self.history.current, self.graph.clone());
        self.history.undo.push(before);
        if self.history.undo.len() > MAX_UNDO_STEPS {
            self.history.undo.remove(0);
        }
        self.history.redo.clear();
    }

    /// Go back by one step. Returns whether there was one.
    pub fn undo(&mut self) -> bool {
        self.finish_step();
        let Some(graph) = self.history.undo.pop() else {
            return false;
        };
        self.graph = graph.clone();
        let undone = std::mem::replace(&mut self.history.current, graph);
        self.history.redo.push(undone);
        true
    }

    /// Repeat the step that was undone last. Returns whether there was one.
    pub fn redo(&mut self) -> bool {
        self.finish_step();
        let Some(graph) = self.history.redo.pop() else {
            return false;
        };
        self.graph = graph.clone();
        let before = std::mem::replace(&mut self.history.current, graph);
        self.history.undo.push(before);
        true
    }

    pub fn can_undo(&self) -> bool {
        !self.history.undo.is_empty() || self.graph != self.history.current
    }

    pub fn can_redo(&self) -> bool {
        !self.history.redo.is_empty() && self.graph == self.history.current
    }

    /// Save the edits to the catalog.
    pub fn save(&self, catalog: &Catalog) -> Result<(), ServiceError> {
        catalog.update_edit_graph(self.image_ref.id, &self.graph)?;
        Ok(())
    }

    /// Replace the edit graph, used when switching between virtual copies.
    ///
    /// Also updates the image reference so saves go to the correct variant. The
    /// steps that could be undone belong to the other copy, so they are dropped.
    pub fn replace_graph(&mut self, image_ref: ImageRef, graph: EditGraph) {
        self.history = History::new(&graph);
        self.image_ref = image_ref;
        self.graph = graph;
    }
}
