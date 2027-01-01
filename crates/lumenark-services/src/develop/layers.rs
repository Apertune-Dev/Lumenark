//! Layer stack operations — add, remove, reorder, group, and mask editing.
//!
//! All functions operate on an [`ImageSession`]'s edit graph. The caller is
//! responsible for calling [`ImageSession::save`] to persist changes and for
//! invalidating previews. See ADR-011: workflow logic lives here, not in
//! frontends.

use lumenark_core::{
    Adjustments, BlendMode, BrushStroke, ColorTag, Layer, LayerId, LayerType, Mask, MaskCombine,
    MaskComponent, MaskShape,
};

use crate::develop::pen_pressure::PenFactors;
use crate::develop::session::ImageSession;
use crate::error::ServiceError;

// ─── Layer CRUD ────────────────────────────────────────────────────────

/// Add a new layer to the top of the stack. Returns the new layer's ID.
pub fn add_layer(session: &mut ImageSession, layer: Layer) -> LayerId {
    let id = layer.id;
    session.graph_mut().add_layer(layer);
    id
}

/// Remove a layer or group by ID. The background (base) is not a layer and
/// cannot be removed through this function.
pub fn remove_layer(session: &mut ImageSession, id: LayerId) -> Result<Layer, ServiceError> {
    let (layers, index) = find_list(session, id)?;
    Ok(layers.remove(index))
}

/// Move a layer to a new position in its group, or in the stack if it is in
/// none. Index 0 is the bottom. Does nothing if there is no such position.
pub fn reorder_layer(
    session: &mut ImageSession,
    id: LayerId,
    new_index: usize,
) -> Result<(), ServiceError> {
    let (layers, old_index) = find_list(session, id)?;
    if new_index < layers.len() {
        let layer = layers.remove(old_index);
        layers.insert(new_index, layer);
    }
    Ok(())
}

/// Move a layer to where another one is, which can be in another group.
///
/// In the same group, it takes the position of `target`. From elsewhere, it is
/// inserted directly above `target`, or into it if `target` is an empty group.
/// A group cannot be moved into itself; that does nothing.
pub fn move_layer_to(
    session: &mut ImageSession,
    id: LayerId,
    target: LayerId,
) -> Result<(), ServiceError> {
    let (layers, _) = find_list(session, id)?;
    if let Some(index) = layers.iter().position(|layer| layer.id == target) {
        let is_empty_group = matches!(
            &layers[index].layer_type,
            LayerType::Group { layers } if layers.is_empty()
        );
        if !is_empty_group {
            return reorder_layer(session, id, index);
        }
    }
    find_layer_mut(session, target)?;

    let graph = session.graph_mut();
    // Without this, the group would remove its own target.
    let is_inside_itself = graph.outermost(&[id, target]) == [id];
    if is_inside_itself {
        return Ok(());
    }
    let layer = remove_layer(session, id)?;
    let (layers, index) = find_list(session, target)?;
    match &mut layers[index].layer_type {
        LayerType::Group { layers } if layers.is_empty() => layers.push(layer),
        _ => layers.insert(index + 1, layer),
    }
    Ok(())
}

/// Rename a layer.
pub fn rename_layer(
    session: &mut ImageSession,
    id: LayerId,
    name: &str,
) -> Result<(), ServiceError> {
    let layer = find_layer_mut(session, id)?;
    layer.name = name.to_string();
    Ok(())
}

/// Duplicate a layer or group, inserting the copy directly above the original.
/// Returns the new layer's ID.
pub fn duplicate_layer(session: &mut ImageSession, id: LayerId) -> Result<LayerId, ServiceError> {
    let (layers, index) = find_list(session, id)?;
    let mut copy = layers[index].clone();
    copy.renew_ids();
    copy.name = format!("{} copy", copy.name);
    let copy_id = copy.id;
    layers.insert(index + 1, copy);
    Ok(copy_id)
}

// ─── Layer properties ──────────────────────────────────────────────────

/// Set whether a layer is visible in the render.
pub fn set_layer_enabled(
    session: &mut ImageSession,
    id: LayerId,
    enabled: bool,
) -> Result<(), ServiceError> {
    let layer = find_layer_mut(session, id)?;
    layer.enabled = enabled;
    Ok(())
}

/// Set layer opacity. Clamped to 0.0–1.0.
pub fn set_layer_opacity(
    session: &mut ImageSession,
    id: LayerId,
    opacity: f32,
) -> Result<(), ServiceError> {
    let layer = find_layer_mut(session, id)?;
    layer.opacity = opacity.clamp(0.0, 1.0);
    Ok(())
}

/// Set the blend mode of a layer.
pub fn set_layer_blend_mode(
    session: &mut ImageSession,
    id: LayerId,
    mode: BlendMode,
) -> Result<(), ServiceError> {
    let layer = find_layer_mut(session, id)?;
    layer.blend_mode = mode;
    Ok(())
}

/// Set the color tag of a layer. `None` clears the tag.
pub fn set_layer_color_tag(
    session: &mut ImageSession,
    id: LayerId,
    tag: Option<ColorTag>,
) -> Result<(), ServiceError> {
    let layer = find_layer_mut(session, id)?;
    layer.color_tag = tag;
    Ok(())
}

/// Set the adjustments of a layer. Fails for groups.
pub fn set_layer_adjustments(
    session: &mut ImageSession,
    id: LayerId,
    adjustments: Adjustments,
) -> Result<(), ServiceError> {
    let layer = find_layer_mut(session, id)?;
    match &mut layer.layer_type {
        LayerType::Adjustments(current) => {
            *current = adjustments;
            Ok(())
        }
        LayerType::Group { .. } | LayerType::Effect(_) => Err(ServiceError::LayerNotFound(id)),
    }
}

/// Change a setting of a layer with the effect of a plugin. `None` is the default of the plugin.
pub fn set_effect_value(
    session: &mut ImageSession,
    id: LayerId,
    parameter: &str,
    value: Option<f32>,
) -> Result<(), ServiceError> {
    let layer = find_layer_mut(session, id)?;
    let LayerType::Effect(effect) = &mut layer.layer_type else {
        return Err(ServiceError::LayerNotFound(id));
    };
    match value {
        Some(value) => effect.values.insert(parameter.to_string(), value),
        None => effect.values.remove(parameter),
    };
    Ok(())
}

// ─── Group operations ──────────────────────────────────────────────────

/// Move the given layers into a new group, keeping their order. The group takes
/// the place of the topmost one. Layers can come from different groups. Returns
/// the group's ID.
pub fn group_layers(
    session: &mut ImageSession,
    ids: &[LayerId],
    name: &str,
) -> Result<LayerId, ServiceError> {
    let ids = session.graph().outermost(ids);
    let Some((&topmost, others)) = ids.split_last() else {
        return Err(ServiceError::NothingToGroup);
    };

    let mut children = Vec::with_capacity(ids.len());
    for &id in others {
        children.push(remove_layer(session, id)?);
    }
    let (layers, index) = find_list(session, topmost)?;
    children.push(layers.remove(index));
    let group = Layer::group(name, children);
    let group_id = group.id;
    layers.insert(index, group);
    Ok(group_id)
}

/// Dissolve a group, moving its children to the group's position. Returns the
/// IDs of the released children.
pub fn ungroup_layers(
    session: &mut ImageSession,
    group_id: LayerId,
) -> Result<Vec<LayerId>, ServiceError> {
    let (layers, index) = find_list(session, group_id)?;
    let LayerType::Group { layers: children } = &mut layers[index].layer_type else {
        return Err(ServiceError::NotAGroup(group_id));
    };
    let children = std::mem::take(children);
    let ids = children.iter().map(|child| child.id).collect();
    layers.splice(index..=index, children);
    Ok(ids)
}

// ─── Mask operations ───────────────────────────────────────────────────

/// Add a mask component to a layer. Creates the mask if the layer has none.
pub fn add_mask_component(
    session: &mut ImageSession,
    layer_id: LayerId,
    combine: MaskCombine,
    shape: MaskShape,
) -> Result<(), ServiceError> {
    let layer = find_layer_mut(session, layer_id)?;
    let mask = layer.mask.get_or_insert_with(|| Mask::new(Vec::new()));
    mask.components.push(MaskComponent { combine, shape });
    Ok(())
}

/// Use the mask of one layer for another one. If that has a mask already, they are exchanged.
/// Returns whether that was the case.
pub fn move_mask(
    session: &mut ImageSession,
    from: LayerId,
    to: LayerId,
) -> Result<bool, ServiceError> {
    // Nothing must be lost if one of them does not exist.
    let other = find_layer_mut(session, to)?.mask.clone();
    let has_other = other.is_some();
    let mask = std::mem::replace(&mut find_layer_mut(session, from)?.mask, other);
    find_layer_mut(session, to)?.mask = mask;
    Ok(has_other)
}

/// Remove a mask component by index from a layer's mask.
pub fn remove_mask_component(
    session: &mut ImageSession,
    layer_id: LayerId,
    index: usize,
) -> Result<(), ServiceError> {
    let layer = find_layer_mut(session, layer_id)?;
    let mask = layer
        .mask
        .as_mut()
        .ok_or(ServiceError::MaskIndexOutOfBounds(index))?;
    if index >= mask.components.len() {
        return Err(ServiceError::MaskIndexOutOfBounds(index));
    }
    mask.components.remove(index);
    // If all components are gone, remove the mask entirely.
    if mask.components.is_empty() {
        layer.mask = None;
    }
    Ok(())
}

/// Set the combine mode of a mask component.
pub fn set_mask_component_combine(
    session: &mut ImageSession,
    layer_id: LayerId,
    index: usize,
    combine: MaskCombine,
) -> Result<(), ServiceError> {
    find_component_mut(session, layer_id, index)?.combine = combine;
    Ok(())
}

/// Replace the shape of a mask component, for example to move a gradient.
pub fn set_mask_component_shape(
    session: &mut ImageSession,
    layer_id: LayerId,
    index: usize,
    shape: MaskShape,
) -> Result<(), ServiceError> {
    find_component_mut(session, layer_id, index)?.shape = shape;
    Ok(())
}

/// Set the feather (edge softness) of a layer's mask. Clamped to 0.0–1.0.
pub fn set_mask_feather(
    session: &mut ImageSession,
    layer_id: LayerId,
    feather: f32,
) -> Result<(), ServiceError> {
    let layer = find_layer_mut(session, layer_id)?;
    let mask = layer
        .mask
        .as_mut()
        .ok_or(ServiceError::MaskIndexOutOfBounds(0))?;
    mask.feather = feather.clamp(0.0, 1.0);
    Ok(())
}

/// Set how much noise the ranges of a layer's mask ignore. Clamped to 0.0–1.0.
pub fn set_mask_edge_smoothness(
    session: &mut ImageSession,
    layer_id: LayerId,
    edge_smoothness: f32,
) -> Result<(), ServiceError> {
    let layer = find_layer_mut(session, layer_id)?;
    let mask = layer
        .mask
        .as_mut()
        .ok_or(ServiceError::MaskIndexOutOfBounds(0))?;
    mask.edge_smoothness = edge_smoothness.clamp(0.0, 1.0);
    Ok(())
}

/// Set the density (overall strength) of a layer's mask. Clamped to 0.0–1.0.
pub fn set_mask_density(
    session: &mut ImageSession,
    layer_id: LayerId,
    density: f32,
) -> Result<(), ServiceError> {
    let layer = find_layer_mut(session, layer_id)?;
    let mask = layer
        .mask
        .as_mut()
        .ok_or(ServiceError::MaskIndexOutOfBounds(0))?;
    mask.density = density.clamp(0.0, 1.0);
    Ok(())
}

/// Set whether a layer's mask is inverted.
pub fn set_mask_inverted(
    session: &mut ImageSession,
    layer_id: LayerId,
    inverted: bool,
) -> Result<(), ServiceError> {
    let layer = find_layer_mut(session, layer_id)?;
    let mask = layer
        .mask
        .as_mut()
        .ok_or(ServiceError::MaskIndexOutOfBounds(0))?;
    mask.inverted = inverted;
    Ok(())
}

/// Add a stroke to a brush mask component. It affects the image at once and can
/// be continued with [`extend_brush_stroke`].
pub fn add_brush_stroke(
    session: &mut ImageSession,
    layer_id: LayerId,
    index: usize,
    stroke: BrushStroke,
) -> Result<(), ServiceError> {
    find_strokes_mut(session, layer_id, index)?.push(stroke);
    session.edge_strokes_changed(layer_id, index);
    Ok(())
}

/// Continue the latest stroke of a brush mask component to `point`.
///
/// Points that are too close to the previous one to make a visible difference
/// are left out, because every point costs rendering time. Returns whether the
/// point was added.
///
/// `factors` come from the pressure of a pen. They only matter if the stroke started with them.
pub fn extend_brush_stroke(
    session: &mut ImageSession,
    layer_id: LayerId,
    index: usize,
    point: [f32; 2],
    factors: PenFactors,
) -> Result<bool, ServiceError> {
    /// Smallest distance between points, as a fraction of the image width.
    const MIN_DISTANCE: f32 = 0.002;
    /// The same, as a fraction of the brush radius.
    const MIN_DISTANCE_IN_RADII: f32 = 0.1;
    /// Largest change by pressure from point to point. A point covers everything around it, so
    /// larger ones would be visible as steps.
    const MAX_PRESSURE_CHANGE: f32 = 1.0 / 32.0;
    /// Smallest change by pressure that is kept without moving.
    const MIN_PRESSURE_CHANGE: f32 = 0.05;

    let [width, height] = session.photo_size().map(|side| side as f32);
    let strokes = find_strokes_mut(session, layer_id, index)?;
    let Some(stroke) = strokes.last_mut() else {
        return Ok(false);
    };
    // Missing pressure stays as it was, for example when the pen is lifted.
    let next = |values: &[f32], factor: Option<f32>| {
        let last = *values.last()?;
        Some((last, factor.unwrap_or(last)))
    };
    let size = next(&stroke.sizes, factors.size);
    let strength = next(&stroke.strengths, factors.strength);
    if let Some(last) = stroke.points.last() {
        let across = point[0] - last[0];
        let down = (point[1] - last[1]) * height / width;
        let radius = stroke.radius * size.map_or(1.0, |(last, _)| last);
        let needed = MIN_DISTANCE.max(radius * MIN_DISTANCE_IN_RADII);
        let change = [size, strength]
            .into_iter()
            .flatten()
            .map(|(last, new)| (new - last).abs())
            .fold(0.0, f32::max);
        let is_moved = across.hypot(down) >= needed;
        if !is_moved && change < MIN_PRESSURE_CHANGE {
            return Ok(false);
        }
        if is_moved {
            let start = *last;
            let steps = (change / MAX_PRESSURE_CHANGE).ceil() as u8;
            for step in 1..steps {
                let part = f32::from(step) / f32::from(steps);
                let between = |(from, to): (f32, f32)| from + (to - from) * part;
                let place = [0, 1].map(|axis| between((start[axis], point[axis])));
                stroke.points.push(place);
                stroke.sizes.extend(size.map(between));
                stroke.strengths.extend(strength.map(between));
            }
        }
    }
    stroke.points.push(point);
    stroke.sizes.extend(size.map(|(_, new)| new));
    stroke.strengths.extend(strength.map(|(_, new)| new));
    session.edge_strokes_changed(layer_id, index);
    Ok(true)
}

/// Remove all strokes from a brush mask component.
pub fn clear_brush_strokes(
    session: &mut ImageSession,
    layer_id: LayerId,
    index: usize,
) -> Result<(), ServiceError> {
    find_strokes_mut(session, layer_id, index)?.clear();
    if let MaskShape::ColorBrush { colors, .. } =
        &mut find_component_mut(session, layer_id, index)?.shape
    {
        // They belong to the strokes.
        colors.clear();
    }
    session.edge_strokes_changed(layer_id, index);
    Ok(())
}

// ─── Internal helpers ──────────────────────────────────────────────────

/// The group content or stack that contains a layer, and the layer's index.
fn find_list(
    session: &mut ImageSession,
    id: LayerId,
) -> Result<(&mut Vec<Layer>, usize), ServiceError> {
    session
        .graph_mut()
        .list_with(id)
        .ok_or(ServiceError::LayerNotFound(id))
}

fn find_layer_mut(session: &mut ImageSession, id: LayerId) -> Result<&mut Layer, ServiceError> {
    session
        .graph_mut()
        .layer_mut(id)
        .ok_or(ServiceError::LayerNotFound(id))
}

fn find_component_mut(
    session: &mut ImageSession,
    layer_id: LayerId,
    index: usize,
) -> Result<&mut MaskComponent, ServiceError> {
    find_layer_mut(session, layer_id)?
        .mask
        .as_mut()
        .and_then(|mask| mask.components.get_mut(index))
        .ok_or(ServiceError::MaskIndexOutOfBounds(index))
}

fn find_strokes_mut(
    session: &mut ImageSession,
    layer_id: LayerId,
    index: usize,
) -> Result<&mut Vec<BrushStroke>, ServiceError> {
    match &mut find_component_mut(session, layer_id, index)?.shape {
        MaskShape::Brush { strokes }
        | MaskShape::EdgeBrush { strokes, .. }
        | MaskShape::ColorBrush { strokes, .. } => Ok(strokes),
        _ => Err(ServiceError::NotABrush(index)),
    }
}

#[cfg(test)]
mod tests;
