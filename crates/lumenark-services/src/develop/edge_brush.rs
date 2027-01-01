//! Brush strokes that stop at edges in the photo (ADR-068).
//!
//! Strokes and settings change at once, and the area that they select follows a moment later,
//! because finding it is slow: [`ImageSession::edge_search`] can run on another thread while the user
//! goes on painting. Steps of the history and saved edits always have the finished area.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use lumenark_core::{
    BrushStroke, EditGraph, LayerId, LensCorrection, Mask, MaskCombine, MaskComponent, MaskImage,
    MaskShape, Repair,
};
use lumenark_image::{EdgeLimits, EdgeMap, Photo};
use tracing::warn;

use crate::develop::layers::{add_brush_stroke, add_mask_component, set_mask_component_combine};
use crate::develop::session::ImageSession;
use crate::error::ServiceError;

/// Gives every change another number, also in other sessions.
static NEXT: AtomicU64 = AtomicU64::new(0);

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

/// An area that does not fit to its strokes yet.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Target {
    layer: LayerId,
    index: usize,
    /// Changes with every change of the strokes and the settings.
    number: u64,
}

/// The part of a session for these brushes.
#[derive(Default)]
pub(crate) struct EdgeBrushes {
    known: KnownEdges,
    outdated: Option<Target>,
    is_prepared: bool,
}

/// Finds the area of strokes, which can run on another thread.
pub struct EdgeSearch {
    photo: Arc<Photo>,
    lens: LensCorrection,
    repairs: Vec<Repair>,
    strokes: Vec<BrushStroke>,
    settings: EdgeSettings,
    known: KnownEdges,
    target: Option<Target>,
}

/// The area that an [`EdgeSearch`] found.
pub struct EdgeArea {
    strokes: Vec<BrushStroke>,
    settings: EdgeSettings,
    image: Arc<MaskImage>,
    target: Option<Target>,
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
            target: None,
        })
    }

    /// Find the area. This is slow for the first stroke in a photo, and takes a part of a second for
    /// others.
    pub fn run(self) -> Result<EdgeArea, ServiceError> {
        let image = self.find()?;
        Ok(EdgeArea {
            strokes: self.strokes,
            settings: self.settings,
            image: Arc::new(image),
            target: self.target,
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
        if !self.edge_shape(layer, index).is_some_and(is_edge_brush) {
            return;
        }
        let is_other = |target: Target| (target.layer, target.index) != (layer, index);
        if self.edge_brushes.outdated.is_some_and(is_other) {
            self.finish_edge_search();
        }
        let number = NEXT.fetch_add(1, Ordering::Relaxed);
        self.edge_brushes.outdated = Some(Target {
            layer,
            index,
            number,
        });
    }

    fn edge_shape(&self, layer: LayerId, index: usize) -> Option<&MaskShape> {
        let mask = self.graph.layer(layer)?.mask.as_ref()?;
        mask.components.get(index).map(|c| &c.shape)
    }

    /// Whether strokes have no area yet. Wait for it before ending a step of the history, because that
    /// would search for it at once.
    pub fn needs_edge_search(&self) -> bool {
        self.edge_brushes.outdated.is_some()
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
        let target = self.edge_brushes.outdated?;
        let shape = self.edge_shape(target.layer, target.index)?;
        let (photo, known) = (Arc::clone(&self.photo), self.edge_brushes.known.clone());
        let mut search = EdgeSearch::new(photo, shape, &self.graph, known)?;
        search.target = Some(target);
        Some(search)
    }

    /// Use the area that was found. If the strokes changed since then, it is still closer to them than
    /// the one before. Returns whether it belongs to this session.
    pub fn use_edge_area(&mut self, found: EdgeArea) -> bool {
        let (Some(wanted), Some(target)) = (self.edge_brushes.outdated, found.target) else {
            return false;
        };
        if (wanted.layer, wanted.index) != (target.layer, target.index) {
            return false;
        }
        let component = self.graph.layer_mut(target.layer);
        let component = component.and_then(|layer| layer.mask.as_mut());
        let component = component.and_then(|mask| mask.components.get_mut(target.index));
        let Some(MaskShape::EdgeBrush { strokes, image, .. }) = component.map(|c| &mut c.shape)
        else {
            self.edge_brushes.outdated = None;
            return false;
        };
        // Another photo can have a copy of this layer.
        let is_same = match (strokes.first(), found.strokes.first()) {
            (Some(a), Some(b)) => a.points.first() == b.points.first(),
            (None, None) => true,
            _ => false,
        };
        if is_same {
            *image = found.image;
        }
        if wanted == target {
            self.edge_brushes.outdated = None;
        }
        is_same
    }

    /// Go on without the area, because it cannot be found.
    pub fn skip_edge_search(&mut self) {
        self.edge_brushes.outdated = None;
    }

    /// Find the area now, if that is still missing.
    pub(crate) fn finish_edge_search(&mut self) {
        let Some(search) = self.edge_search() else {
            self.edge_brushes.outdated = None;
            return;
        };
        match search.run() {
            Ok(area) => {
                self.use_edge_area(area);
            }
            Err(e) => warn!(error = %e, "Cannot find the edges for a brush"),
        }
        self.edge_brushes.outdated = None;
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
    let place = place_for(components, edited, stroke.erase);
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

#[derive(Debug, PartialEq)]
enum Place {
    /// The stroke adds or erases inside of this component.
    Existing(usize),
    /// The component is subtracted from those before, so that the stroke adds to what is removed.
    Removing(usize),
    New(MaskCombine),
}

fn place_for(components: &[MaskComponent], edited: usize, erase: bool) -> Place {
    let is_edge = |index: usize| {
        components
            .get(index)
            .is_some_and(|c| is_edge_brush(&c.shape))
    };
    let Some(last) = components.len().checked_sub(1) else {
        // Nothing is selected, so there is nothing to remove either.
        return Place::New(MaskCombine::Add);
    };
    let combine = |index: usize| components[index].combine;
    if is_edge(edited) && combine(edited) == MaskCombine::Intersect {
        return Place::Existing(edited);
    }
    if erase {
        let is_unused = components[last]
            .shape
            .strokes()
            .is_some_and(<[_]>::is_empty);
        if last == 0 && is_edge(0) && combine(0) == MaskCombine::Add {
            Place::Existing(0)
        } else if is_edge(last) && (combine(last) == MaskCombine::Subtract || is_unused) {
            Place::Removing(last)
        } else {
            Place::New(MaskCombine::Subtract)
        }
    } else {
        let adds = |index: &usize| {
            let mut after = components[*index..].iter();
            is_edge(*index) && after.all(|c| c.combine == MaskCombine::Add)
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
