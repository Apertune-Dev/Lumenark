//! Turns an edit graph into a flat list of steps that a renderer can run.
//!
//! Every renderer runs the same plan, so layer order, grouping, and the check
//! for unsupported edits exist only here.

use std::sync::Arc;

use lumenark_core::{
    Adjustments, BlendMode, CreativeLook, EditGraph, Geometry, Layer, LayerType, LensCorrection,
    LookStyle, Mask, NoiseReduction,
};

use crate::adjust::Adjust;
use crate::ai_sharpen::Sharper;
use crate::brush::{self, Prepared};
use crate::camera_profile::Development;
use crate::color::Rgb;
use crate::color_table::ColorTable;
use crate::detail::{Defringe, Denoise, Filter, Sharpen, Skin};
use crate::effects::Effects;
use crate::error::ImageError;
use crate::glow::Glow;
use crate::hue_table::HueTable;
use crate::look::Look;
use crate::look_files;
use crate::plugin::PreparedEffect;

/// Steps to run in order for every pixel.
#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    /// What to correct before all steps.
    pub lens: LensCorrection,
    /// Which part of the photo is shown.
    pub geometry: Geometry,
    pub steps: Vec<Step>,
    /// Makes the result brighter at the end, for a high dynamic range.
    pub glow: Option<Glow>,
    /// What [`Step::AiSharpen`] needs. Without it, those steps do nothing.
    pub sharper: Option<Sharper>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Step {
    /// Apply an operation to the current color, then combine.
    Apply(Operation, Combine),
    /// Remember the current color as the backdrop of a group.
    BeginGroup,
    /// Combine the current color with the remembered backdrop.
    EndGroup(Combine),
    /// Change every pixel depending on the pixels around it.
    Filter(Filter),
    /// Use this much of the sharpness that a network found, usually from 0 to 1.
    AiSharpen(f32),
    /// Let a plugin change the current colors. Only the CPU renderer can do this.
    Effect(PreparedEffect),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Operation {
    /// Multiply linear light by a factor.
    Gain(f32),
    /// Change color and tone.
    Adjust(Arc<Adjust>),
    /// Add a vignette and grain.
    Effects(Effects),
    /// Apply the curve of a RAW photo, after which light is for a display.
    Look(Arc<Look>),
    /// Correct the colors of a camera.
    HueTable(Arc<HueTable>),
    /// Replace every color, which must be for a display. Light above white counts as white.
    ColorTable(Arc<ColorTable>),
    /// The same, but light above white stays brighter.
    BrightColorTable(Arc<ColorTable>),
    /// Mix the visible color with the same amount of another one, in linear
    /// light. Colors brighter than white count as white, so that overexposed
    /// areas get the same tint as others.
    Tint(Rgb),
}

impl From<&Adjustments> for Operation {
    /// Everything except the filters and effects.
    fn from(adjustments: &Adjustments) -> Self {
        let adjustments = &Adjustments {
            noise_reduction: Default::default(),
            skin: Default::default(),
            sharpening: Default::default(),
            vignette: Default::default(),
            grain: Default::default(),
            ..adjustments.clone()
        };
        // Much faster, and steps like this can be combined.
        if adjustments.is_only_exposure() {
            Self::Gain(adjustments.light.exposure.exp2())
        } else {
            Self::Adjust(Arc::new(Adjust::new(adjustments)))
        }
    }
}

/// How an adjusted color is combined with the color below it.
#[derive(Debug, Clone, PartialEq)]
pub struct Combine {
    pub blend_mode: BlendMode,
    pub opacity: f32,
    pub mask: Option<Mask>,
    /// What was prepared for each mask component.
    pub prepared: Vec<Prepared>,
    /// Applied to the photo that brightness and color ranges are calculated from.
    pub smoothing: Option<Filter>,
}

impl Combine {
    /// Replace the color below completely.
    pub const REPLACE: Self = Self {
        blend_mode: BlendMode::Normal,
        opacity: 1.0,
        mask: None,
        prepared: Vec::new(),
        smoothing: None,
    };

    pub fn new(blend_mode: BlendMode, opacity: f32, mask: Option<Mask>) -> Self {
        Self {
            blend_mode,
            opacity,
            prepared: mask.as_ref().map(brush::prepare).unwrap_or_default(),
            smoothing: mask.as_ref().and_then(smoothing),
            mask,
        }
    }

    pub fn is_uniform(&self) -> bool {
        self.mask.is_none() && self.blend_mode == BlendMode::Normal
    }
}

/// Noise reduction for the ranges of a mask.
fn smoothing(mask: &Mask) -> Option<Filter> {
    if !mask.has_ranges() {
        return None;
    }
    let strength = 100.0 * mask.edge_smoothness;
    let settings = NoiseReduction {
        luminance: strength,
        detail: 0.0,
        color: strength,
    };
    Denoise::new(&settings).map(Filter::Denoise)
}

impl Plan {
    /// Build the plan for a graph and the look of the photo, if it has one. Fails if it
    /// contains an unsupported edit.
    pub fn new(graph: &EditGraph, look: Option<&Arc<Look>>) -> Result<Self, ImageError> {
        Self::build(graph, look, false)
    }

    /// Like [`new`](Self::new), but without the effects, profile, and look that cannot be used. Only for previews,
    /// because the user must know about it.
    pub fn for_preview(graph: &EditGraph, look: Option<&Arc<Look>>) -> Result<Self, ImageError> {
        Self::build(graph, look, true)
    }

    fn build(
        graph: &EditGraph,
        look: Option<&Arc<Look>>,
        skips_missing: bool,
    ) -> Result<Self, ImageError> {
        let development = match look {
            None => Development::default(),
            Some(look) => match Development::new(look, &graph.profile) {
                Ok(development) => development,
                Err(_) if skips_missing => Development::standard(look),
                Err(message) => {
                    let name = graph.profile.name().to_string();
                    return Err(ImageError::LookFile { name, message });
                }
            },
        };
        let change_colors = |table| {
            let operation = Operation::HueTable(Arc::new(table));
            Step::Apply(operation, Combine::REPLACE)
        };
        let mut steps = Vec::new();
        // First, because all other steps change colors.
        let defringe = graph.lens.used_defringe();
        steps.extend(
            defringe.map(|settings| Step::Filter(Filter::Defringe(Defringe::new(&settings)))),
        );
        steps.extend(development.before.map(change_colors));
        add_adjustments(&mut steps, &graph.base, Combine::REPLACE);
        add_layers(&mut steps, &graph.layers, skips_missing)?;
        steps.extend(development.after.map(change_colors));
        if let Some(curve) = development.curve {
            steps.push(Step::Apply(Operation::Look(curve), Combine::REPLACE));
        }
        if let Some(look) = &graph.look {
            add_look(&mut steps, look, skips_missing)?;
        }
        Ok(Self {
            lens: graph.lens.clone(),
            geometry: graph.geometry,
            steps,
            glow: None,
            sharper: None,
        })
    }

    /// Change the plan so that highlights become brighter than white, for a high dynamic range.
    pub fn brighten(&mut self) {
        for step in &mut self.steps {
            let Step::Apply(operation, _) = step else {
                continue;
            };
            match operation {
                Operation::Look(look) => *look = Arc::new(look.extended()),
                Operation::ColorTable(table) => {
                    *operation = Operation::BrightColorTable(Arc::clone(table));
                }
                _ => {}
            }
        }
    }

    /// Whether the edits replace the colors of the photo with others, like black and white.
    pub fn replaces_colors(&self) -> bool {
        self.steps.iter().any(|step| match step {
            Step::Apply(Operation::ColorTable(_) | Operation::BrightColorTable(_), _) => true,
            Step::Apply(Operation::Adjust(adjust), _) => adjust.is_black_white(),
            _ => false,
        })
    }

    /// Color the area that `mask` selects, on top of all edits.
    pub fn show_mask(&mut self, mask: &Mask) {
        /// Red, in linear light.
        const COLOR: Rgb = [1.0, 0.0, 0.0];

        let combine = Combine::new(BlendMode::Normal, 1.0, Some(mask.clone()));
        self.steps
            .push(Step::Apply(Operation::Tint(COLOR), combine));
    }

    /// Whether pixels change depending on the pixels around them.
    pub fn has_filters(&self) -> bool {
        self.filters().next().is_some()
            || self.smoothings().next().is_some()
            || self.has_effects()
            || self.needs_sharper()
    }

    /// Whether it uses what a network found.
    pub fn needs_sharper(&self) -> bool {
        let is_needed = |step: &Step| matches!(step, Step::AiSharpen(_));
        self.steps.iter().any(is_needed)
    }

    /// Set what the network found. Until there is something, the photo is shown without it.
    pub fn set_sharper(&mut self, sharper: Option<Sharper>) {
        if sharper.is_none() {
            self.steps
                .retain(|step| !matches!(step, Step::AiSharpen(_)));
        }
        self.sharper = sharper;
    }

    /// Whether plugins are needed.
    pub fn has_effects(&self) -> bool {
        self.effects().next().is_some()
    }

    fn effects(&self) -> impl Iterator<Item = &PreparedEffect> {
        self.steps.iter().filter_map(|step| match step {
            Step::Effect(effect) => Some(effect),
            _ => None,
        })
    }

    /// How far away pixels can be that change a result, in a view with `step` photo pixels
    /// per pixel.
    pub fn reach(&self, step: f32) -> u32 {
        let filters: u32 = self.filters().map(|filter| filter.reach(step)).sum();
        let effects: u32 = self.effects().map(|effect| effect.reach(step)).sum();
        // These read the photo itself, not the result of other filters.
        let smoothings = self.smoothings().map(|filter| filter.reach(step));
        smoothings.fold(filters + effects, u32::max)
    }

    fn smoothings(&self) -> impl Iterator<Item = &Filter> {
        self.steps.iter().filter_map(|step| match step {
            Step::Apply(_, combine) | Step::EndGroup(combine) => combine.smoothing.as_ref(),
            Step::BeginGroup | Step::Filter(_) | Step::AiSharpen(_) | Step::Effect(_) => None,
        })
    }

    fn filters(&self) -> impl Iterator<Item = &Filter> {
        self.steps.iter().filter_map(|step| match step {
            Step::Filter(filter) => Some(filter),
            _ => None,
        })
    }

    /// Whether pixels of the result are not those of the photo at the same place.
    pub fn is_resampled(&self) -> bool {
        !self.geometry.is_neutral() || self.lens.is_warping()
    }

    /// The factor by which this plan multiplies light, if it is the same for
    /// every pixel of the whole photo. Lets renderers take a shortcut for simple edits.
    pub fn uniform_gain(&self) -> Option<f32> {
        if self.is_resampled() || self.glow.is_some() {
            return None;
        }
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
                Step::Apply(..)
                | Step::EndGroup(_)
                | Step::Filter(_)
                | Step::AiSharpen(_)
                | Step::Effect(_) => {
                    return None;
                }
            }
        }
        Some(gain)
    }
}

/// Noise is reduced before the other adjustments, which could make it stronger, and so is
/// unevenness of skin. Sharpening
/// comes after them, since they could change its strength. Grain must not be sharpened. What a network
/// found belongs to the photo, so it comes first.
fn add_adjustments(steps: &mut Vec<Step>, adjustments: &Adjustments, combine: Combine) {
    let found = adjustments.sharpening.used_ai();
    let found = found.map(|ai| Step::AiSharpen(ai.amount / 100.0));
    let denoise = Denoise::new(&adjustments.noise_reduction).map(Filter::Denoise);
    let skin = Skin::new(&adjustments.skin).map(Filter::Skin);
    let sharpen = Sharpen::new(&adjustments.sharpening).map(Filter::Sharpen);
    let effects = Effects::new(adjustments).map(Operation::Effects);
    let operation = Operation::from(adjustments);
    if found.is_none() && denoise.is_none() && skin.is_none() && sharpen.is_none() {
        // A single operation needs no group.
        let single = match effects {
            None => Some(operation.clone()),
            Some(_) if operation == Operation::Gain(1.0) => effects.clone(),
            Some(_) => None,
        };
        if let Some(operation) = single {
            steps.push(Step::Apply(operation, combine));
            return;
        }
    }
    // A group combines the result of all steps with what is below.
    let is_group = combine != Combine::REPLACE;
    if is_group {
        steps.push(Step::BeginGroup);
    }
    steps.extend(found);
    steps.extend(denoise.into_iter().chain(skin).map(Step::Filter));
    if operation != Operation::Gain(1.0) {
        steps.push(Step::Apply(operation, Combine::REPLACE));
    }
    steps.extend(sharpen.map(Step::Filter));
    steps.extend(effects.map(|effects| Step::Apply(effects, Combine::REPLACE)));
    if is_group {
        steps.push(Step::EndGroup(combine));
    }
}

fn add_look(
    steps: &mut Vec<Step>,
    look: &CreativeLook,
    skips_missing: bool,
) -> Result<(), ImageError> {
    let opacity = (look.amount / 100.0).clamp(0.0, 1.0);
    if opacity <= 0.0 {
        return Ok(());
    }
    let combine = Combine::new(BlendMode::Normal, opacity, None);
    match &look.style {
        LookStyle::Adjustments(adjustments) => add_adjustments(steps, adjustments, combine),
        LookStyle::Table { file } => match look_files::table(file) {
            Ok(table) => steps.push(Step::Apply(Operation::ColorTable(table), combine)),
            Err(_) if skips_missing => {}
            Err(message) => {
                let name = look.name.clone();
                return Err(ImageError::LookFile { name, message });
            }
        },
    }
    Ok(())
}

fn add_layers(
    steps: &mut Vec<Step>,
    layers: &[Layer],
    skips_missing: bool,
) -> Result<(), ImageError> {
    for layer in layers {
        if !layer.enabled || layer.opacity <= 0.0 {
            continue;
        }

        let combine = Combine::new(layer.blend_mode, layer.opacity.min(1.0), layer.mask.clone());
        match &layer.layer_type {
            LayerType::Adjustments(adjustments) => {
                add_adjustments(steps, adjustments, combine);
            }
            LayerType::Group { layers } => {
                steps.push(Step::BeginGroup);
                add_layers(steps, layers, skips_missing)?;
                steps.push(Step::EndGroup(combine));
            }
            LayerType::Effect(effect) => {
                let effect = match PreparedEffect::new(effect) {
                    Ok(effect) => effect,
                    Err(_) if skips_missing => continue,
                    Err(e) => return Err(e),
                };
                steps.push(Step::BeginGroup);
                steps.push(Step::Effect(effect));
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

        let plan = Plan::new(&graph(vec![disabled, transparent]), None).unwrap();
        assert_eq!(plan.steps.len(), 1); // only the base
    }

    #[test]
    fn test_effects_are_combined_with_other_adjustments() {
        let mut layer = Layer::exposure(0.0);
        if let LayerType::Adjustments(adjustments) = &mut layer.layer_type {
            adjustments.grain.amount = 20.0;
        }
        let steps = |layer: &Layer| Plan::new(&graph(vec![layer.clone()]), None).unwrap().steps;
        assert!(matches!(
            steps(&layer)[1..],
            [Step::Apply(Operation::Effects(_), _)]
        ));
        if let LayerType::Adjustments(adjustments) = &mut layer.layer_type {
            adjustments.light.exposure = 1.0;
        }
        layer.opacity = 0.5;
        assert!(matches!(
            steps(&layer)[1..],
            [
                Step::BeginGroup,
                Step::Apply(Operation::Gain(2.0), _),
                Step::Apply(Operation::Effects(_), _),
                Step::EndGroup(_),
            ]
        ));
    }

    #[test]
    fn test_groups_are_flattened_in_order() {
        let group = Layer::group("Group", vec![Layer::exposure(1.0)]);
        let plan = Plan::new(&graph(vec![group, Layer::exposure(2.0)]), None).unwrap();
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
        graph.base.light.exposure = 1.0;
        // Base 2x, the group turns that into 8x, half of each is 5x.
        assert_eq!(Plan::new(&graph, None).unwrap().uniform_gain(), Some(5.0));

        graph.layers[0].blend_mode = BlendMode::Multiply;
        assert_eq!(Plan::new(&graph, None).unwrap().uniform_gain(), None);
    }

    #[test]
    fn test_only_ranges_are_smoothed() {
        let mut mask = Mask::new(vec![]);
        mask.edge_smoothness = 0.3;
        let plan = |mask: &Mask| {
            let mut layer = Layer::exposure(1.0);
            layer.mask = Some(mask.clone());
            Plan::new(&graph(vec![Layer::group("Group", vec![layer])]), None).unwrap()
        };
        assert!(!plan(&mask).has_filters());
        mask.components.push(lumenark_core::MaskComponent {
            combine: lumenark_core::MaskCombine::Add,
            shape: lumenark_core::MaskShape::LuminanceRange {
                min: 0.0,
                max: 0.5,
                smoothness: 0.0,
            },
        });
        assert!(plan(&mask).has_filters());
        assert!(plan(&mask).reach(1.0) > 0);
    }

    #[test]
    fn test_shown_mask_is_visible_on_overexposed_areas() {
        let mut graph = graph(vec![]);
        graph.base.light.exposure = 4.0;
        let mut plan = Plan::new(&graph, None).unwrap();
        let mut everything = Mask::new(vec![]);
        everything.inverted = true;
        plan.show_mask(&everything);
        let white = image::RgbaImage::from_pixel(1, 1, image::Rgba([255; 4]));
        let view = crate::View::full([1, 1]);
        let shown =
            crate::cpu::render_plan(&crate::source::Source::new(white), &plan, view).unwrap();
        let shown = shown.to_rgba8();
        assert_eq!(shown.get_pixel(0, 0).0, [255, 188, 188, 255]);
    }
}
