//! Layers that are saved to use them again in other photos.
//!
//! A template has the masks as the user saw them, so a gradient over the sky is at the top of
//! every photo, however it was turned. Subjects are not saved. They are searched for again in
//! each photo, which takes a while, so that part can run on another thread. Only adding the
//! result needs the session or the catalog.

use std::path::PathBuf;
use std::sync::Arc;

use lumenark_catalog::{Catalog, HistorySave};
use lumenark_core::{
    EditGraph, Geometry, ImageId, Layer, LayerId, LayerType, Mask, MaskImage, MaskShape,
};
use lumenark_image::{Photo, Renderer, decode_image};
use serde::{Deserialize, Serialize};
use tracing::warn;

use crate::error::ServiceError;
use crate::history::History;
use crate::preset_store::Preset;
use crate::session::{ImageSession, SubjectSearch};

/// Named layers with their masks.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LayerTemplate {
    /// Unique among templates.
    pub name: String,
    /// Width and height of the turned photo that it was made with.
    size: [f32; 2],
    layer_count: usize,
    /// An edit graph with only the layers, so that templates of older versions are upgraded in
    /// the same way as edits. It is read when it is needed. One that this version cannot
    /// read does not affect the others.
    edits: serde_json::Value,
}

impl LayerTemplate {
    /// Save the given layers, or all if there are none. `None` if the photo has no layers.
    pub fn from_session(
        name: String,
        session: &ImageSession,
        ids: &[LayerId],
    ) -> Result<Option<Self>, ServiceError> {
        let graph = session.graph();
        let mut layers = if ids.is_empty() {
            graph.layers.clone()
        } else {
            let ids = graph.outermost(ids);
            ids.iter()
                .filter_map(|id| graph.layer(*id).cloned())
                .collect()
        };
        if layers.is_empty() {
            return Ok(None);
        }
        let photo = session.photo_size();
        let size = graph.geometry.turned_size(photo);
        let map = MaskMap::to_shown(&graph.geometry, photo);
        for_each_mask(&mut layers, &mut |mask| {
            for component in &mut mask.components {
                map.apply(&mut component.shape);
                if let MaskShape::Subject { image, .. } = &mut component.shape {
                    *image = no_subject()?;
                }
            }
            Some(())
        });
        let mut graph = EditGraph::new(ImageId::new());
        graph.layers = layers;
        let edits = graph.to_json().map_err(ServiceError::Template)?;
        Ok(Some(Self {
            name,
            size,
            layer_count: count_layers(&graph.layers),
            edits: serde_json::from_str(&edits).map_err(|e| ServiceError::Template(e.into()))?,
        }))
    }

    /// How many layers there are, with those in groups.
    pub fn layer_count(&self) -> usize {
        self.layer_count
    }

    fn layers(&self) -> Result<Vec<Layer>, ServiceError> {
        let graph = EditGraph::from_json(&self.edits.to_string());
        Ok(graph.map_err(ServiceError::Template)?.layers)
    }

    /// The layers with masks for another photo. Subjects are still missing.
    fn placed(&self, geometry: &Geometry, photo: [u32; 2]) -> Result<Vec<Layer>, ServiceError> {
        let mut layers = self.layers()?;
        let map = MaskMap::to_photo(self.size, geometry, photo);
        for layer in &mut layers {
            layer.renew_ids();
        }
        for_each_mask(&mut layers, &mut |mask| {
            for component in &mut mask.components {
                map.apply(&mut component.shape);
            }
            Some(())
        });
        Ok(layers)
    }
}

impl Preset for LayerTemplate {
    fn name(&self) -> &str {
        &self.name
    }

    fn set_name(&mut self, name: String) {
        self.name = name;
    }
}

/// Takes the place of a subject until it is searched for.
fn no_subject() -> Option<Arc<MaskImage>> {
    MaskImage::new(1, 1, vec![0]).map(Arc::new)
}

fn count_layers(layers: &[Layer]) -> usize {
    let count = |layer: &Layer| 1 + count_layers(layer.children());
    layers.iter().map(count).sum()
}

fn for_each_mask(layers: &mut [Layer], change: &mut impl FnMut(&mut Mask) -> Option<()>) {
    for layer in layers {
        if let Some(mask) = &mut layer.mask {
            change(mask);
        }
        if let LayerType::Group { layers } = &mut layer.layer_type {
            for_each_mask(layers, change);
        }
    }
}

fn has_subject(layers: &[Layer]) -> bool {
    layers.iter().any(|layer| {
        let mut shapes = layer.mask.iter().flat_map(|mask| &mask.components);
        shapes.any(|component| matches!(component.shape, MaskShape::Subject { .. }))
            || has_subject(layer.children())
    })
}

/// Moves masks between a photo and how it is shown after turning and flipping it.
///
/// Positions are fractions, so they stay at the same part of the photo. Sizes keep their
/// proportions, so that a circle is still a circle in a photo of another shape.
struct MaskMap {
    /// Width and height that sizes are fractions of, before and after.
    from: [f32; 2],
    to: [f32; 2],
    /// How much larger things get, in pixels.
    scale: f32,
    is_flipped: bool,
    quarter_turns: u8,
    /// Whether to flip after turning instead of before.
    is_reversed: bool,
}

impl MaskMap {
    fn to_shown(geometry: &Geometry, photo: [u32; 2]) -> Self {
        Self {
            from: photo.map(|side| side as f32),
            to: geometry.turned_size(photo),
            scale: 1.0,
            is_flipped: geometry.flipped,
            quarter_turns: geometry.quarter_turns % 4,
            is_reversed: false,
        }
    }

    fn to_photo(from: [f32; 2], geometry: &Geometry, photo: [u32; 2]) -> Self {
        let to = photo.map(|side| side as f32);
        Self {
            from,
            to,
            scale: ((to[0] * to[1]) / (from[0] * from[1]).max(1.0)).sqrt(),
            is_flipped: geometry.flipped,
            quarter_turns: (4 - geometry.quarter_turns % 4) % 4,
            is_reversed: true,
        }
    }

    fn point(&self, [mut x, mut y]: [f32; 2]) -> [f32; 2] {
        if self.is_flipped && !self.is_reversed {
            x = 1.0 - x;
        }
        for _ in 0..self.quarter_turns {
            [x, y] = [1.0 - y, x];
        }
        if self.is_flipped && self.is_reversed {
            x = 1.0 - x;
        }
        [x, y]
    }

    fn rotation(&self, degrees: f32) -> f32 {
        let turned = 90.0 * f32::from(self.quarter_turns);
        let degrees = match (self.is_flipped, self.is_reversed) {
            (false, _) => degrees + turned,
            (true, false) => turned - degrees,
            (true, true) => -(degrees + turned),
        };
        // An ellipse looks the same after half a turn.
        if (-90.0..=90.0).contains(&degrees) {
            degrees
        } else {
            (degrees + 90.0).rem_euclid(180.0) - 90.0
        }
    }

    fn length(&self, fraction: f32, axis: usize) -> f32 {
        fraction * self.scale * self.from[axis] / self.to[axis]
    }

    fn apply(&self, shape: &mut MaskShape) {
        match shape {
            MaskShape::LinearGradient { start, end } => {
                *start = self.point(*start);
                *end = self.point(*end);
            }
            MaskShape::RadialGradient {
                center,
                radius,
                rotation_degrees,
            } => {
                *center = self.point(*center);
                *radius = [0, 1].map(|axis| self.length(radius[axis], axis));
                *rotation_degrees = self.rotation(*rotation_degrees);
            }
            MaskShape::Brush { strokes } => {
                for stroke in strokes {
                    for point in &mut stroke.points {
                        *point = self.point(*point);
                    }
                    stroke.radius = self.length(stroke.radius, 0);
                }
            }
            MaskShape::Subject { area, .. } => {
                let [a, b] = area.map(|corner| self.point(corner));
                *area = [
                    [a[0].min(b[0]), a[1].min(b[1])],
                    [a[0].max(b[0]), a[1].max(b[1])],
                ];
            }
            MaskShape::LuminanceRange { .. }
            | MaskShape::ColorRange { .. }
            | MaskShape::AiSubject { .. }
            | MaskShape::AiSky { .. } => {}
        }
    }
}

/// Why the user should look at a mask that came from a template.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MaskDoubt {
    /// It was painted by hand for another photo.
    Painted,
    /// The subject was searched for at the same place.
    FoundSubject,
    /// There is no subject at that place. The layer is hidden, because it would change
    /// the wrong part of the photo.
    MissingSubject,
}

/// Layers for one photo that are not part of its edits yet.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PlacedLayers {
    layers: Vec<Layer>,
    pub doubts: Vec<(LayerId, MaskDoubt)>,
}

/// Fits a template to the open photo, which can run on another thread.
pub struct TemplateSearch {
    photo: Arc<Photo>,
    graph: EditGraph,
    layers: Vec<Layer>,
}

impl TemplateSearch {
    /// This is slow if the template has subjects.
    pub fn run(self) -> PlacedLayers {
        find_masks(self.layers, Some(&self.photo), &self.graph)
    }
}

impl ImageSession {
    /// Prepare to use a template in this photo.
    pub fn template_search(
        &self,
        template: &LayerTemplate,
    ) -> Result<TemplateSearch, ServiceError> {
        Ok(TemplateSearch {
            layers: template.placed(&self.graph.geometry, self.photo_size())?,
            photo: Arc::clone(&self.photo),
            graph: self.graph.clone(),
        })
    }
}

/// Search for the subjects, and find out what the user should check.
fn find_masks(
    mut layers: Vec<Layer>,
    photo: Option<&Arc<Photo>>,
    graph: &EditGraph,
) -> PlacedLayers {
    let mut finder = SubjectFinder {
        photo,
        graph,
        found: Vec::new(),
        doubts: Vec::new(),
    };
    finder.visit(&mut layers);
    let doubts = finder.doubts;
    PlacedLayers { layers, doubts }
}

struct SubjectFinder<'a> {
    photo: Option<&'a Arc<Photo>>,
    graph: &'a EditGraph,
    /// Several layers often have the same subject.
    found: Vec<([[f32; 2]; 2], Option<MaskShape>)>,
    doubts: Vec<(LayerId, MaskDoubt)>,
}

impl SubjectFinder<'_> {
    fn visit(&mut self, layers: &mut [Layer]) {
        for layer in layers {
            let mut doubt = None;
            if let Some(mask) = &mut layer.mask {
                mask.components.retain_mut(|component| {
                    let area = match &component.shape {
                        MaskShape::Brush { .. } => {
                            doubt.get_or_insert(MaskDoubt::Painted);
                            return true;
                        }
                        MaskShape::Subject { area, .. } => *area,
                        _ => return true,
                    };
                    if let Some(shape) = self.subject(area) {
                        component.shape = shape;
                        if doubt != Some(MaskDoubt::MissingSubject) {
                            doubt = Some(MaskDoubt::FoundSubject);
                        }
                        true
                    } else {
                        doubt = Some(MaskDoubt::MissingSubject);
                        false
                    }
                });
            }
            if doubt == Some(MaskDoubt::MissingSubject) {
                layer.enabled = false;
            }
            self.doubts.extend(doubt.map(|doubt| (layer.id, doubt)));
            if let LayerType::Group { layers } = &mut layer.layer_type {
                self.visit(layers);
            }
        }
    }

    fn subject(&mut self, area: [[f32; 2]; 2]) -> Option<MaskShape> {
        if let Some((_, shape)) = self.found.iter().find(|(known, _)| *known == area) {
            return shape.clone();
        }
        let shape = self.photo.and_then(|photo| {
            let search = SubjectSearch::new(Arc::clone(photo), area, self.graph);
            search.run().ok()
        });
        self.found.push((area, shape.clone()));
        shape
    }
}

/// Add the layers above the others. Returns their IDs, without those inside groups.
pub fn add_placed_layers(session: &mut ImageSession, placed: PlacedLayers) -> Vec<LayerId> {
    let ids = placed.layers.iter().map(|layer| layer.id).collect();
    session.graph.layers.extend(placed.layers);
    ids
}

/// Fits a template to photos that are not open.
pub struct TemplateJob {
    template: LayerTemplate,
    photos: Vec<(ImageId, PathBuf, EditGraph, [u32; 2])>,
}

#[derive(Default)]
pub struct TemplateReport {
    pub photos: Vec<(ImageId, PlacedLayers)>,
    /// How many photos could not be read or changed.
    pub failed: usize,
}

impl TemplateJob {
    /// Read what is known about the photos.
    pub fn new(
        catalog: &Catalog,
        template: LayerTemplate,
        ids: &[ImageId],
    ) -> Result<Self, ServiceError> {
        // Fails now instead of once for every photo.
        template.layers()?;
        let photo = |id: &ImageId| {
            let (image, graph) = catalog.get_image(*id)?;
            Ok((*id, image.path, graph, [image.width, image.height]))
        };
        Ok(Self {
            template,
            photos: ids.iter().map(photo).collect::<Result<_, ServiceError>>()?,
        })
    }

    /// This is slow if the template has subjects, because every photo is read then.
    pub fn run(self) -> TemplateReport {
        let mut report = TemplateReport::default();
        for (id, path, graph, size) in self.photos {
            match fit(&self.template, &path, &graph, size) {
                Ok(placed) => report.photos.push((id, placed)),
                Err(e) => {
                    warn!(error = %e, path = %path.display(), "Cannot use template for photo");
                    report.failed += 1;
                }
            }
        }
        report
    }
}

fn fit(
    template: &LayerTemplate,
    path: &std::path::Path,
    graph: &EditGraph,
    size: [u32; 2],
) -> Result<PlacedLayers, ServiceError> {
    let layers = template.placed(&graph.geometry, size)?;
    if !has_subject(&layers) {
        return Ok(find_masks(layers, None, graph));
    }
    let decoded = decode_image(path)?;
    let photo = Arc::new(Renderer::cpu().prepare(decoded.image, decoded.look));
    Ok(find_masks(layers, Some(&photo), graph))
}

/// Add layers to a photo that is not open, as a step of its history.
pub fn finish_template(
    catalog: &Catalog,
    id: ImageId,
    placed: PlacedLayers,
) -> Result<(), ServiceError> {
    let (_, mut graph) = catalog.get_image(id)?;
    let mut history = History::load_from(catalog, id, &graph)?;
    graph.layers.extend(placed.layers);
    history.finish_step(&graph);
    let (new_entries, renamed) = history.pending_save();
    catalog.save_history(
        id,
        &HistorySave {
            graph: &graph,
            position: history.current_position(),
            new_entries: &new_entries,
            renamed: &renamed,
        },
    )?;
    Ok(())
}

#[cfg(test)]
mod tests;
