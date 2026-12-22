//! Turns an edit graph into a flat list of steps that a renderer can run.
//!
//! Every renderer runs the same plan, so layer order, grouping, and the check
//! for unsupported edits exist only here.

use lumenark_core::{BlendMode, EditGraph, Layer, LayerType, Mask};

use crate::error::ImageError;

/// Steps to run in order for every pixel.
#[derive(Debug, PartialEq)]
pub struct Plan {
    pub steps: Vec<Step>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Step {
    /// Apply an operation to the current color, then combine.
    Apply(Operation, Combine),
    /// Remember the current color as the backdrop of a group.
    BeginGroup,
    /// Combine the current color with the remembered backdrop.
    EndGroup(Combine),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Operation {
    /// Multiply linear light by a factor.
    Gain(f32),
}

/// How an adjusted color is combined with the color below it.
#[derive(Debug, Clone, PartialEq)]
pub struct Combine {
    pub blend_mode: BlendMode,
    pub opacity: f32,
    pub mask: Option<Mask>,
}

impl Combine {
    /// Replace the color below completely.
    pub const REPLACE: Self = Self {
        blend_mode: BlendMode::Normal,
        opacity: 1.0,
        mask: None,
    };

    pub fn is_uniform(&self) -> bool {
        self.mask.is_none() && self.blend_mode == BlendMode::Normal
    }
}

impl Plan {
    /// Build the plan for a graph. Fails if it contains an unsupported edit.
    pub fn new(graph: &EditGraph) -> Result<Self, ImageError> {
        let base = Operation::Gain(graph.base.exposure.exp2());
        let mut steps = vec![Step::Apply(base, Combine::REPLACE)];
        add_layers(&mut steps, &graph.layers)?;
        Ok(Self { steps })
    }

    /// The factor by which this plan multiplies light, if it is the same for
    /// every pixel. Lets renderers take a shortcut for simple edits.
    pub fn uniform_gain(&self) -> Option<f32> {
        let mut gain = 1.0;
        let mut backdrops = Vec::new();
        for step in &self.steps {
            match step {
                Step::Apply(Operation::Gain(factor), combine) if combine.is_uniform() => {
                    gain *= 1.0 + (factor - 1.0) * combine.opacity;
                }
                Step::BeginGroup => backdrops.push(gain),
                Step::EndGroup(combine) if combine.is_uniform() => {
                    let below = backdrops.pop()?;
                    gain = below + (gain - below) * combine.opacity;
                }
                Step::Apply(..) | Step::EndGroup(_) => return None,
            }
        }
        Some(gain)
    }
}

fn add_layers(steps: &mut Vec<Step>, layers: &[Layer]) -> Result<(), ImageError> {
    for layer in layers {
        if !layer.enabled || layer.opacity <= 0.0 {
            continue;
        }
        if layer.mask.as_ref().is_some_and(|m| m.edge_smoothness > 0.0) {
            return Err(ImageError::UnsupportedEdit(format!(
                "mask edge smoothing (layer \"{}\")",
                layer.name
            )));
        }

        let combine = Combine {
            blend_mode: layer.blend_mode,
            opacity: layer.opacity.min(1.0),
            mask: layer.mask.clone(),
        };
        match &layer.layer_type {
            LayerType::Exposure { ev } => {
                steps.push(Step::Apply(Operation::Gain(ev.exp2()), combine));
            }
            LayerType::Group { layers } => {
                steps.push(Step::BeginGroup);
                add_layers(steps, layers)?;
                steps.push(Step::EndGroup(combine));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use lumenark_core::ImageId;

    fn graph(layers: Vec<Layer>) -> EditGraph {
        let mut graph = EditGraph::new(ImageId::new());
        graph.layers = layers;
        graph
    }

    #[test]
    fn test_invisible_layers_are_dropped() {
        let mut disabled = Layer::exposure(1.0);
        disabled.enabled = false;
        let mut transparent = Layer::exposure(1.0);
        transparent.opacity = 0.0;

        let plan = Plan::new(&graph(vec![disabled, transparent])).unwrap();
        assert_eq!(plan.steps.len(), 1); // only the base
    }

    #[test]
    fn test_groups_are_flattened_in_order() {
        let group = Layer::group("Group", vec![Layer::exposure(1.0)]);
        let plan = Plan::new(&graph(vec![group, Layer::exposure(2.0)])).unwrap();
        assert!(matches!(
            plan.steps[1..],
            [
                Step::BeginGroup,
                Step::Apply(Operation::Gain(2.0), _),
                Step::EndGroup(_),
                Step::Apply(Operation::Gain(4.0), _),
            ]
        ));
    }

    #[test]
    fn test_uniform_gain() {
        let mut group = Layer::group("Group", vec![Layer::exposure(2.0)]);
        group.opacity = 0.5;
        let mut graph = graph(vec![group]);
        graph.base.exposure = 1.0;
        // Base 2x, the group turns that into 8x, half of each is 5x.
        assert_eq!(Plan::new(&graph).unwrap().uniform_gain(), Some(5.0));

        graph.layers[0].blend_mode = BlendMode::Multiply;
        assert_eq!(Plan::new(&graph).unwrap().uniform_gain(), None);
    }

    #[test]
    fn test_edge_smoothing_is_reported_even_inside_groups() {
        let mut layer = Layer::exposure(1.0);
        let mut mask = Mask::new(vec![]);
        mask.edge_smoothness = 0.3;
        layer.mask = Some(mask);

        let result = Plan::new(&graph(vec![Layer::group("Group", vec![layer])]));
        assert!(matches!(result, Err(ImageError::UnsupportedEdit(_))));
    }
}
