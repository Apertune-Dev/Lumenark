//! What the user sees for the steps of the edit history.

use std::collections::HashMap;

use lumenark_catalog::HistoryEntry;
use lumenark_core::{AdjustmentKind, Adjustments, EditGraph, Layer, LayerId, Light, MaskShape};

use crate::develop::mask_moves::for_each_mask;

/// More changes than this are not listed.
const MAX_PARTS: usize = 2;

/// What each state changed, such as "Exposure" or "Crop", in the order of the log.
///
/// The log does not contain which state was edited: after undoing, it is not the previous one.
/// So this looks for the most similar one. Edits of others in shared projects have their name.
pub fn step_names(log: &[HistoryEntry]) -> Vec<String> {
    let name = |(index, entry): (usize, &HistoryEntry)| {
        let name = step_name(log, index, entry);
        match &entry.author {
            Some(author) => format!("{author}: {name}"),
            None => name,
        }
    };
    log.iter().enumerate().map(name).collect()
}

fn step_name(log: &[HistoryEntry], index: usize, entry: &HistoryEntry) -> String {
    if entry.graph.is_unedited() {
        return "Unedited".into();
    }
    let mut closest: Option<Vec<String>> = None;
    for earlier in log[..index].iter().rev() {
        let parts = changed_parts(&earlier.graph, &entry.graph);
        if closest.as_ref().is_none_or(|c| parts.len() < c.len()) {
            closest = Some(parts);
        }
        if closest.as_ref().is_some_and(|c| c.len() <= 1) {
            break;
        }
    }
    match closest {
        Some(parts) => describe(&parts),
        None => "First edits".into(),
    }
}

fn describe(parts: &[String]) -> String {
    match parts.len() {
        0 => "Back to an earlier step".into(),
        count if count <= MAX_PARTS => parts.join(", "),
        count => format!("{count} changes"),
    }
}

fn changed_parts(before: &EditGraph, after: &EditGraph) -> Vec<String> {
    let mut parts = Vec::new();
    if before.profile != after.profile {
        parts.push("Camera profile".to_string());
    }
    if before.ai_denoise != after.ai_denoise {
        parts.push("AI noise removal".to_string());
    }
    if before.repairs != after.repairs {
        parts.push("Repair".to_string());
    }
    if before.lens != after.lens {
        parts.push("Lens correction".to_string());
    }
    if before.geometry != after.geometry {
        parts.push("Crop".to_string());
    }
    parts.extend(changed_adjustments(&before.base, &after.base));
    if before.layers != after.layers && !only_followed_lens(before, after) {
        parts.push(layer_change(&before.layers, &after.layers));
    }
    if before.look != after.look {
        parts.push(match &after.look {
            Some(look) => format!("Look “{}”", look.name),
            None => "No look".to_string(),
        });
    }
    parts
}

fn changed_adjustments(before: &Adjustments, after: &Adjustments) -> Vec<String> {
    let differs =
        |kind: &AdjustmentKind| before.selective_copy(&[*kind]) != after.selective_copy(&[*kind]);
    let changed = AdjustmentKind::ALL.into_iter().filter(differs);
    let name = |kind| match kind {
        AdjustmentKind::Light => light_name(&before.light, &after.light),
        _ => kind.name(),
    };
    changed.map(|kind| name(kind).to_string()).collect()
}

/// The name of the slider if only one was changed.
fn light_name(before: &Light, after: &Light) -> &'static str {
    let sliders = [
        ("Exposure", before.exposure != after.exposure),
        ("Brightness", before.brightness != after.brightness),
        ("Contrast", before.contrast != after.contrast),
        ("Highlights", before.highlights != after.highlights),
        ("Shadows", before.shadows != after.shadows),
        ("Whites", before.whites != after.whites),
        ("Blacks", before.blacks != after.blacks),
    ];
    let mut changed = sliders.iter().filter(|(_, is_changed)| *is_changed);
    match (changed.next(), changed.next()) {
        (Some((name, _)), None) => name,
        _ => AdjustmentKind::Light.name(),
    }
}

/// Whether the lens correction was changed and the layers differ only because their masks
/// followed it.
fn only_followed_lens(before: &EditGraph, after: &EditGraph) -> bool {
    fn without_masks(layers: &[Layer]) -> Vec<Layer> {
        let mut layers = layers.to_vec();
        for_each_mask(&mut layers, &mut |mask| {
            for component in &mut mask.components {
                component.shape = MaskShape::LuminanceRange {
                    min: 0.0,
                    max: 0.0,
                    smoothness: 0.0,
                };
            }
        });
        layers
    }
    before.lens != after.lens && without_masks(&before.layers) == without_masks(&after.layers)
}

fn layer_change(before: &[Layer], after: &[Layer]) -> String {
    let (old, new) = (by_id(before), by_id(after));
    let missing_in = |all: &HashMap<LayerId, &Layer>, other: &HashMap<LayerId, &Layer>| {
        let missing = all.iter().filter(|(id, _)| !other.contains_key(id));
        missing
            .map(|(_, layer)| layer.name.clone())
            .collect::<Vec<_>>()
    };
    let describe = |verb: &str, names: &[String]| match names {
        [name] => format!("{verb} “{name}”"),
        names => format!("{verb} {} layers", names.len()),
    };
    let added = missing_in(&new, &old);
    let removed = missing_in(&old, &new);
    match (added.is_empty(), removed.is_empty()) {
        (false, true) => return describe("Add", &added),
        (true, false) => return describe("Delete", &removed),
        (false, false) => return "Layers".to_string(),
        (true, true) => {}
    }
    // Groups differ if a layer inside does, so the innermost ones say what changed.
    let is_different = |layer: &&Layer| old.get(&layer.id).is_some_and(|other| other != layer);
    let mut changed = new.values().filter(|layer| {
        is_different(layer) && !layer.children().iter().any(|child| is_different(&child))
    });
    match (changed.next(), changed.next()) {
        (Some(layer), None) => format!("Layer “{}”", layer.name),
        (Some(_), Some(_)) => "Layers".to_string(),
        (None, _) => "Order of layers".to_string(),
    }
}

/// All layers, with those in groups.
fn by_id(layers: &[Layer]) -> HashMap<LayerId, &Layer> {
    let mut all = HashMap::new();
    for layer in layers {
        all.insert(layer.id, layer);
        all.extend(by_id(layer.children()));
    }
    all
}

#[cfg(test)]
mod tests {
    use lumenark_core::{ImageId, LookGroup, Mask, MaskCombine, MaskComponent};

    use super::*;

    fn layer(name: &str) -> Layer {
        Layer::adjustments(name, Adjustments::default())
    }

    fn gradient(start: f32) -> Mask {
        Mask::new(vec![MaskComponent {
            combine: MaskCombine::Add,
            shape: MaskShape::LinearGradient {
                start: [start; 2],
                end: [0.9, 0.9],
            },
        }])
    }

    #[test]
    fn test_step_names() {
        let start = EditGraph::new(ImageId::new());
        let step_name = |from: &EditGraph, to: &EditGraph| describe(&changed_parts(from, to));
        let changed = |from: &EditGraph, change: &dyn Fn(&mut EditGraph)| {
            let mut graph = from.clone();
            change(&mut graph);
            step_name(from, &graph)
        };
        assert_eq!(
            changed(&start, &|g| g.base.light.exposure = 1.0),
            "Exposure"
        );
        let mut with_layer = start.clone();
        with_layer.layers.push(layer("Sky"));
        let lens = |g: &mut EditGraph| g.lens.manual.distortion = 5.0;
        let lens_and_mask = |g: &mut EditGraph| {
            lens(g);
            g.layers[0].mask = Some(gradient(0.2));
        };
        with_layer.layers[0].mask = Some(gradient(0.1));
        assert_eq!(changed(&with_layer, &lens_and_mask), "Lens correction");
        let light = |g: &mut EditGraph| {
            g.base.light.exposure = 1.0;
            g.base.light.contrast = 1.0;
        };
        assert_eq!(changed(&start, &light), "Light");
        let several = |g: &mut EditGraph| {
            light(g);
            g.base.color.saturation = 5.0;
        };
        assert_eq!(changed(&start, &several), "Light, Color");
        let many = |g: &mut EditGraph| {
            several(g);
            g.look = LookGroup::Film.looks().pop();
        };
        assert_eq!(changed(&start, &many), "3 changes");

        let add = |g: &mut EditGraph| g.add_layer(layer("Sky"));
        assert_eq!(changed(&start, &add), "Add “Sky”");
        let mut layered = start.clone();
        add(&mut layered);
        layered.add_layer(layer("Face"));
        assert_eq!(changed(&layered, &|g| g.layers.clear()), "Delete 2 layers");
        assert_eq!(
            changed(&layered, &|g| g.layers[1].opacity = 0.5),
            "Layer “Face”"
        );
        assert_eq!(
            changed(&layered, &|g| g.layers.reverse()),
            "Order of layers"
        );
    }

    #[test]
    fn test_names_after_undoing() {
        let start = EditGraph::new(ImageId::new());
        let mut contrast = start.clone();
        contrast.base.light.contrast = 10.0;
        let mut grain = start.clone();
        grain.base.grain.amount = 10.0;
        // The grain was added after undoing the contrast, and then everything was reset.
        let states = [start.clone(), contrast, grain, start];
        let entry = |(index, graph)| HistoryEntry::new(index as i64, None, graph);
        let log: Vec<_> = states.into_iter().enumerate().map(entry).collect();
        assert_eq!(
            step_names(&log),
            ["Unedited", "Contrast", "Grain", "Unedited"]
        );
    }
}
