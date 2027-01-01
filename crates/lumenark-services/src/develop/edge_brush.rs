//! Brush strokes that stop at edges in the photo (ADR-068).
//!
//! Strokes and settings change at once, and the area that they select follows a moment later,
//! because finding it is slow: [`ImageSession::edge_search`] can run on another thread while the user
//! goes on painting, or undoes it. Until then, the picture of the area is an outdated one. Everything
//! that has it gets the new one, also steps of the history and copies. Saved edits always have the
//! finished area.

use std::sync::{Arc, Mutex, PoisonError};

use lumenark_core::{
    BrushStroke, EditGraph, Layer, LayerId, LayerType, LensCorrection, Mask, MaskCombine,
    MaskComponent, MaskImage, MaskShape, Repair,
};
use lumenark_image::{EdgeLimits, EdgeMap, Photo};
use tracing::warn;

use crate::develop::layers::{add_brush_stroke, add_mask_component, set_mask_component_combine};
use crate::develop::session::ImageSession;
use crate::error::ServiceError;

/// How strokes end at edges.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EdgeSettings {
    /// How strong a change of brightness or color must be to stop a stroke (0.0 to 1.0).
    pub strength: f32,
    /// How gradually the area ends there (0.0 to 1.0).
    pub softness: f32,
}

impl Default for EdgeSettings {
    fn default() -> Self {
        Self {
            strength: 0.35,
            softness: 0.0,
        }
    }
}

impl EdgeSettings {
    /// The settings of a shape, if it has them.
    pub fn of(shape: &MaskShape) -> Option<Self> {
        match shape {
            MaskShape::EdgeBrush {
                edge_strength,
                softness,
                ..
            } => Some(Self {
                strength: *edge_strength,
                softness: *softness,
            }),
            _ => None,
        }
    }

    /// A shape that nothing is painted on yet.
    pub fn shape(self) -> MaskShape {
        MaskShape::EdgeBrush {
            strokes: Vec::new(),
            edge_strength: self.strength,
            softness: self.softness,
            image: Arc::new(MaskImage::empty()),
        }
    }

    fn limits(self) -> EdgeLimits {
        EdgeLimits {
            edge_strength: self.strength,
            softness: self.softness,
        }
    }
}

/// What earlier searches in a photo found out.
#[derive(Default)]
struct Known {
    edges: Option<Edges>,
    /// Everything except for the latest stroke, which still changes.
    painted: Option<Painted>,
}

struct Edges {
    photo: Arc<Photo>,
    lens: LensCorrection,
    repairs: Vec<Repair>,
    map: Arc<EdgeMap>,
}

struct Painted {
    strokes: Vec<BrushStroke>,
    settings: EdgeSettings,
    values: Vec<f32>,
}

/// Shared by all searches in one photo.
#[derive(Clone, Default)]
pub(crate) struct KnownEdges(Arc<Mutex<Known>>);

/// The part of a session for these brushes.
#[derive(Default)]
pub(crate) struct EdgeBrushes {
    known: KnownEdges,
    /// Pictures that do not fit to the strokes next to them. No finished area shares one of them.
    outdated: Vec<Arc<MaskImage>>,
    is_prepared: bool,
    /// Whether areas were found at once, which the app does not know about.
    found_at_once: bool,
}

impl EdgeBrushes {
    fn is_outdated(&self, image: &Arc<MaskImage>) -> bool {
        self.outdated.iter().any(|other| Arc::ptr_eq(other, image))
    }

    /// A component without its area, in these edits.
    fn find<'a>(&self, graph: &'a EditGraph) -> Option<&'a MaskShape> {
        fn find<'a>(all: &EdgeBrushes, layers: &'a [Layer]) -> Option<&'a MaskShape> {
            layers.iter().find_map(|layer| {
                let components = layer.mask.iter().flat_map(|mask| &mask.components);
                let mut shapes = components.map(|component| &component.shape);
                let found = shapes.find(|shape| match shape {
                    MaskShape::EdgeBrush { image, .. } => all.is_outdated(image),
                    _ => false,
                });
                found.or_else(|| find(all, layer.children()))
            })
        }
        find(self, &graph.layers)
    }
}

/// Finds the area of strokes, which can run on another thread.
pub struct EdgeSearch {
    photo: Arc<Photo>,
    lens: LensCorrection,
    repairs: Vec<Repair>,
    strokes: Vec<BrushStroke>,
    settings: EdgeSettings,
    known: KnownEdges,
    /// Whether the user sees these strokes, and not only a step of the history.
    is_shown: bool,
}

/// The area that an [`EdgeSearch`] found.
pub struct EdgeArea {
    strokes: Vec<BrushStroke>,
    settings: EdgeSettings,
    lens: LensCorrection,
    repairs: Vec<Repair>,
    image: Arc<MaskImage>,
    is_shown: bool,
}

impl EdgeSearch {
    /// `None` if the shape is another one.
    pub(crate) fn new(
        photo: Arc<Photo>,
        shape: &MaskShape,
        graph: &EditGraph,
        known: KnownEdges,
    ) -> Option<Self> {
        Some(Self {
            photo,
            lens: graph.lens.clone(),
            repairs: graph.repairs.clone(),
            strokes: shape.strokes()?.to_vec(),
            settings: EdgeSettings::of(shape)?,
            known,
            is_shown: false,
        })
    }

    /// Find the area. This is slow for the first stroke in a photo, and takes a part of a second for
    /// others.
    pub fn run(self) -> Result<EdgeArea, ServiceError> {
        let image = self.find()?;
        Ok(EdgeArea {
            strokes: self.strokes,
            settings: self.settings,
            lens: self.lens,
            repairs: self.repairs,
            image: Arc::new(image),
            is_shown: self.is_shown,
        })
    }

    fn find(&self) -> Result<MaskImage, ServiceError> {
        let mut known = self.known.0.lock().unwrap_or_else(PoisonError::into_inner);
        let map = self.edges(&mut known)?;
        let Some((latest, earlier)) = self.strokes.split_last() else {
            return Ok(MaskImage::empty());
        };

        let limits = self.settings.limits();
        let fits = |p: &Painted| p.settings == self.settings && earlier.starts_with(&p.strokes);
        let mut painted = known
            .painted
            .take()
            .filter(fits)
            .unwrap_or_else(|| Painted {
                strokes: Vec::new(),
                settings: self.settings,
                values: vec![0.0; map.len()],
            });
        for stroke in &earlier[painted.strokes.len()..] {
            map.paint(&mut painted.values, stroke, limits);
            painted.strokes.push(stroke.clone());
        }
        let mut values = painted.values.clone();
        known.painted = Some(painted);
        map.paint(&mut values, latest, limits);
        Ok(map.mask(&values).unwrap_or_else(MaskImage::empty))
    }

    fn edges(&self, known: &mut Known) -> Result<Arc<EdgeMap>, ServiceError> {
        if let Some(edges) = &known.edges
            && Arc::ptr_eq(&edges.photo, &self.photo)
            && edges.lens == self.lens
            && edges.repairs == self.repairs
        {
            return Ok(Arc::clone(&edges.map));
        }
        *known = Known::default();
        let map = Arc::new(self.photo.edge_map(&self.lens, &self.repairs)?);
        known.edges = Some(Edges {
            photo: Arc::clone(&self.photo),
            lens: self.lens.clone(),
            repairs: self.repairs.clone(),
            map: Arc::clone(&map),
        });
        Ok(map)
    }
}

impl EdgeArea {
    /// Replace outdated areas of the same strokes, and with `is_shown` also of those that the user
    /// continued since then. Returns whether there were any.
    fn put_into(&self, graph: &mut EditGraph, all: &mut EdgeBrushes, is_shown: bool) -> bool {
        // Otherwise, the photo has other edges.
        if graph.lens != self.lens || graph.repairs != self.repairs {
            return false;
        }
        self.put_into_layers(&mut graph.layers, all, is_shown)
    }

    fn put_into_layers(&self, layers: &mut [Layer], all: &mut EdgeBrushes, is_shown: bool) -> bool {
        let mut is_changed = false;
        for layer in layers {
            let components = layer.mask.iter_mut().flat_map(|mask| &mut mask.components);
            for component in components {
                let settings = EdgeSettings::of(&component.shape);
                let MaskShape::EdgeBrush { strokes, image, .. } = &mut component.shape else {
                    continue;
                };
                if !all.is_outdated(image) {
                    continue;
                }
                if *strokes == self.strokes && settings == Some(self.settings) {
                    *image = Arc::clone(&self.image);
                    is_changed = true;
                } else if is_shown && self.is_earlier(strokes) {
                    *image = Arc::new(MaskImage::clone(&self.image));
                    all.outdated.push(Arc::clone(image));
                    is_changed = true;
                }
            }
            if let LayerType::Group { layers } = &mut layer.layer_type {
                is_changed |= self.put_into_layers(layers, all, is_shown);
            }
        }
        is_changed
    }

    /// Whether the user painted `strokes` by continuing these.
    fn is_earlier(&self, strokes: &[BrushStroke]) -> bool {
        let Some((last, finished)) = self.strokes.split_last() else {
            return false;
        };
        strokes.starts_with(finished)
            && strokes
                .get(finished.len())
                .is_some_and(|stroke| stroke.points.starts_with(&last.points))
    }

    pub(crate) fn into_shape(self) -> MaskShape {
        MaskShape::EdgeBrush {
            strokes: self.strokes,
            edge_strength: self.settings.strength,
            softness: self.settings.softness,
            image: self.image,
        }
    }
}

impl ImageSession {
    /// Remember that the area of a mask component does not fit any more. Does nothing for other
    /// shapes.
    pub(crate) fn edge_strokes_changed(&mut self, layer: LayerId, index: usize) {
        let component = self.graph.layer_mut(layer);
        let component = component.and_then(|layer| layer.mask.as_mut());
        let component = component.and_then(|mask| mask.components.get_mut(index));
        let Some(MaskShape::EdgeBrush { strokes, image, .. }) = component.map(|c| &mut c.shape)
        else {
            return;
        };
        if strokes.is_empty() {
            *image = Arc::new(MaskImage::empty());
        } else if !self.edge_brushes.is_outdated(image) {
            // Earlier steps keep the one that they have.
            *image = Arc::new(MaskImage::clone(image));
            self.edge_brushes.outdated.push(Arc::clone(image));
        }
    }

    /// Whether strokes have no area yet, also in steps of the history. Wait for it before saving, because
    /// that would search for it at once.
    pub fn needs_edge_search(&self) -> bool {
        self.outdated_strokes().is_some()
    }

    /// What the user sees comes first.
    fn outdated_strokes(&self) -> Option<(&EditGraph, &MaskShape)> {
        if self.edge_brushes.outdated.is_empty() {
            return None;
        }
        let steps = self.history().log().iter().map(|entry| &entry.graph);
        let mut all = std::iter::once(&self.graph).chain(steps);
        all.find_map(|graph| Some((graph, self.edge_brushes.find(graph)?)))
    }

    /// Find the edges of the photo before the user paints, so that the first stroke does not wait for
    /// them. Only the first call returns something.
    pub fn edge_preparation(&mut self) -> Option<EdgeSearch> {
        if std::mem::replace(&mut self.edge_brushes.is_prepared, true) {
            return None;
        }
        let (photo, known) = (Arc::clone(&self.photo), self.edge_brushes.known.clone());
        EdgeSearch::new(photo, &EdgeSettings::default().shape(), &self.graph, known)
    }

    /// Prepare to find the area of strokes that changed. `None` if all areas fit.
    pub fn edge_search(&self) -> Option<EdgeSearch> {
        let (graph, shape) = self.outdated_strokes()?;
        let (photo, known) = (Arc::clone(&self.photo), self.edge_brushes.known.clone());
        let mut search = EdgeSearch::new(photo, shape, graph, known)?;
        search.is_shown = std::ptr::eq(graph, &self.graph);
        Some(search)
    }

    /// Use the area that was found, wherever these strokes wait for it. If the user painted more
    /// since then, it is shown until the next one is found. Returns whether the shown edits
    /// changed.
    pub fn use_edge_area(&mut self, found: EdgeArea) -> bool {
        if self.edge_brushes.outdated.is_empty() {
            return false;
        }
        for graph in self.history.graphs_mut() {
            // Otherwise, the current step would differ from the shown edits.
            found.put_into(graph, &mut self.edge_brushes, found.is_shown);
        }
        let is_changed = found.put_into(&mut self.graph, &mut self.edge_brushes, found.is_shown);
        // Every result replaces some while the user goes on painting.
        let outdated = &mut self.edge_brushes.outdated;
        outdated.retain(|image| Arc::strong_count(image) > 1);
        if !self.needs_edge_search() {
            self.edge_brushes.outdated.clear();
        }
        is_changed
    }

    /// Go on without the areas, because they cannot be found.
    pub fn skip_edge_search(&mut self) {
        self.edge_brushes.outdated.clear();
    }

    /// Whether the shown edits got areas since the last call without [`Self::use_edge_area`], for example
    /// while saving. What was drawn before is outdated then.
    pub fn take_found_at_once(&mut self) -> bool {
        std::mem::take(&mut self.edge_brushes.found_at_once)
    }

    /// Find all areas that are still missing now.
    pub(crate) fn finish_edge_search(&mut self) {
        while let Some(search) = self.edge_search() {
            match search.run() {
                Ok(area) => {
                    let is_changed = self.use_edge_area(area);
                    self.edge_brushes.found_at_once |= is_changed;
                }
                Err(e) => {
                    warn!(error = %e, "Cannot find the edges for a brush");
                    self.skip_edge_search();
                }
            }
        }
    }
}

fn is_edge_brush(shape: &MaskShape) -> bool {
    matches!(shape, MaskShape::EdgeBrush { .. })
}

/// Start a stroke that stops at edges. Returns the mask component that it belongs to, where
/// [`extend_brush_stroke`](crate::extend_brush_stroke) continues it.
///
/// Strokes add to what the mask selects, or remove from it if they erase. `edited` is preferred
/// if that works there. Otherwise, a component is added, because one cannot change what the
/// components before or after it select.
pub fn start_edge_stroke(
    session: &mut ImageSession,
    layer: LayerId,
    edited: usize,
    mut stroke: BrushStroke,
    settings: EdgeSettings,
) -> Result<usize, ServiceError> {
    let current = session
        .graph()
        .layer(layer)
        .ok_or(ServiceError::LayerNotFound(layer))?;
    let components = current.mask.as_ref().map_or(&[][..], |m| &m.components);
    let last = components.len().saturating_sub(1);
    let place = place_for(components, edited, stroke.erase, &|component| {
        is_edge_brush(&component.shape)
    });
    let index = match place {
        Place::Existing(index) => index,
        Place::Removing(index) => {
            if components[index].combine != MaskCombine::Subtract {
                set_mask_component_combine(session, layer, index, MaskCombine::Subtract)?;
            }
            stroke.erase = false;
            index
        }
        Place::New(combine) => {
            let index = if components.is_empty() { 0 } else { last + 1 };
            if combine == MaskCombine::Subtract {
                stroke.erase = false;
            }
            add_mask_component(session, layer, combine, settings.shape())?;
            index
        }
    };
    add_brush_stroke(session, layer, index, stroke)?;
    Ok(index)
}

/// Where a stroke belongs in a mask, so that it changes what the whole mask selects.
#[derive(Debug, PartialEq)]
pub(crate) enum Place {
    /// The stroke adds or erases inside of this component.
    Existing(usize),
    /// The component is subtracted from those before, so that the stroke adds to what is removed.
    Removing(usize),
    New(MaskCombine),
}

/// `fits` says whether a component can have the stroke, apart from how it is combined.
pub(crate) fn place_for(
    components: &[MaskComponent],
    edited: usize,
    erase: bool,
    fits: &impl Fn(&MaskComponent) -> bool,
) -> Place {
    let fits = |index: usize| components.get(index).is_some_and(fits);
    let Some(last) = components.len().checked_sub(1) else {
        // Nothing is selected, so there is nothing to remove either.
        return Place::New(MaskCombine::Add);
    };
    let combine = |index: usize| components[index].combine;
    if fits(edited) && combine(edited) == MaskCombine::Intersect {
        return Place::Existing(edited);
    }
    if erase {
        let is_unused = components[last]
            .shape
            .strokes()
            .is_some_and(<[_]>::is_empty);
        if last == 0 && fits(0) && combine(0) == MaskCombine::Add {
            Place::Existing(0)
        } else if fits(last) && (combine(last) == MaskCombine::Subtract || is_unused) {
            Place::Removing(last)
        } else {
            Place::New(MaskCombine::Subtract)
        }
    } else {
        let adds = |index: &usize| {
            let mut after = components[*index..].iter();
            fits(*index) && after.all(|c| c.combine == MaskCombine::Add)
        };
        let existing = [edited, last].into_iter().find(adds);
        existing.map_or(Place::New(MaskCombine::Add), Place::Existing)
    }
}

/// Change how the strokes of a finished component end at edges. Their area is searched for again.
pub fn set_edge_settings(
    session: &mut ImageSession,
    layer: LayerId,
    index: usize,
    settings: EdgeSettings,
) -> Result<(), ServiceError> {
    let mask: Option<&mut Mask> = session
        .graph_mut()
        .layer_mut(layer)
        .ok_or(ServiceError::LayerNotFound(layer))?
        .mask
        .as_mut();
    let component = mask.and_then(|mask| mask.components.get_mut(index));
    let component = component.ok_or(ServiceError::MaskIndexOutOfBounds(index))?;
    let MaskShape::EdgeBrush {
        edge_strength,
        softness,
        ..
    } = &mut component.shape
    else {
        return Err(ServiceError::NotABrush(index));
    };
    *edge_strength = settings.strength.clamp(0.0, 1.0);
    *softness = settings.softness.clamp(0.0, 1.0);
    session.edge_strokes_changed(layer, index);
    Ok(())
}

#[cfg(test)]
mod tests;
