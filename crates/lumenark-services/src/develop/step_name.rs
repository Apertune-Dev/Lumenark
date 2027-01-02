//! What the user sees for the steps of the edit history.
//!
//! The steps cross the service/app boundary as presentation-neutral
//! [`HistoryStepDescriptor`] values, not as formatted text. The app maps them
//! to its registered messages and formats them in the active language, so a
//! language change re-renders the visible history without changing stored
//! history. Stored history and automation data never contain translated
//! sentences.

use std::collections::HashMap;

use lumenark_catalog::HistoryEntry;
use lumenark_core::{
    AdjustmentKind, Adjustments, EditGraph, Layer, LayerId, LayerType, Light, MaskShape,
};

use crate::develop::mask_moves::for_each_mask;

/// More changes than this are not listed; the app renders a count instead.
pub const MAX_PARTS: usize = 2;

/// What the user sees for one step of the edit history: who made it, and what
/// changed. This is presentation-neutral domain data; the app formats it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryStepDescriptor {
    /// Who made the edits, if they came from another computer through a Lumenark Hub.
    pub author: Option<String>,
    /// What this state changed.
    pub change: HistoryChangeDescriptor,
}

/// What one state of the edit history changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HistoryChangeDescriptor {
    /// The state has no edits.
    Unedited,
    /// The first state with edits; there is no earlier state to compare with.
    FirstEdits,
    /// What changed compared to the most similar earlier state, in the order
    /// of the log. Empty means a return to an earlier step; more than
    /// [`MAX_PARTS`] parts are rendered by the app as a count of changes.
    Parts(Vec<HistoryPartDescriptor>),
}

/// One change within a history step, such as the exposure or the crop. Those of one layer are in
/// [`LayerChangeDescriptor::One`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HistoryPartDescriptor {
    /// The camera profile changed.
    CameraProfile,
    /// AI noise removal changed.
    AiNoiseRemoval,
    AiEnlargement,
    /// Repairs changed.
    Repair,
    /// The lens correction changed.
    LensCorrection,
    /// The crop or another geometry change.
    Crop,
    /// A group of adjustments changed.
    Adjustment(AdjustmentKind),
    /// A single light slider changed, named when only it changed.
    LightSlider(LightSliderKind),
    /// The look changed; `None` means it was removed.
    Look(Option<String>),
    /// The layers changed.
    LayerChange(LayerChangeDescriptor),
    /// Where a layer applies, with the feather and density.
    Mask,
    /// The opacity of a layer changed.
    Opacity,
    /// The blend mode of a layer changed.
    BlendMode,
    /// A layer was switched on.
    Shown,
    /// A layer was switched off.
    Hidden,
    /// A layer was renamed.
    LayerName,
    /// The color that marks a layer in the list changed.
    ColorTag,
    /// The effect of a plugin changed.
    Effect,
}

/// One slider of the light adjustments.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LightSliderKind {
    /// The exposure slider.
    Exposure,
    /// The brightness slider.
    Brightness,
    /// The contrast slider.
    Contrast,
    /// The highlights slider.
    Highlights,
    /// The shadows slider.
    Shadows,
    /// The whites slider.
    Whites,
    /// The blacks slider.
    Blacks,
}

impl LightSliderKind {
    /// The stable select key of the slider for the app messages. This is a
    /// stable identifier, not display text.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Exposure => "exposure",
            Self::Brightness => "brightness",
            Self::Contrast => "contrast",
            Self::Highlights => "highlights",
            Self::Shadows => "shadows",
            Self::Whites => "whites",
            Self::Blacks => "blacks",
        }
    }
}

/// How the layers changed within a history step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LayerChangeDescriptor {
    /// Layers with these names were added.
    Added(Vec<String>),
    /// Layers with these names were removed.
    Removed(Vec<String>),
    /// Several layers changed, or layers were both added and removed.
    Changed,
    /// One layer changed.
    One {
        /// The raw name of the layer.
        name: String,
        /// What changed about it.
        parts: Vec<HistoryPartDescriptor>,
    },
    /// Only the order of the layers changed, or which groups they are in.
    Order,
}

/// The descriptors of all steps, in the order of the log.
///
/// The log does not contain which state was edited: after undoing, it is not
/// the previous one. So this looks for the most similar one. Edits of others
/// in shared projects have their name.
pub fn step_descriptors(log: &[HistoryEntry]) -> Vec<HistoryStepDescriptor> {
    log.iter()
        .enumerate()
        .map(|(index, entry)| HistoryStepDescriptor {
            author: entry.author.clone(),
            change: step_change(log, index, entry),
        })
        .collect()
}

fn step_change(
    log: &[HistoryEntry],
    index: usize,
    entry: &HistoryEntry,
) -> HistoryChangeDescriptor {
    if entry.graph.is_unedited() {
        return HistoryChangeDescriptor::Unedited;
    }
    let mut closest: Option<Changes> = None;
    for earlier in log[..index].iter().rev() {
        let changes = Changes::between(&earlier.graph, &entry.graph, &log[..index]);
        let count = changes.count;
        if closest.as_ref().is_none_or(|c| count < c.count) {
            closest = Some(changes);
        }
        if count <= 1 {
            break;
        }
    }
    match closest {
        Some(changes) => HistoryChangeDescriptor::Parts(changes.parts),
        None => HistoryChangeDescriptor::FirstEdits,
    }
}

/// More than any number of changes. A new layer has an ID of its own, so one that was there before
/// cannot be added. It came back with undo, and another state says what was done then.
const ADDED_AGAIN: usize = 1000;

/// What a user would have to do to get from one state to another.
struct Changes {
    parts: Vec<HistoryPartDescriptor>,
    /// How many things that are.
    count: usize,
}

impl Changes {
    /// `log` has all states before `after`.
    fn between(before: &EditGraph, after: &EditGraph, log: &[HistoryEntry]) -> Self {
        let mut parts = Vec::new();
        if before.profile != after.profile {
            parts.push(HistoryPartDescriptor::CameraProfile);
        }
        if before.ai_denoise != after.ai_denoise {
            parts.push(HistoryPartDescriptor::AiNoiseRemoval);
        }
        if before.enlargement != after.enlargement {
            parts.push(HistoryPartDescriptor::AiEnlargement);
        }
        if before.repairs != after.repairs {
            parts.push(HistoryPartDescriptor::Repair);
        }
        if before.lens != after.lens {
            parts.push(HistoryPartDescriptor::LensCorrection);
        }
        if before.geometry != after.geometry {
            parts.push(HistoryPartDescriptor::Crop);
        }
        parts.extend(changed_adjustments(&before.base, &after.base));
        let mut layer_count = 0;
        if before.layers != after.layers && !only_followed_lens(before, after) {
            let (change, count) = layer_change(&before.layers, &after.layers, log);
            parts.push(HistoryPartDescriptor::LayerChange(change));
            layer_count = count - 1;
        }
        if before.look != after.look {
            let name = after.look.as_ref().map(|look| look.name.clone());
            parts.push(HistoryPartDescriptor::Look(name));
        }
        let count = parts.len() + layer_count;
        Self { parts, count }
    }
}

fn changed_adjustments(before: &Adjustments, after: &Adjustments) -> Vec<HistoryPartDescriptor> {
    let differs =
        |kind: &AdjustmentKind| before.selective_copy(&[*kind]) != after.selective_copy(&[*kind]);
    let changed = AdjustmentKind::ALL.into_iter().filter(differs);
    changed
        .map(|kind| match kind {
            AdjustmentKind::Light => light_part(&before.light, &after.light),
            _ => HistoryPartDescriptor::Adjustment(kind),
        })
        .collect()
}

/// The single changed light slider, or the whole light group.
fn light_part(before: &Light, after: &Light) -> HistoryPartDescriptor {
    let sliders = [
        (LightSliderKind::Exposure, before.exposure != after.exposure),
        (
            LightSliderKind::Brightness,
            before.brightness != after.brightness,
        ),
        (LightSliderKind::Contrast, before.contrast != after.contrast),
        (
            LightSliderKind::Highlights,
            before.highlights != after.highlights,
        ),
        (LightSliderKind::Shadows, before.shadows != after.shadows),
        (LightSliderKind::Whites, before.whites != after.whites),
        (LightSliderKind::Blacks, before.blacks != after.blacks),
    ];
    let mut changed = sliders.iter().filter(|(_, is_changed)| *is_changed);
    match (changed.next(), changed.next()) {
        (Some((kind, _)), None) => HistoryPartDescriptor::LightSlider(*kind),
        _ => HistoryPartDescriptor::Adjustment(AdjustmentKind::Light),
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

/// What changed about the layers, and how many things the user would have to do for that. At
/// least one thing must be different.
fn layer_change(
    before: &[Layer],
    after: &[Layer],
    log: &[HistoryEntry],
) -> (LayerChangeDescriptor, usize) {
    let (old, new) = (by_id(before), by_id(after));
    let missing_in = |all: &HashMap<LayerId, &Layer>, other: &HashMap<LayerId, &Layer>| {
        let missing = all.iter().filter(|(id, _)| !other.contains_key(id));
        let mut names: Vec<String> = missing.map(|(_, layer)| layer.name.clone()).collect();
        // HashMap iteration order is nondeterministic, so sort the names to
        // keep the descriptor deterministic. The order was never visible:
        // one name is shown, several are counted.
        names.sort();
        names
    };
    let added = missing_in(&new, &old);
    let removed = missing_in(&old, &new);
    let mut changed: Vec<(&Layer, Vec<HistoryPartDescriptor>)> = new
        .values()
        .filter_map(|layer| Some((*layer, changed_layer_parts(old.get(&layer.id)?, layer))))
        .filter(|(_, parts)| !parts.is_empty())
        .collect();
    let mut count: usize = changed.iter().map(|(_, parts)| parts.len()).sum();

    if !added.is_empty() || !removed.is_empty() {
        // Adding or deleting several layers at once is one thing. Groups can also move others.
        count += usize::from(!added.is_empty()) + usize::from(!removed.is_empty());
        let mut new_ids = new.keys().filter(|id| !old.contains_key(id));
        if new_ids.any(|id| log.iter().any(|e| has_layer(&e.graph.layers, *id))) {
            count += ADDED_AGAIN;
        }
        let change = match (added.is_empty(), removed.is_empty()) {
            (false, true) => LayerChangeDescriptor::Added(added),
            (true, _) => LayerChangeDescriptor::Removed(removed),
            (false, false) => LayerChangeDescriptor::Changed,
        };
        return (change, count);
    }
    let is_moved = places(before) != places(after);
    count += usize::from(is_moved);
    let change = match (changed.pop(), changed.is_empty(), is_moved) {
        (None, _, true) => LayerChangeDescriptor::Order,
        (Some((layer, parts)), true, false) => LayerChangeDescriptor::One {
            name: layer.name.clone(),
            parts,
        },
        _ => LayerChangeDescriptor::Changed,
    };
    (change, count.max(1))
}

fn has_layer(layers: &[Layer], id: LayerId) -> bool {
    let is_in = |layer: &Layer| layer.id == id || has_layer(layer.children(), id);
    layers.iter().any(is_in)
}

/// All layers from the bottom to the top, each with the number of layers directly in it.
fn places(layers: &[Layer]) -> Vec<(LayerId, usize)> {
    let mut all = Vec::new();
    for layer in layers {
        all.push((layer.id, layer.children().len()));
        all.extend(places(layer.children()));
    }
    all
}

/// What changed about one layer, except the layers in it.
fn changed_layer_parts(before: &Layer, after: &Layer) -> Vec<HistoryPartDescriptor> {
    let mut parts = match (&before.layer_type, &after.layer_type) {
        (LayerType::Adjustments(before), LayerType::Adjustments(after)) => {
            changed_adjustments(before, after)
        }
        (LayerType::Effect(before), LayerType::Effect(after)) if before != after => {
            vec![HistoryPartDescriptor::Effect]
        }
        _ => Vec::new(),
    };
    let visibility = if after.enabled {
        HistoryPartDescriptor::Shown
    } else {
        HistoryPartDescriptor::Hidden
    };
    let others = [
        (before.mask != after.mask, HistoryPartDescriptor::Mask),
        (
            before.opacity != after.opacity,
            HistoryPartDescriptor::Opacity,
        ),
        (
            before.blend_mode != after.blend_mode,
            HistoryPartDescriptor::BlendMode,
        ),
        (before.enabled != after.enabled, visibility),
        (before.name != after.name, HistoryPartDescriptor::LayerName),
        (
            before.color_tag != after.color_tag,
            HistoryPartDescriptor::ColorTag,
        ),
    ];
    let changed = others.into_iter().filter(|(is_changed, _)| *is_changed);
    parts.extend(changed.map(|(_, part)| part));
    parts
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
    use lumenark_core::{
        BlendMode, ColorTag, ImageId, LookGroup, Mask, MaskCombine, MaskComponent, PluginEffect,
    };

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

    fn parts(descriptors: Vec<HistoryPartDescriptor>) -> HistoryChangeDescriptor {
        HistoryChangeDescriptor::Parts(descriptors)
    }

    #[test]
    fn test_step_descriptors() {
        let start = EditGraph::new(ImageId::new());
        let changed = |from: &EditGraph, change: &dyn Fn(&mut EditGraph)| {
            let mut graph = from.clone();
            change(&mut graph);
            parts(Changes::between(from, &graph, &[]).parts)
        };
        assert_eq!(
            changed(&start, &|g| g.base.light.exposure = 1.0),
            parts(vec![HistoryPartDescriptor::LightSlider(
                LightSliderKind::Exposure
            )])
        );
        let mut with_layer = start.clone();
        with_layer.layers.push(layer("Sky"));
        let lens = |g: &mut EditGraph| g.lens.manual.distortion = 5.0;
        let lens_and_mask = |g: &mut EditGraph| {
            lens(g);
            g.layers[0].mask = Some(gradient(0.2));
        };
        with_layer.layers[0].mask = Some(gradient(0.1));
        assert_eq!(
            changed(&with_layer, &lens_and_mask),
            parts(vec![HistoryPartDescriptor::LensCorrection])
        );
        let light = |g: &mut EditGraph| {
            g.base.light.exposure = 1.0;
            g.base.light.contrast = 1.0;
        };
        assert_eq!(
            changed(&start, &light),
            parts(vec![HistoryPartDescriptor::Adjustment(
                AdjustmentKind::Light
            )])
        );
        let several = |g: &mut EditGraph| {
            light(g);
            g.base.color.saturation = 5.0;
        };
        assert_eq!(
            changed(&start, &several),
            parts(vec![
                HistoryPartDescriptor::Adjustment(AdjustmentKind::Light),
                HistoryPartDescriptor::Adjustment(AdjustmentKind::Color),
            ])
        );
        let many = |g: &mut EditGraph| {
            several(g);
            g.look = LookGroup::Film.looks().pop();
        };
        let HistoryChangeDescriptor::Parts(many_parts) = changed(&start, &many) else {
            panic!("expected parts");
        };
        // More than MAX_PARTS parts stay in the descriptor; the app counts them.
        assert!(many_parts.len() > MAX_PARTS);
        let look_name = LookGroup::Film.looks().pop().map(|look| look.name);
        assert_eq!(
            many_parts.last(),
            Some(&HistoryPartDescriptor::Look(look_name))
        );

        let add = |g: &mut EditGraph| g.add_layer(layer("Sky"));
        assert_eq!(
            changed(&start, &add),
            parts(vec![HistoryPartDescriptor::LayerChange(
                LayerChangeDescriptor::Added(vec!["Sky".to_string()])
            )])
        );
        let mut layered = start.clone();
        add(&mut layered);
        layered.add_layer(layer("Face"));
        assert_eq!(
            changed(&layered, &|g| g.layers.clear()),
            // The names are sorted, not in insertion order.
            parts(vec![HistoryPartDescriptor::LayerChange(
                LayerChangeDescriptor::Removed(vec!["Face".to_string(), "Sky".to_string()])
            )])
        );
        assert_eq!(
            changed(&layered, &|g| g.layers[1].opacity = 0.5),
            parts(vec![HistoryPartDescriptor::LayerChange(
                LayerChangeDescriptor::One {
                    name: "Face".to_string(),
                    parts: vec![HistoryPartDescriptor::Opacity],
                }
            )])
        );
        assert_eq!(
            changed(&layered, &|g| g.layers.reverse()),
            parts(vec![HistoryPartDescriptor::LayerChange(
                LayerChangeDescriptor::Order
            )])
        );
    }

    #[test]
    fn test_descriptors_after_undoing() {
        let start = EditGraph::new(ImageId::new());
        let mut contrast = start.clone();
        contrast.base.light.contrast = 10.0;
        let mut grain = start.clone();
        grain.base.grain.amount = 10.0;
        // The grain was added after undoing the contrast, and then everything was reset.
        let states = [start.clone(), contrast, grain, start];
        let entry = |(index, graph)| HistoryEntry::new(index as i64, None, graph);
        let log: Vec<_> = states.into_iter().enumerate().map(entry).collect();
        let descriptors = step_descriptors(&log);
        let changes: Vec<&HistoryChangeDescriptor> = descriptors
            .iter()
            .map(|descriptor| &descriptor.change)
            .collect();
        assert_eq!(
            changes,
            [
                &HistoryChangeDescriptor::Unedited,
                &parts(vec![HistoryPartDescriptor::LightSlider(
                    LightSliderKind::Contrast
                )]),
                &parts(vec![HistoryPartDescriptor::Adjustment(
                    AdjustmentKind::Grain
                )]),
                &HistoryChangeDescriptor::Unedited,
            ]
        );
        assert!(
            descriptors
                .iter()
                .all(|descriptor| descriptor.author.is_none())
        );
    }

    fn adjustments(layer: &mut Layer) -> &mut Adjustments {
        match &mut layer.layer_type {
            LayerType::Adjustments(adjustments) => adjustments,
            _ => panic!("expected adjustments"),
        }
    }

    fn one_layer(name: &str, changes: Vec<HistoryPartDescriptor>) -> HistoryChangeDescriptor {
        parts(vec![HistoryPartDescriptor::LayerChange(
            LayerChangeDescriptor::One {
                name: name.to_string(),
                parts: changes,
            },
        )])
    }

    fn layers(change: LayerChangeDescriptor) -> HistoryChangeDescriptor {
        parts(vec![HistoryPartDescriptor::LayerChange(change)])
    }

    /// What the last of these states is called.
    fn last_change(states: Vec<EditGraph>) -> HistoryChangeDescriptor {
        let entry = |(index, graph)| HistoryEntry::new(index as i64, None, graph);
        let log: Vec<_> = states.into_iter().enumerate().map(entry).collect();
        step_descriptors(&log).pop().unwrap().change
    }

    /// A photo with a masked layer, and that layer within a group.
    fn masked_layers() -> [EditGraph; 2] {
        let mut sky = layer("Sky");
        sky.mask = Some(gradient(0.1));
        let mut single = EditGraph::new(ImageId::new());
        single.layers = vec![sky];
        let mut grouped = single.clone();
        grouped.layers = vec![Layer::group("Group", grouped.layers)];
        [single, grouped]
    }

    fn sky(graph: &mut EditGraph) -> &mut Layer {
        let layer = &mut graph.layers[0];
        if layer.name == "Sky" {
            return layer;
        }
        match &mut layer.layer_type {
            LayerType::Group { layers } => &mut layers[0],
            _ => panic!("expected a group"),
        }
    }

    #[test]
    fn test_a_changed_layer_says_what_changed() {
        type Change = fn(&mut Layer);
        let cases: [(Change, HistoryPartDescriptor); 12] = [
            (
                |l| adjustments(l).color.saturation = 20.0,
                HistoryPartDescriptor::Adjustment(AdjustmentKind::Color),
            ),
            (
                |l| adjustments(l).white_balance.temperature = 20.0,
                HistoryPartDescriptor::Adjustment(AdjustmentKind::WhiteBalance),
            ),
            (
                |l| adjustments(l).light.exposure = 1.0,
                HistoryPartDescriptor::LightSlider(LightSliderKind::Exposure),
            ),
            (
                |l| l.mask = Some(gradient(0.5)),
                HistoryPartDescriptor::Mask,
            ),
            (|l| l.mask = None, HistoryPartDescriptor::Mask),
            (|l| l.opacity = 0.5, HistoryPartDescriptor::Opacity),
            (
                |l| l.blend_mode = BlendMode::Multiply,
                HistoryPartDescriptor::BlendMode,
            ),
            (|l| l.enabled = false, HistoryPartDescriptor::Hidden),
            (
                |l| l.color_tag = Some(ColorTag::Red),
                HistoryPartDescriptor::ColorTag,
            ),
            (
                |l| adjustments(l).grain.amount = 5.0,
                HistoryPartDescriptor::Adjustment(AdjustmentKind::Grain),
            ),
            (
                |l| adjustments(l).light.blacks = 5.0,
                HistoryPartDescriptor::LightSlider(LightSliderKind::Blacks),
            ),
            (
                |l| adjustments(l).skin.amount = 5.0,
                HistoryPartDescriptor::Adjustment(AdjustmentKind::Skin),
            ),
        ];
        for before in masked_layers() {
            for (change, expected) in &cases {
                let mut after = before.clone();
                change(sky(&mut after));
                assert_eq!(
                    last_change(vec![before.clone(), after]),
                    one_layer("Sky", vec![expected.clone()])
                );
            }
        }
        let [before, _] = masked_layers();
        let mut hidden = before.clone();
        sky(&mut hidden).enabled = false;
        assert_eq!(
            last_change(vec![hidden, before.clone()]),
            one_layer("Sky", vec![HistoryPartDescriptor::Shown])
        );
        let mut renamed = before.clone();
        renamed.layers[0].name = "Clouds".to_string();
        assert_eq!(
            last_change(vec![before, renamed]),
            one_layer("Clouds", vec![HistoryPartDescriptor::LayerName])
        );
    }

    #[test]
    fn test_another_value_of_a_plugin_effect() {
        let mut before = EditGraph::new(ImageId::new());
        before.layers = vec![Layer::effect(PluginEffect {
            plugin: "org.example.glow".to_string(),
            name: "Glow".to_string(),
            values: Default::default(),
        })];
        let mut after = before.clone();
        if let LayerType::Effect(effect) = &mut after.layers[0].layer_type {
            effect.values.insert("amount".to_string(), 0.5);
        }
        assert_eq!(
            last_change(vec![before, after]),
            one_layer("Glow", vec![HistoryPartDescriptor::Effect])
        );
    }

    #[test]
    fn test_moving_a_layer_into_and_out_of_a_group() {
        let mut outside = EditGraph::new(ImageId::new());
        outside.layers = vec![Layer::group("Group", vec![layer("Sky")]), layer("Face")];
        let mut inside = outside.clone();
        let face = inside.layers.pop().unwrap();
        if let LayerType::Group { layers } = &mut inside.layers[0].layer_type {
            layers.push(face);
        }
        let order = layers(LayerChangeDescriptor::Order);
        assert_eq!(
            last_change(vec![outside.clone(), inside.clone()]),
            order.clone()
        );
        assert_eq!(last_change(vec![inside, outside]), order);
    }

    #[test]
    fn test_another_order_in_a_group() {
        let mut before = EditGraph::new(ImageId::new());
        before.layers = vec![Layer::group("Group", vec![layer("Sky"), layer("Face")])];
        let mut after = before.clone();
        if let LayerType::Group { layers } = &mut after.layers[0].layer_type {
            layers.reverse();
        }
        assert_eq!(
            last_change(vec![before, after]),
            layers(LayerChangeDescriptor::Order)
        );
    }

    #[test]
    fn test_layers_are_compared_with_the_most_similar_state() {
        let start = EditGraph::new(ImageId::new());
        let mut added = start.clone();
        added.layers = vec![layer("Sky"), layer("Face")];
        let edit = |change: &dyn Fn(&mut EditGraph)| {
            let mut graph = added.clone();
            change(&mut graph);
            graph
        };
        let exposure = HistoryPartDescriptor::LightSlider(LightSliderKind::Exposure);
        let color = HistoryPartDescriptor::Adjustment(AdjustmentKind::Color);
        let colored = edit(&|g| adjustments(&mut g.layers[0]).color.saturation = 5.0);

        // The color was undone before these.
        let same = edit(&|g| adjustments(&mut g.layers[0]).light.exposure = 1.0);
        let other = edit(&|g| adjustments(&mut g.layers[1]).light.exposure = 1.0);
        for (graph, name) in [(same, "Sky"), (other, "Face")] {
            let states = vec![start.clone(), added.clone(), colored.clone(), graph];
            assert_eq!(last_change(states), one_layer(name, vec![exposure.clone()]));
        }

        // Several changes of new layers are not called "Add".
        let both = edit(&|g| {
            adjustments(&mut g.layers[0]).light.exposure = 1.0;
            adjustments(&mut g.layers[0]).color.saturation = 5.0;
        });
        assert_eq!(
            last_change(vec![start.clone(), added.clone(), both]),
            one_layer("Sky", vec![exposure, color])
        );
        let all = edit(&|g| g.layers.iter_mut().for_each(|l| l.opacity = 0.5));
        let mut first = added.clone();
        first.layers.pop();
        assert_eq!(
            last_change(vec![start.clone(), first, added.clone(), all]),
            parts(vec![HistoryPartDescriptor::LayerChange(
                LayerChangeDescriptor::Changed
            )])
        );

        // Another layer was added after undoing the first one.
        let with = |name: &str| {
            let mut graph = start.clone();
            graph.layers.push(layer(name));
            graph
        };
        assert_eq!(
            last_change(vec![start.clone(), with("Sky"), with("Face")]),
            parts(vec![HistoryPartDescriptor::LayerChange(
                LayerChangeDescriptor::Added(vec!["Face".to_string()])
            )])
        );
    }

    #[test]
    fn test_a_layer_is_not_added_again_after_undoing_its_deletion() {
        let start = EditGraph::new(ImageId::new());
        let [added, _] = masked_layers();
        let color = |saturation: f32| {
            let mut graph = added.clone();
            adjustments(sky(&mut graph)).color.saturation = saturation;
            graph
        };
        let states = vec![start.clone(), added.clone(), color(5.0), start, color(9.0)];
        let expected = HistoryPartDescriptor::Adjustment(AdjustmentKind::Color);
        assert_eq!(last_change(states), one_layer("Sky", vec![expected]));
    }

    #[test]
    fn test_deleting_a_layer_is_called_so() {
        let mut start = EditGraph::new(ImageId::new());
        start.base.light.exposure = 1.0;
        let mut added = start.clone();
        added.layers = masked_layers()[0].layers.clone();
        let mut colored = added.clone();
        colored.base.color.saturation = 5.0;
        let mut deleted = colored.clone();
        deleted.layers.clear();
        let removed = layers(LayerChangeDescriptor::Removed(vec!["Sky".to_string()]));
        let states = vec![start.clone(), added.clone(), colored, deleted];
        assert_eq!(last_change(states), removed);
        // This is the same state as at the start.
        assert_eq!(last_change(vec![start.clone(), added, start]), removed);
    }

    #[test]
    fn test_grouping_and_ungrouping() {
        let mut single = EditGraph::new(ImageId::new());
        single.layers = vec![layer("Sky"), layer("Face")];
        let mut grouped = single.clone();
        grouped.layers = vec![Layer::group("Group", grouped.layers)];
        let name = || vec!["Group".to_string()];
        assert_eq!(
            last_change(vec![single.clone(), grouped.clone()]),
            layers(LayerChangeDescriptor::Added(name()))
        );
        assert_eq!(
            last_change(vec![single.clone(), grouped, single]),
            layers(LayerChangeDescriptor::Removed(name()))
        );
    }

    #[test]
    fn test_many_changes_of_one_layer_are_not_called_layers() {
        let mut start = EditGraph::new(ImageId::new());
        start.layers = vec![layer("Sky"), layer("Face")];
        let mut face = start.clone();
        adjustments(&mut face.layers[1]).light.exposure = 1.0;
        let mut preset = face.clone();
        let sky = adjustments(&mut preset.layers[0]);
        sky.light.exposure = 1.0;
        sky.color.saturation = 5.0;
        sky.grain.amount = 5.0;
        let expected = vec![
            HistoryPartDescriptor::LightSlider(LightSliderKind::Exposure),
            HistoryPartDescriptor::Adjustment(AdjustmentKind::Color),
            HistoryPartDescriptor::Adjustment(AdjustmentKind::Grain),
        ];
        assert_eq!(
            last_change(vec![start, face, preset]),
            one_layer("Sky", expected)
        );
    }

    #[test]
    fn test_order_after_undoing_a_color() {
        let mut flat = EditGraph::new(ImageId::new());
        flat.layers = vec![layer("Sky"), layer("Face")];
        let mut grouped = flat.clone();
        grouped.layers = vec![Layer::group("Group", grouped.layers)];
        fn inner(graph: &mut EditGraph) -> &mut Vec<Layer> {
            if graph.layers.len() == 2 {
                return &mut graph.layers;
            }
            match &mut graph.layers[0].layer_type {
                LayerType::Group { layers } => layers,
                _ => panic!("expected a group"),
            }
        }
        for start in [flat, grouped] {
            let mut colored = start.clone();
            adjustments(&mut inner(&mut colored)[0]).color.saturation = 5.0;
            let mut moved = start.clone();
            inner(&mut moved).reverse();
            assert_eq!(
                last_change(vec![start, colored, moved]),
                layers(LayerChangeDescriptor::Order)
            );
        }
    }

    #[test]
    fn test_a_group_counts_besides_the_layers_in_it() {
        let [_, before] = masked_layers();
        let mut colored = before.clone();
        adjustments(sky(&mut colored)).color.saturation = 5.0;
        let mut hidden = before.clone();
        hidden.layers[0].enabled = false;
        // The color was undone before hiding the group.
        assert_eq!(
            last_change(vec![before.clone(), colored.clone(), hidden]),
            one_layer("Group", vec![HistoryPartDescriptor::Hidden])
        );
        // Both changed in one step.
        colored.layers[0].enabled = false;
        assert_eq!(
            last_change(vec![before, colored]),
            parts(vec![HistoryPartDescriptor::LayerChange(
                LayerChangeDescriptor::Changed
            )])
        );
    }

    #[test]
    fn test_descriptor_keeps_the_author_as_a_raw_name() {
        let start = EditGraph::new(ImageId::new());
        let mut edited = start.clone();
        edited.base.light.exposure = 1.0;
        let mut entry = HistoryEntry::new(1, None, edited);
        entry.author = Some("Alice".to_string());
        let log = [HistoryEntry::new(0, None, start), entry];
        let descriptors = step_descriptors(&log);
        assert_eq!(descriptors[1].author.as_deref(), Some("Alice"));
    }
}
