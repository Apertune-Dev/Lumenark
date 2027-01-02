//! Validated develop commands for a photo that is not open in a UI session.
//!
//! The command is applied to the catalog graph and saved through the same
//! history mechanism as other closed-photo edit workflows. Frontends must not
//! replace this with a raw edit-graph update.

use lumenark_catalog::Catalog;
use lumenark_core::{
    Adjustments, AiDenoise, AiSharpening, BlendMode, EditGraph, Enlargement, ImageId, Layer,
    LayerId, LayerType, Mask, Sharpening,
};

use crate::develop::edit_copy::change_edit_graph_with_outcome;
use crate::develop::validation::{validate_edit_graph, validate_unit};
use crate::error::ServiceError;

/// A new adjustment layer requested by a frontend.
#[derive(Debug, Clone)]
pub struct NewLayer {
    pub name: String,
    pub adjustments: Adjustments,
    pub mask: Option<Mask>,
    pub enabled: bool,
    pub opacity: f32,
    pub blend_mode: BlendMode,
}

impl Default for NewLayer {
    fn default() -> Self {
        Self {
            name: "Adjustment".to_string(),
            adjustments: Adjustments::default(),
            mask: None,
            enabled: true,
            opacity: 1.0,
            blend_mode: BlendMode::Normal,
        }
    }
}

/// One typed layer property change.
#[derive(Debug, Clone)]
pub enum LayerParameter {
    Name(String),
    Enabled(bool),
    Opacity(f32),
    BlendMode(BlendMode),
    /// Replace the complete adjustment value. Frontends merging a patch must
    /// merge it with the current value before constructing this variant.
    Adjustments(Box<Adjustments>),
}

/// A develop operation on a closed catalog graph.
#[derive(Debug, Clone)]
pub enum DevelopCommand {
    AddLayer(Box<NewLayer>),
    SetLayerParameter {
        layer_id: LayerId,
        parameter: LayerParameter,
    },
    /// Remove this much of the noise with the network that is part of the app, from 0 to 100. `None` turns it off.
    /// The network runs when the photo is shown or exported.
    SetAiDenoise(Option<f32>),
    /// Sharpen the whole photo or the content of a layer this much with the network that is part of the app, from 0 to 100.
    /// `None` turns it off. The network runs when the photo is shown or exported.
    SetAiSharpening {
        layer: Option<LayerId>,
        amount: Option<f32>,
    },
    /// Enlarge the result of all edits this many times with the network that is part of the app, from 2 to 4. `None`
    /// turns it off. The network runs when the photo is exported, printed, or shown closely.
    SetEnlargement(Option<u32>),
}

/// The commit result and any layer created directly by the command.
#[derive(Debug, Clone, Copy)]
pub struct DevelopCommandOutcome {
    pub changed: bool,
    pub catalog_changed: bool,
    pub layer_id: Option<LayerId>,
}

/// Apply one command and save it as at most one history step.
///
/// Returns `false` when the resulting graph is identical to the current one.
/// A photo that is open in the app notices this, see [`ImageSession::read_others`].
///
/// [`ImageSession::read_others`]: crate::ImageSession::read_others
pub fn apply_develop_command(
    catalog: &Catalog,
    image_id: ImageId,
    command: DevelopCommand,
) -> Result<bool, ServiceError> {
    apply_develop_command_detailed(catalog, image_id, command).map(|outcome| outcome.changed)
}

/// Detailed variant that returns a created layer ID without a post-commit read.
pub fn apply_develop_command_detailed(
    catalog: &Catalog,
    image_id: ImageId,
    command: DevelopCommand,
) -> Result<DevelopCommandOutcome, ServiceError> {
    let (commit, layer_id) = change_edit_graph_with_outcome(catalog, image_id, move |graph| {
        let layer_id = match command {
            DevelopCommand::AddLayer(new) => {
                let layer = make_layer(*new)?;
                let id = layer.id;
                graph.add_layer(layer);
                Some(id)
            }
            DevelopCommand::SetLayerParameter {
                layer_id,
                parameter,
            } => {
                set_parameter(graph, layer_id, parameter)?;
                None
            }
            DevelopCommand::SetAiDenoise(amount) => {
                // A photo keeps its network when the app gets a better one.
                let network = graph
                    .ai_denoise
                    .map_or(AiDenoise::NETWORK, |old| old.network);
                graph.ai_denoise = amount.map(|amount| AiDenoise { amount, network });
                None
            }
            DevelopCommand::SetAiSharpening { layer, amount } => {
                let start = match layer {
                    None => graph.start.sharpening,
                    Some(_) => Sharpening::default(),
                };
                let adjustments = match layer {
                    None => &mut graph.base,
                    Some(id) => match graph.layer_mut(id).map(|layer| &mut layer.layer_type) {
                        Some(LayerType::Adjustments(adjustments)) => adjustments,
                        _ => return Err(ServiceError::LayerNotFound(id)),
                    },
                };
                let sharpening = &mut adjustments.sharpening;
                let network = sharpening
                    .ai
                    .map_or(AiSharpening::NETWORK, |old| old.network);
                sharpening.set_ai(
                    amount.map(|amount| AiSharpening { amount, network }),
                    &start,
                );
                None
            }
            DevelopCommand::SetEnlargement(times) => {
                let network = graph
                    .enlargement
                    .map_or(Enlargement::NETWORK, |old| old.network);
                graph.enlargement = times.map(|times| Enlargement { times, network });
                None
            }
        };
        validate_edit_graph(graph)?;
        Ok(layer_id)
    })?;
    Ok(DevelopCommandOutcome {
        changed: commit.graph_changed,
        catalog_changed: commit.catalog_changed,
        layer_id,
    })
}

/// Add a layer with a mask that the app found, if the edits of the photo pass a check. Frontends cannot give such a
/// mask themselves, because nothing would show that it belongs to the photo.
pub(super) fn add_layer_with_mask(
    catalog: &Catalog,
    image_id: ImageId,
    layer: Layer,
    check: impl FnOnce(&EditGraph) -> Result<(), ServiceError>,
) -> Result<DevelopCommandOutcome, ServiceError> {
    let (commit, layer_id) = change_edit_graph_with_outcome(catalog, image_id, move |graph| {
        check(graph)?;
        let id = layer.id;
        graph.add_layer(layer);
        validate_edit_graph(graph)?;
        Ok(id)
    })?;
    Ok(DevelopCommandOutcome {
        changed: commit.graph_changed,
        catalog_changed: commit.catalog_changed,
        layer_id: Some(layer_id),
    })
}

pub(super) fn make_layer(new: NewLayer) -> Result<Layer, ServiceError> {
    let name = new.name.trim();
    if name.is_empty() {
        return Err(invalid("a layer name cannot be empty"));
    }
    validate_unit("layer opacity", new.opacity)?;
    if let Some(mask) = &new.mask {
        validate_mask(mask, false)?;
    }
    validate_adjustments(&new.adjustments)?;
    let mut layer = Layer::adjustments(name, new.adjustments);
    layer.enabled = new.enabled;
    layer.opacity = new.opacity;
    layer.blend_mode = new.blend_mode;
    layer.mask = new.mask;
    Ok(layer)
}

fn set_parameter(
    graph: &mut EditGraph,
    layer_id: LayerId,
    parameter: LayerParameter,
) -> Result<(), ServiceError> {
    let layer = graph
        .layer_mut(layer_id)
        .ok_or(ServiceError::LayerNotFound(layer_id))?;
    match parameter {
        LayerParameter::Name(name) => {
            let name = name.trim();
            if name.is_empty() {
                return Err(invalid("a layer name cannot be empty"));
            }
            layer.name = name.to_string();
        }
        LayerParameter::Enabled(enabled) => layer.enabled = enabled,
        LayerParameter::Opacity(opacity) => {
            validate_unit("layer opacity", opacity)?;
            layer.opacity = opacity;
        }
        LayerParameter::BlendMode(mode) => layer.blend_mode = mode,
        LayerParameter::Adjustments(adjustments) => {
            validate_adjustments(&adjustments)?;
            let LayerType::Adjustments(current) = &mut layer.layer_type else {
                return Err(invalid(
                    "adjustments can only be set on an adjustment layer",
                ));
            };
            *current = *adjustments;
        }
    }
    Ok(())
}

fn validate_adjustments(adjustments: &Adjustments) -> Result<(), ServiceError> {
    crate::develop::validation::validate_adjustments(adjustments)
}

fn validate_mask(mask: &Mask, allow_subject: bool) -> Result<(), ServiceError> {
    crate::develop::validation::validate_mask(mask, allow_subject)
}

fn invalid(message: impl Into<String>) -> ServiceError {
    ServiceError::InvalidParameter(message.into())
}

#[cfg(test)]
mod tests {
    use lumenark_core::{ImageFormat, ImageRef, MaskCombine, MaskComponent, MaskShape};

    use super::*;
    use crate::develop::history::History;

    fn catalog_with_photo() -> (Catalog, ImageId) {
        let catalog = Catalog::in_memory().unwrap();
        let image = ImageRef::new(
            "/photos/a.jpg".into(),
            60,
            40,
            ImageFormat::Jpeg,
            String::new(),
        );
        let id = image.id;
        catalog.insert_image(&image).unwrap();
        (catalog, id)
    }

    #[test]
    fn add_layer_saves_one_history_step() {
        let (catalog, id) = catalog_with_photo();
        let changed = apply_develop_command(
            &catalog,
            id,
            DevelopCommand::AddLayer(Box::new(NewLayer {
                name: "Exposure".into(),
                adjustments: Adjustments::with_exposure(1.0),
                ..NewLayer::default()
            })),
        )
        .unwrap();
        assert!(changed);
        let (_, graph) = catalog.get_image(id).unwrap();
        assert_eq!(graph.layers.len(), 1);
        assert_eq!(graph.layers[0].name, "Exposure");
        let history = History::load_from(&catalog, id, &graph).unwrap();
        assert_eq!(history.log().len(), 2);
    }

    #[test]
    fn set_parameter_validates_and_preserves_history() {
        let (catalog, id) = catalog_with_photo();
        apply_develop_command(&catalog, id, DevelopCommand::AddLayer(Box::default())).unwrap();
        let (_, graph) = catalog.get_image(id).unwrap();
        let layer_id = graph.layers[0].id;
        let result = apply_develop_command(
            &catalog,
            id,
            DevelopCommand::SetLayerParameter {
                layer_id,
                parameter: LayerParameter::Opacity(2.0),
            },
        );
        assert!(result.is_err());
        let (_, unchanged) = catalog.get_image(id).unwrap();
        assert_eq!(unchanged, graph);

        apply_develop_command(
            &catalog,
            id,
            DevelopCommand::SetLayerParameter {
                layer_id,
                parameter: LayerParameter::Opacity(0.5),
            },
        )
        .unwrap();
        let (_, changed) = catalog.get_image(id).unwrap();
        assert_eq!(changed.layers[0].opacity, 0.5);
        assert_eq!(
            History::load_from(&catalog, id, &changed)
                .unwrap()
                .log()
                .len(),
            3
        );
    }

    #[test]
    fn test_ai_noise_removal() {
        let (catalog, id) = catalog_with_photo();
        let set =
            |amount| apply_develop_command(&catalog, id, DevelopCommand::SetAiDenoise(amount));
        let current = || catalog.get_image(id).unwrap().1.ai_denoise;
        assert!(set(Some(60.0)).unwrap());
        assert_eq!(current().unwrap().amount, 60.0);
        assert!(!set(Some(60.0)).unwrap());
        assert!(set(Some(101.0)).is_err());
        assert_eq!(current().unwrap().amount, 60.0);
        assert!(set(None).unwrap());
        assert_eq!(current(), None);
        assert_eq!(catalog.list_history(id).unwrap().len(), 3);
    }

    #[test]
    fn test_enlargement() {
        let (catalog, id) = catalog_with_photo();
        let set =
            |times| apply_develop_command(&catalog, id, DevelopCommand::SetEnlargement(times));
        let current = || catalog.get_image(id).unwrap().1.enlargement;
        assert!(set(Some(3)).unwrap());
        assert!(!set(Some(3)).unwrap());
        assert!(set(Some(1)).is_err());
        assert!(set(Some(5)).is_err());
        assert_eq!(current().unwrap().times, 3);
        let copied = crate::develop::copy_edits(&catalog, id).unwrap().unwrap();
        assert_eq!((copied.count(), copied.enlargement), (1, current()));
        assert!(set(None).unwrap());
        assert_eq!(current(), None);
    }

    #[test]
    fn rejects_ai_masks_before_mutating() {
        let (catalog, id) = catalog_with_photo();
        let mask = Mask::new(vec![MaskComponent {
            combine: MaskCombine::Add,
            shape: MaskShape::AiSky {
                model: "model".into(),
            },
        }]);
        let result = apply_develop_command(
            &catalog,
            id,
            DevelopCommand::AddLayer(Box::new(NewLayer {
                mask: Some(mask),
                ..NewLayer::default()
            })),
        );
        assert!(result.is_err());
        let (_, graph) = catalog.get_image(id).unwrap();
        assert_eq!(graph, EditGraph::new(id));
    }
}
