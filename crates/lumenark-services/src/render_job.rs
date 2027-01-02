//! Rendering for the screen, which can run on another thread.

use std::sync::{Arc, Weak};

use image::RgbaImage;
use lumenark_core::{EditGraph, Mask};
use lumenark_image::{Display, HistogramTask, LinearImage, Photo, Preview, Renderer, View};

use crate::develop::session::{ImageSession, Shown};
use crate::error::ServiceError;
use crate::thumbnails::LAYER_THUMBNAIL_SIZE;

/// Tells whether two sessions or jobs belong to the same opened photo, without keeping it.
#[derive(Clone)]
pub struct PhotoKey(Weak<Photo>);

impl PartialEq for PhotoKey {
    fn eq(&self, other: &Self) -> bool {
        self.0.ptr_eq(&other.0)
    }
}

/// A photo with its edits at one moment. Later edits do not change it.
pub struct RenderJob {
    photo: Arc<Photo>,
    graph: EditGraph,
    /// Colored red in previews.
    mask: Option<Mask>,
    /// The screen for previews, unless it is that of the renderer.
    display: Option<Arc<Display>>,
}

impl RenderJob {
    /// Prepare previews for another screen than that of the renderer.
    pub fn on(self, display: Option<Arc<Display>>) -> Self {
        Self { display, ..self }
    }

    /// Whether rendering takes so long that it should not run on the UI thread.
    pub fn is_slow(&self, renderer: &Renderer) -> bool {
        renderer.needs_cpu(&self.photo, &self.graph)
    }

    /// Render a part of the photo. Fails if the edits contain something the renderer does not
    /// support yet.
    pub fn preview(&self, renderer: &Renderer, view: View) -> Result<Preview, ServiceError> {
        let display = self.display.clone().unwrap_or_else(|| renderer.display());
        let mask = self.mask.as_ref();
        Ok(renderer.preview_on(&display, &self.photo, &self.graph, view, mask)?)
    }

    /// Like [`preview`](Self::preview), for something that happens before the picture is [shown](Self::show).
    pub(crate) fn for_next_step(
        &self,
        renderer: &Renderer,
        view: View,
    ) -> Result<LinearImage, ServiceError> {
        let display = self.display.clone().unwrap_or_else(|| renderer.display());
        let mask = self.mask.as_ref();
        Ok(renderer.render_for_preview(&display, &self.photo, &self.graph, view, mask)?)
    }

    /// Show a part of a picture that has all edits.
    pub(crate) fn show(
        &self,
        renderer: &Renderer,
        image: LinearImage,
        view: View,
    ) -> Result<Preview, ServiceError> {
        let display = self.display.clone().unwrap_or_else(|| renderer.display());
        Ok(renderer.preview_finished(&display, image, view)?)
    }

    /// Start calculating the histogram of the whole photo.
    pub fn start_histogram(&self, renderer: &Renderer) -> Result<HistogramTask, ServiceError> {
        Ok(renderer.start_histogram(&self.photo, &self.graph)?)
    }

    /// Render a small preview of the first `layer_count` layers from the bottom together with
    /// the background. 0 shows only the background.
    pub fn layer_thumbnail(
        mut self,
        renderer: &Renderer,
        layer_count: usize,
    ) -> Result<RgbaImage, ServiceError> {
        self.graph.layers.truncate(layer_count);
        self.graph.look = None;
        let size = self.graph.geometry.output_size(self.photo.size());
        let scale = LAYER_THUMBNAIL_SIZE as f32 / size[0].max(size[1]).max(1) as f32;
        let view = View {
            output: size.map(|side| ((side as f32 * scale).round() as u32).max(1)),
            ..View::full(size)
        };
        Ok(renderer.preview_cpu(&self.photo, &self.graph, view)?)
    }
}

impl ImageSession {
    /// Stays the same when the noise of the photo is removed, so that previews do not disappear meanwhile.
    pub fn photo_key(&self) -> PhotoKey {
        PhotoKey(Arc::downgrade(&self.denoising.original))
    }

    /// Everything that is needed to render the current edits.
    pub fn render_job(&self) -> RenderJob {
        RenderJob {
            photo: Arc::clone(&self.photo),
            graph: self.graph.clone(),
            mask: None,
            display: None,
        }
    }

    /// Like [`render_job`](Self::render_job), for a preview that can differ from the edits. Its
    /// geometry can show more than the crop. The mask of the layer `shown.mask`, if it has one,
    /// is colored red.
    pub fn preview_job(&self, shown: &Shown) -> RenderJob {
        let layer = shown.mask.and_then(|id| self.graph.layer(id));
        let mask = layer.and_then(|layer| layer.mask.clone());
        let mut graph = if shown.is_unedited {
            self.graph.reset()
        } else {
            self.graph.clone()
        };
        graph.geometry = shown.geometry;
        let photo = if shown.is_unedited {
            &self.denoising.original
        } else {
            &self.photo
        };
        RenderJob {
            photo: Arc::clone(photo),
            graph,
            mask,
            display: None,
        }
    }
}
