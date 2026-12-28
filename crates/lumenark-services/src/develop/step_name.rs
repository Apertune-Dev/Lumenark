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
use lumenark_core::{AdjustmentKind, Adjustments, EditGraph, Layer, LayerId, Light, MaskShape};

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

/// One change within a history step, such as the exposure or the crop.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HistoryPartDescriptor {
    /// The camera profile changed.
    CameraProfile,
    /// AI noise removal changed.
    AiNoiseRemoval,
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
    /// One layer with this name changed.
    One(String),
    /// Only the order of the layers changed.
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
    let mut closest: Option<Vec<HistoryPartDescriptor>> = None;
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
        Some(parts) => HistoryChangeDescriptor::Parts(parts),
        None => HistoryChangeDescriptor::FirstEdits,
    }
}

fn changed_parts(before: &EditGraph, after: &EditGraph) -> Vec<HistoryPartDescriptor> {
    let mut parts = Vec::new();
    if before.profile != after.profile {
        parts.push(HistoryPartDescriptor::CameraProfile);
    }
    if before.ai_denoise != after.ai_denoise {
        parts.push(HistoryPartDescriptor::AiNoiseRemoval);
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
    if before.layers != after.layers && !only_followed_lens(before, after) {
        parts.push(HistoryPartDescriptor::LayerChange(layer_change(
            &before.layers,
            &after.layers,
        )));
    }
    if before.look != after.look {
        let name = after.look.as_ref().map(|look| look.name.clone());
        parts.push(HistoryPartDescriptor::Look(name));
    }
    parts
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

fn layer_change(before: &[Layer], after: &[Layer]) -> LayerChangeDescriptor {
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
    match (added.is_empty(), removed.is_empty()) {
        (false, true) => return LayerChangeDescriptor::Added(added),
        (true, false) => return LayerChangeDescriptor::Removed(removed),
        (false, false) => return LayerChangeDescriptor::Changed,
        (true, true) => {}
    }
    // Groups differ if a layer inside does, so the innermost ones say what changed.
    let is_different = |layer: &&Layer| old.get(&layer.id).is_some_and(|other| other != layer);
    let mut changed = new.values().filter(|layer| {
        is_different(layer) && !layer.children().iter().any(|child| is_different(&child))
    });
    match (changed.next(), changed.next()) {
        (Some(layer), None) => LayerChangeDescriptor::One(layer.name.clone()),
        (Some(_), Some(_)) => LayerChangeDescriptor::Changed,
        (None, _) => LayerChangeDescriptor::Order,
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

    fn parts(descriptors: Vec<HistoryPartDescriptor>) -> HistoryChangeDescriptor {
        HistoryChangeDescriptor::Parts(descriptors)
    }

    #[test]
    fn test_step_descriptors() {
        let start = EditGraph::new(ImageId::new());
        let changed = |from: &EditGraph, change: &dyn Fn(&mut EditGraph)| {
            let mut graph = from.clone();
            change(&mut graph);
            parts(changed_parts(from, &graph))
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
                LayerChangeDescriptor::One("Face".to_string())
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
