//! Brush strokes that only select similar colors (ADR-069).
//!
//! Each stroke takes the color of the unedited photo where it starts. Strokes on similar colors share
//! a mask component. One on another color gets its own, because a component selects all of its colors
//! below all of its strokes.

use lumenark_core::{BrushStroke, LayerId, MaskCombine, MaskComponent, MaskShape};
use lumenark_image::color_similarity;

use crate::develop::edge_brush::{Place, place_for};
use crate::develop::layers::{add_brush_stroke, add_mask_component, set_mask_component_combine};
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
/// `edited` is preferred if that works there.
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
    let place = place_for(components, edited, stroke.erase, &|component| {
        fits(component, color, stroke.erase)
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
            if combine == MaskCombine::Subtract {
                stroke.erase = false;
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

/// Whether a stroke that starts on `color` can belong to this component.
fn fits(component: &MaskComponent, color: [f32; 3], erase: bool) -> bool {
    let MaskShape::ColorBrush {
        strokes,
        colors,
        tolerance,
        smoothness,
    } = &component.shape
    else {
        return false;
    };
    let is_similar =
        |known: &[[f32; 3]]| color_similarity(known, *tolerance, *smoothness, color) > 0.0;
    if component.combine == MaskCombine::Intersect || strokes.is_empty() {
        true
    } else if erase && component.combine == MaskCombine::Add {
        // This erases all colors of the component.
        colors.iter().all(|known| is_similar(&[*known]))
    } else {
        is_unused(strokes) || is_similar(colors)
    }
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
