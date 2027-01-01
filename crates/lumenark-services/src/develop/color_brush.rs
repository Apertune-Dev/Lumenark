//! Brush strokes that only select similar colors (ADR-069).
//!
//! Each stroke takes the color of the unedited photo where it starts. Strokes on similar colors share
//! a mask component. One on another color gets its own, because a component selects all of its colors
//! below all of its strokes.

use lumenark_core::{BrushStroke, LayerId, MaskCombine, MaskComponent, MaskShape};
use lumenark_image::color_similarity;

use crate::develop::edge_brush::Place;
use crate::develop::layers::{
    add_brush_stroke, add_mask_component, set_mask_component_combine, set_mask_component_shape,
};
use crate::develop::session::ImageSession;
use crate::error::ServiceError;

/// Which colors count as similar, as in a color range.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SimilaritySettings {
    pub tolerance: f32,
    pub smoothness: f32,
}

impl Default for SimilaritySettings {
    fn default() -> Self {
        Self {
            tolerance: 0.2,
            smoothness: 0.2,
        }
    }
}

impl SimilaritySettings {
    /// The settings of a shape, if it is painted with this brush.
    pub fn of(shape: &MaskShape) -> Option<Self> {
        match shape {
            MaskShape::ColorBrush {
                tolerance,
                smoothness,
                ..
            } => Some(Self {
                tolerance: *tolerance,
                smoothness: *smoothness,
            }),
            _ => None,
        }
    }

    /// For a new component that removes from others. A high tolerance to select more must not remove
    /// all of that again.
    fn for_removing(self) -> Self {
        let most = Self::default();
        Self {
            tolerance: self.tolerance.min(most.tolerance),
            smoothness: self.smoothness.min(most.smoothness),
        }
    }

    /// A shape that nothing is painted on yet.
    pub fn shape(self) -> MaskShape {
        MaskShape::ColorBrush {
            strokes: Vec::new(),
            colors: Vec::new(),
            tolerance: self.tolerance,
            smoothness: self.smoothness,
        }
    }
}

/// Start a stroke that selects what is similar to the color below its start. Returns the mask component
/// that it belongs to, where [`extend_brush_stroke`](crate::extend_brush_stroke) continues it.
///
/// As with the edge-aware brush, strokes add to what the whole mask selects, or remove from it, and
/// `edited` is preferred if that works there. Strokes in a component that intersects with others stay
/// there, because no other one could select more.
pub fn start_color_stroke(
    session: &mut ImageSession,
    layer: LayerId,
    edited: usize,
    mut stroke: BrushStroke,
    settings: SimilaritySettings,
) -> Result<usize, ServiceError> {
    let start = stroke.points.first().copied().unwrap_or_default();
    // Strokes can start beside the photo.
    let color = session.range_color_at(start.map(|value| value.clamp(0.0, 1.0)))?;
    let current = session
        .graph()
        .layer(layer)
        .ok_or(ServiceError::LayerNotFound(layer))?;
    let components = current.mask.as_ref().map_or(&[][..], |m| &m.components);
    let count = components.len();
    let place = place_for(components, edited, color, stroke.erase);
    let index = match place {
        Place::Existing(index) => index,
        Place::Removing(index) => {
            if components[index].combine != MaskCombine::Subtract {
                set_mask_component_combine(session, layer, index, MaskCombine::Subtract)?;
                // It has no strokes yet.
                let shape = settings.for_removing().shape();
                set_mask_component_shape(session, layer, index, shape)?;
            }
            stroke.erase = false;
            index
        }
        Place::New(combine) => {
            let mut settings = settings;
            if combine == MaskCombine::Subtract {
                stroke.erase = false;
                settings = settings.for_removing();
            }
            add_mask_component(session, layer, combine, settings.shape())?;
            count
        }
    };
    if !stroke.erase {
        add_color(session, layer, index, color);
    }
    add_brush_stroke(session, layer, index, stroke)?;
    Ok(index)
}

fn place_for(components: &[MaskComponent], edited: usize, color: [f32; 3], erase: bool) -> Place {
    let Some(last) = components.len().checked_sub(1) else {
        // Nothing is selected, so there is nothing to remove either.
        return Place::New(MaskCombine::Add);
    };
    let is_intersecting = components.get(edited).is_some_and(|c| {
        c.combine == MaskCombine::Intersect && SimilaritySettings::of(&c.shape).is_some()
    });
    if is_intersecting && (!erase || has_only(&components[edited], color)) {
        return Place::Existing(edited);
    }
    if erase {
        if let Some(index) = only_one_with(components, color) {
            return Place::Existing(index);
        }
        let is_empty = |c: &MaskComponent| c.shape.strokes().is_some_and(<[_]>::is_empty);
        if SimilaritySettings::of(&components[last].shape).is_some() && is_empty(&components[last])
        {
            // It was added when the user chose the brush.
            return Place::Removing(last);
        }
    }
    // The order of components at the end that are combined in the same way does not matter.
    let combine = if erase {
        MaskCombine::Subtract
    } else {
        MaskCombine::Add
    };
    let others = components.iter().rposition(|c| c.combine != combine);
    let usable = others.map_or(0, |index| index + 1)..components.len();
    let edited = Some(edited).filter(|index| usable.contains(index));
    let mut candidates = edited.into_iter().chain(usable.rev());
    match candidates.find(|index| fits(&components[*index], color)) {
        Some(index) if erase => Place::Removing(index),
        Some(index) => Place::Existing(index),
        None => Place::New(combine),
    }
}

/// The component that alone selects `color`, if the whole mask was painted with this brush. Erasing
/// inside of it removes the color from the mask, and later strokes can still paint it again there.
fn only_one_with(components: &[MaskComponent], color: [f32; 3]) -> Option<usize> {
    let mut found = None;
    for (index, component) in components.iter().enumerate() {
        let settings = SimilaritySettings::of(&component.shape)?;
        let MaskShape::ColorBrush { colors, .. } = &component.shape else {
            return None;
        };
        if component.combine != MaskCombine::Add {
            return None;
        }
        let similar = color_similarity(colors, settings.tolerance, settings.smoothness, color);
        let is_only_unused = components.len() == 1 && colors.is_empty();
        if similar > 0.0 || is_only_unused {
            if found.is_some() || !has_only(component, color) {
                return None;
            }
            found = Some(index);
        }
    }
    found
}

/// Whether a component can take a stroke that starts on `color`, and hardly change what its other
/// strokes select.
fn fits(component: &MaskComponent, color: [f32; 3]) -> bool {
    /// Less similar colors get a component of their own.
    const LEAST: f32 = 0.5;

    match &component.shape {
        MaskShape::ColorBrush {
            strokes,
            colors,
            tolerance,
            smoothness,
        } => {
            is_unused(strokes) || color_similarity(colors, *tolerance, *smoothness, color) >= LEAST
        }
        _ => false,
    }
}

/// Whether all colors of a component are like `color`. Then erasing inside of it takes back exactly what
/// the same stroke would paint there, with the tolerance that the user chose.
fn has_only(component: &MaskComponent, color: [f32; 3]) -> bool {
    let MaskShape::ColorBrush { colors, .. } = &component.shape else {
        return false;
    };
    // Not with its own settings. If the user raised the tolerance to select a grey wall with a red
    // jacket, a stroke that starts on the wall must keep the jacket.
    let usual = SimilaritySettings::default();
    colors
        .iter()
        .all(|known| color_similarity(&[*known], usual.tolerance, usual.smoothness, color) >= 1.0)
}

/// Whether the strokes select nothing.
fn is_unused(strokes: &[BrushStroke]) -> bool {
    strokes.iter().all(|stroke| stroke.erase)
}

/// Let a component select a color, if it does not do so completely yet.
fn add_color(session: &mut ImageSession, layer: LayerId, index: usize, color: [f32; 3]) {
    let mask = session.graph_mut().layer_mut(layer);
    let mask = mask.and_then(|layer| layer.mask.as_mut());
    let component = mask.and_then(|mask| mask.components.get_mut(index));
    if let Some(MaskShape::ColorBrush {
        strokes,
        colors,
        tolerance,
        smoothness,
    }) = component.map(|component| &mut component.shape)
    {
        if is_unused(strokes) {
            colors.clear();
        }
        if color_similarity(colors, *tolerance, *smoothness, color) < 1.0 {
            colors.push(color);
        }
    }
}

#[cfg(test)]
mod tests;
