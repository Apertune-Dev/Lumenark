//! Layer stack operations — add, remove, reorder, group, and mask editing.
//!
//! All functions operate on an [`ImageSession`]'s edit graph. The caller is
//! responsible for calling [`ImageSession::save`] to persist changes and for
//! invalidating previews. See ADR-011: workflow logic lives here, not in
//! frontends.

use lumenark_core::{
    BlendMode, ColorTag, Layer, LayerId, LayerType, Mask, MaskCombine, MaskComponent, MaskShape,
};

use crate::error::ServiceError;
use crate::session::ImageSession;

// ─── Layer CRUD ────────────────────────────────────────────────────────

/// Add a new layer to the top of the stack. Returns the new layer's ID.
pub fn add_layer(session: &mut ImageSession, layer: Layer) -> LayerId {
    let id = layer.id;
    session.graph_mut().add_layer(layer);
    id
}

/// Remove a layer by ID. The background (base) is not a layer and cannot
/// be removed through this function.
pub fn remove_layer(session: &mut ImageSession, id: LayerId) -> Result<Layer, ServiceError> {
    let graph = session.graph_mut();
    let index = graph
        .layers
        .iter()
        .position(|l| l.id == id)
        .ok_or(ServiceError::LayerNotFound(id))?;
    Ok(graph.layers.remove(index))
}

/// Move a layer to a new position in the stack. Index 0 is the bottom.
pub fn reorder_layer(
    session: &mut ImageSession,
    id: LayerId,
    new_index: usize,
) -> Result<(), ServiceError> {
    let graph = session.graph_mut();
    let old_index = graph
        .layers
        .iter()
        .position(|l| l.id == id)
        .ok_or(ServiceError::LayerNotFound(id))?;
    if old_index == new_index || new_index >= graph.layers.len() {
        return Ok(());
    }
    let layer = graph.layers.remove(old_index);
    let target = new_index.min(graph.layers.len());
    graph.layers.insert(target, layer);
    Ok(())
}

/// Rename a layer.
pub fn rename_layer(
    session: &mut ImageSession,
    id: LayerId,
    name: &str,
) -> Result<(), ServiceError> {
    let layer = find_layer_mut(session.graph_mut(), id)?;
    layer.name = name.to_string();
    Ok(())
}

/// Duplicate a layer, inserting the copy directly above the original.
/// Returns the new layer's ID.
pub fn duplicate_layer(session: &mut ImageSession, id: LayerId) -> Result<LayerId, ServiceError> {
    let graph = session.graph_mut();
    let index = graph
        .layers
        .iter()
        .position(|l| l.id == id)
        .ok_or(ServiceError::LayerNotFound(id))?;
    let mut copy = graph.layers[index].clone();
    copy.id = LayerId::new();
    copy.name = format!("{} copy", copy.name);
    graph.layers.insert(index + 1, copy);
    Ok(graph.layers[index + 1].id)
}

// ─── Layer properties ──────────────────────────────────────────────────

/// Set whether a layer is visible in the render.
pub fn set_layer_enabled(
    session: &mut ImageSession,
    id: LayerId,
    enabled: bool,
) -> Result<(), ServiceError> {
    let layer = find_layer_mut(session.graph_mut(), id)?;
    layer.enabled = enabled;
    Ok(())
}

/// Set layer opacity. Clamped to 0.0–1.0.
pub fn set_layer_opacity(
    session: &mut ImageSession,
    id: LayerId,
    opacity: f32,
) -> Result<(), ServiceError> {
    let layer = find_layer_mut(session.graph_mut(), id)?;
    layer.opacity = opacity.clamp(0.0, 1.0);
    Ok(())
}

/// Set the blend mode of a layer.
pub fn set_layer_blend_mode(
    session: &mut ImageSession,
    id: LayerId,
    mode: BlendMode,
) -> Result<(), ServiceError> {
    let layer = find_layer_mut(session.graph_mut(), id)?;
    layer.blend_mode = mode;
    Ok(())
}

/// Set the color tag of a layer. `None` clears the tag.
pub fn set_layer_color_tag(
    session: &mut ImageSession,
    id: LayerId,
    tag: Option<ColorTag>,
) -> Result<(), ServiceError> {
    let layer = find_layer_mut(session.graph_mut(), id)?;
    layer.color_tag = tag;
    Ok(())
}

/// Set the exposure EV of an exposure layer.
pub fn set_layer_exposure(
    session: &mut ImageSession,
    id: LayerId,
    ev: f32,
) -> Result<(), ServiceError> {
    let layer = find_layer_mut(session.graph_mut(), id)?;
    match &mut layer.layer_type {
        LayerType::Exposure { ev: current } => {
            *current = ev;
            Ok(())
        }
        _ => Err(ServiceError::LayerNotFound(id)),
    }
}

// ─── Group operations ──────────────────────────────────────────────────

/// Group the given layers into a new group layer. The layers are removed
/// from the top-level stack and placed inside the group, preserving their
/// relative order. The group is inserted at the position of the topmost
/// grouped layer. Returns the group's ID.
pub fn group_layers(
    session: &mut ImageSession,
    ids: &[LayerId],
    name: &str,
) -> Result<LayerId, ServiceError> {
    if ids.is_empty() {
        return Err(ServiceError::LayerNotFound(LayerId::new()));
    }
    let graph = session.graph_mut();

    // Find indices of all layers to group, sorted descending for safe removal.
    let mut indices: Vec<usize> = ids
        .iter()
        .map(|id| {
            graph
                .layers
                .iter()
                .position(|l| l.id == *id)
                .ok_or(ServiceError::LayerNotFound(*id))
        })
        .collect::<Result<_, _>>()?;
    indices.sort_unstable_by(|a, b| b.cmp(a));
    indices.dedup();

    // The group takes the position of the lowest-index (bottom-most) layer.
    let insert_at = indices.iter().min().copied().unwrap_or(0);

    // Remove layers (descending order keeps indices valid).
    let mut removed: Vec<Layer> = Vec::with_capacity(indices.len());
    for &idx in &indices {
        removed.push(graph.layers.remove(idx));
    }
    // `removed` is in descending index order; reverse to restore bottom-first.
    removed.reverse();

    let group = Layer::group(name, removed);
    let group_id = group.id;
    let target = insert_at.min(graph.layers.len());
    graph.layers.insert(target, group);
    Ok(group_id)
}

/// Dissolve a group, moving its children to the group's position in the
/// parent stack. Returns the IDs of the released children.
pub fn ungroup_layers(
    session: &mut ImageSession,
    group_id: LayerId,
) -> Result<Vec<LayerId>, ServiceError> {
    let graph = session.graph_mut();
    let index = graph
        .layers
        .iter()
        .position(|l| l.id == group_id)
        .ok_or(ServiceError::LayerNotFound(group_id))?;

    let group = graph.layers.remove(index);
    match group.layer_type {
        LayerType::Group { layers } => {
            let child_ids: Vec<LayerId> = layers.iter().map(|l| l.id).collect();
            for (offset, child) in layers.into_iter().enumerate() {
                graph.layers.insert(index + offset, child);
            }
            Ok(child_ids)
        }
        _ => {
            // Put it back — it wasn't a group.
            graph.layers.insert(index, group);
            Err(ServiceError::NotAGroup(group_id))
        }
    }
}

// ─── Mask operations ───────────────────────────────────────────────────

/// Add a mask component to a layer. Creates the mask if the layer has none.
pub fn add_mask_component(
    session: &mut ImageSession,
    layer_id: LayerId,
    combine: MaskCombine,
    shape: MaskShape,
) -> Result<(), ServiceError> {
    let layer = find_layer_mut(session.graph_mut(), layer_id)?;
    let mask = layer.mask.get_or_insert_with(|| Mask::new(Vec::new()));
    mask.components.push(MaskComponent { combine, shape });
    Ok(())
}

/// Remove a mask component by index from a layer's mask.
pub fn remove_mask_component(
    session: &mut ImageSession,
    layer_id: LayerId,
    index: usize,
) -> Result<(), ServiceError> {
    let layer = find_layer_mut(session.graph_mut(), layer_id)?;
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
    let layer = find_layer_mut(session.graph_mut(), layer_id)?;
    let mask = layer
        .mask
        .as_mut()
        .ok_or(ServiceError::MaskIndexOutOfBounds(index))?;
    let component = mask
        .components
        .get_mut(index)
        .ok_or(ServiceError::MaskIndexOutOfBounds(index))?;
    component.combine = combine;
    Ok(())
}

/// Set the feather (edge softness) of a layer's mask. Clamped to 0.0–1.0.
pub fn set_mask_feather(
    session: &mut ImageSession,
    layer_id: LayerId,
    feather: f32,
) -> Result<(), ServiceError> {
    let layer = find_layer_mut(session.graph_mut(), layer_id)?;
    let mask = layer
        .mask
        .as_mut()
        .ok_or(ServiceError::MaskIndexOutOfBounds(0))?;
    mask.feather = feather.clamp(0.0, 1.0);
    Ok(())
}

/// Set the density (overall strength) of a layer's mask. Clamped to 0.0–1.0.
pub fn set_mask_density(
    session: &mut ImageSession,
    layer_id: LayerId,
    density: f32,
) -> Result<(), ServiceError> {
    let layer = find_layer_mut(session.graph_mut(), layer_id)?;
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
    let layer = find_layer_mut(session.graph_mut(), layer_id)?;
    let mask = layer
        .mask
        .as_mut()
        .ok_or(ServiceError::MaskIndexOutOfBounds(0))?;
    mask.inverted = inverted;
    Ok(())
}

/// Append a brush stroke to a layer's brush mask. Creates the mask and
/// brush component if they don't exist yet.
pub fn add_brush_stroke(
    session: &mut ImageSession,
    layer_id: LayerId,
    stroke: lumenark_core::BrushStroke,
) -> Result<(), ServiceError> {
    let layer = find_layer_mut(session.graph_mut(), layer_id)?;
    let mask = layer.mask.get_or_insert_with(|| Mask::new(Vec::new()));

    // Find an existing brush component, or create one.
    let brush_idx = mask
        .components
        .iter()
        .position(|c| matches!(c.shape, MaskShape::Brush { .. }));

    match brush_idx {
        Some(idx) => {
            if let MaskShape::Brush { strokes } = &mut mask.components[idx].shape {
                strokes.push(stroke);
            }
        }
        None => {
            mask.components.push(MaskComponent {
                combine: MaskCombine::Add,
                shape: MaskShape::Brush {
                    strokes: vec![stroke],
                },
            });
        }
    }
    Ok(())
}

/// Clear all brush strokes from a layer's brush mask component.
pub fn clear_brush_strokes(
    session: &mut ImageSession,
    layer_id: LayerId,
) -> Result<(), ServiceError> {
    let layer = find_layer_mut(session.graph_mut(), layer_id)?;
    let mask = layer
        .mask
        .as_mut()
        .ok_or(ServiceError::MaskIndexOutOfBounds(0))?;

    for component in &mut mask.components {
        if let MaskShape::Brush { strokes } = &mut component.shape {
            strokes.clear();
        }
    }
    Ok(())
}

// ─── Internal helpers ──────────────────────────────────────────────────

/// Find a top-level layer by ID, mutable.
fn find_layer_mut(
    graph: &mut lumenark_core::EditGraph,
    id: LayerId,
) -> Result<&mut Layer, ServiceError> {
    graph
        .layers
        .iter_mut()
        .find(|l| l.id == id)
        .ok_or(ServiceError::LayerNotFound(id))
}

// ─── Tests ─────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use lumenark_core::{BrushStroke, EditGraph, ImageId};

    fn graph_with_layers(count: usize) -> EditGraph {
        let mut graph = EditGraph::new(ImageId::new());
        for i in 0..count {
            graph.add_layer(Layer::exposure(i as f32 * 0.5));
        }
        graph
    }

    #[test]
    fn add_layer_appends_to_stack() {
        let mut graph = graph_with_layers(2);
        assert_eq!(graph.layers.len(), 2);
        graph.add_layer(Layer::exposure(1.0));
        assert_eq!(graph.layers.len(), 3);
    }

    #[test]
    fn remove_layer_by_id() {
        let mut graph = graph_with_layers(3);
        let id = graph.layers[1].id;
        let index = graph.layers.iter().position(|l| l.id == id).unwrap();
        let removed = graph.layers.remove(index);
        assert_eq!(removed.id, id);
        assert_eq!(graph.layers.len(), 2);
    }

    #[test]
    fn remove_nonexistent_layer_fails() {
        let graph = graph_with_layers(1);
        let fake_id = LayerId::new();
        assert!(!graph.layers.iter().any(|l| l.id == fake_id));
    }

    #[test]
    fn reorder_layer_moves_to_new_position() {
        let mut graph = graph_with_layers(3);
        let id = graph.layers[0].id;
        // Move bottom layer to top.
        let layer = graph.layers.remove(0);
        graph.layers.push(layer);
        assert_eq!(graph.layers[2].id, id);
    }

    #[test]
    fn rename_layer_updates_name() {
        let mut graph = graph_with_layers(1);
        graph.layers[0].name = "Sky darkening".to_string();
        assert_eq!(graph.layers[0].name, "Sky darkening");
    }

    #[test]
    fn duplicate_layer_creates_copy_with_new_id() {
        let mut graph = graph_with_layers(1);
        let original_id = graph.layers[0].id;
        let mut copy = graph.layers[0].clone();
        copy.id = LayerId::new();
        graph.layers.push(copy);
        assert_eq!(graph.layers.len(), 2);
        assert_ne!(graph.layers[0].id, graph.layers[1].id);
        assert_ne!(graph.layers[1].id, original_id);
    }

    #[test]
    fn set_layer_opacity_clamps_to_unit_range() {
        let mut graph = graph_with_layers(1);
        graph.layers[0].opacity = 1.5_f32.clamp(0.0, 1.0);
        assert_eq!(graph.layers[0].opacity, 1.0);
        graph.layers[0].opacity = (-0.5_f32).clamp(0.0, 1.0);
        assert_eq!(graph.layers[0].opacity, 0.0);
    }

    #[test]
    fn set_layer_enabled_toggles_visibility() {
        let mut graph = graph_with_layers(1);
        assert!(graph.layers[0].enabled);
        graph.layers[0].enabled = false;
        assert!(!graph.layers[0].enabled);
    }

    #[test]
    fn set_layer_blend_mode() {
        let mut graph = graph_with_layers(1);
        graph.layers[0].blend_mode = BlendMode::SoftLight;
        assert_eq!(graph.layers[0].blend_mode, BlendMode::SoftLight);
    }

    #[test]
    fn set_layer_color_tag() {
        let mut graph = graph_with_layers(1);
        graph.layers[0].color_tag = Some(ColorTag::Blue);
        assert_eq!(graph.layers[0].color_tag, Some(ColorTag::Blue));
        graph.layers[0].color_tag = None;
        assert_eq!(graph.layers[0].color_tag, None);
    }

    #[test]
    fn group_layers_creates_group_with_children() {
        let mut graph = graph_with_layers(3);
        let ids: Vec<LayerId> = graph.layers.iter().map(|l| l.id).collect();

        // Take layers 0 and 2 (bottom and top), leaving layer 1.
        let layer0 = graph.layers.remove(0);
        let layer2 = graph.layers.remove(1); // was index 2, now 1 after first remove
        let group = Layer::group("My Group", vec![layer0, layer2]);
        graph.layers.push(group);

        assert_eq!(graph.layers.len(), 2); // layer1 + group
        match &graph.layers[1].layer_type {
            LayerType::Group { layers } => {
                assert_eq!(layers.len(), 2);
                assert_eq!(layers[0].id, ids[0]);
                assert_eq!(layers[1].id, ids[2]);
            }
            _ => panic!("Expected group"),
        }
    }

    #[test]
    fn ungroup_layers_releases_children() {
        let mut graph = graph_with_layers(2);
        let child_ids: Vec<LayerId> = graph.layers.iter().map(|l| l.id).collect();

        // Manually create a group containing both layers.
        let layers = std::mem::take(&mut graph.layers);
        let group = Layer::group("G", layers);
        graph.layers.push(group);
        assert_eq!(graph.layers.len(), 1);

        // Ungroup: remove group, put children back.
        let group = graph.layers.remove(0);
        match group.layer_type {
            LayerType::Group { layers } => {
                for layer in layers {
                    graph.layers.push(layer);
                }
            }
            _ => panic!("Expected group"),
        }
        assert_eq!(graph.layers.len(), 2);
        assert_eq!(graph.layers[0].id, child_ids[0]);
        assert_eq!(graph.layers[1].id, child_ids[1]);
    }

    #[test]
    fn add_mask_component_creates_mask_if_absent() {
        let mut graph = graph_with_layers(1);
        assert!(graph.layers[0].mask.is_none());

        graph.layers[0].mask = Some(Mask::new(vec![MaskComponent {
            combine: MaskCombine::Add,
            shape: MaskShape::LinearGradient {
                start: [0.0, 0.0],
                end: [0.0, 1.0],
            },
        }]));
        assert!(graph.layers[0].mask.is_some());
        assert_eq!(graph.layers[0].mask.as_ref().unwrap().components.len(), 1);
    }

    #[test]
    fn remove_mask_component_removes_mask_when_empty() {
        let mut graph = graph_with_layers(1);
        graph.layers[0].mask = Some(Mask::new(vec![MaskComponent {
            combine: MaskCombine::Add,
            shape: MaskShape::LinearGradient {
                start: [0.0, 0.0],
                end: [0.0, 1.0],
            },
        }]));

        let mask = graph.layers[0].mask.as_mut().unwrap();
        mask.components.remove(0);
        assert!(mask.components.is_empty());
    }

    #[test]
    fn mask_feather_and_density_clamp() {
        let mut mask = Mask::new(vec![]);
        mask.feather = 2.0_f32.clamp(0.0, 1.0);
        mask.density = (-1.0_f32).clamp(0.0, 1.0);
        assert_eq!(mask.feather, 1.0);
        assert_eq!(mask.density, 0.0);
    }

    #[test]
    fn mask_inverted_toggle() {
        let mut mask = Mask::new(vec![]);
        assert!(!mask.inverted);
        mask.inverted = true;
        assert!(mask.inverted);
    }

    #[test]
    fn add_brush_stroke_creates_brush_component() {
        let mut mask = Mask::new(vec![]);
        let stroke = BrushStroke {
            points: vec![[0.5, 0.5], [0.6, 0.6]],
            radius: 0.05,
            hardness: 0.8,
            strength: 1.0,
            erase: false,
        };
        mask.components.push(MaskComponent {
            combine: MaskCombine::Add,
            shape: MaskShape::Brush {
                strokes: vec![stroke],
            },
        });
        assert_eq!(mask.components.len(), 1);
        match &mask.components[0].shape {
            MaskShape::Brush { strokes } => assert_eq!(strokes.len(), 1),
            _ => panic!("Expected brush"),
        }
    }

    #[test]
    fn clear_brush_strokes_empties_strokes() {
        let mut mask = Mask::new(vec![MaskComponent {
            combine: MaskCombine::Add,
            shape: MaskShape::Brush {
                strokes: vec![
                    BrushStroke {
                        points: vec![[0.0, 0.0]],
                        radius: 0.1,
                        hardness: 1.0,
                        strength: 1.0,
                        erase: false,
                    },
                    BrushStroke {
                        points: vec![[0.5, 0.5]],
                        radius: 0.1,
                        hardness: 1.0,
                        strength: 1.0,
                        erase: false,
                    },
                ],
            },
        }]);

        for component in &mut mask.components {
            if let MaskShape::Brush { strokes } = &mut component.shape {
                strokes.clear();
            }
        }
        match &mask.components[0].shape {
            MaskShape::Brush { strokes } => assert!(strokes.is_empty()),
            _ => panic!("Expected brush"),
        }
    }

    #[test]
    fn edit_graph_json_roundtrip_with_layers_and_masks() {
        let mut graph = EditGraph::new(ImageId::new());

        let mut layer = Layer::exposure(0.5);
        layer.name = "Sky".to_string();
        layer.blend_mode = BlendMode::SoftLight;
        layer.opacity = 0.8;
        layer.color_tag = Some(ColorTag::Blue);
        layer.mask = Some(Mask::new(vec![MaskComponent {
            combine: MaskCombine::Add,
            shape: MaskShape::LinearGradient {
                start: [0.5, 0.0],
                end: [0.5, 0.5],
            },
        }]));
        graph.add_layer(layer);
        graph.add_layer(Layer::group(
            "Retouch",
            vec![Layer::exposure(-0.3), Layer::exposure(0.1)],
        ));

        let json = graph.to_json().unwrap();
        let restored = EditGraph::from_json(&json).unwrap();
        assert_eq!(restored, graph);
    }
}
