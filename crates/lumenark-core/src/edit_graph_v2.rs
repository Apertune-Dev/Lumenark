//! Edit graph format version 2 (Milestones 2 to 6), kept only to upgrade old catalogs.
//!
//! Exposure was the only adjustment, stored as `{"type": "exposure", "ev": 1.0}`
//! in layers and as `{"exposure": 1.0}` in the base.

use serde_json::{Value, json};

use crate::adjustments::{Adjustments, Light};
use crate::edit_graph::EditGraph as CurrentGraph;
use crate::error::CoreError;

/// Convert to the current format.
pub fn upgrade(mut graph: Value) -> Result<CurrentGraph, CoreError> {
    let mut base = serde_json::to_value(Adjustments::default())?;
    base["light"] = light(&graph["base"]["exposure"])?;
    graph["base"] = base;
    graph["version"] = json!(CurrentGraph::CURRENT_VERSION);
    upgrade_layers(&mut graph["layers"])?;
    Ok(serde_json::from_value(graph)?)
}

fn upgrade_layers(layers: &mut Value) -> Result<(), CoreError> {
    for layer in layers.as_array_mut().into_iter().flatten() {
        let layer_type = &mut layer["layer_type"];
        if layer_type["type"] == "exposure" {
            *layer_type = json!({
                "type": "adjustments",
                "light": light(&layer_type["ev"])?,
            });
        } else {
            upgrade_layers(&mut layer_type["layers"])?;
        }
    }
    Ok(())
}

/// Neutral light with the given exposure. An invalid one stays invalid, so that
/// reading the result fails instead of losing the edit.
fn light(exposure: &Value) -> Result<Value, CoreError> {
    let mut light = serde_json::to_value(Light::default())?;
    light["exposure"] = exposure.clone();
    Ok(light)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adjustments::LayerAdjustments;
    use crate::edit_graph::{Layer, LayerType};

    fn saved(base: &str) -> String {
        format!(
            r#"{{
            "image_id": "6f1c1b0e-3c1e-4b53-9d0a-0d8f6a1b2c3d",
            "version": 2,
            "base": {base},
            "layers": [
                {{"id": "7f1c1b0e-3c1e-4b53-9d0a-0d8f6a1b2c3d", "name": "Sky",
                 "layer_type": {{"type": "group", "layers": [
                    {{"id": "8f1c1b0e-3c1e-4b53-9d0a-0d8f6a1b2c3d", "name": "Darker",
                     "layer_type": {{"type": "exposure", "ev": -1.5}}, "enabled": false,
                     "opacity": 0.5, "blend_mode": "soft_light", "mask": null,
                     "color_tag": "blue"}}
                 ]}}, "enabled": true, "opacity": 1.0, "blend_mode": "normal",
                 "mask": null, "color_tag": null}}
            ]
        }}"#
        )
    }

    #[test]
    fn test_upgrade_from_saved_json() {
        let graph = CurrentGraph::from_json(&saved(r#"{"exposure": 0.5}"#)).unwrap();
        assert_eq!(graph.version, CurrentGraph::CURRENT_VERSION);
        assert_eq!(graph.base, Adjustments::with_exposure(0.5));

        let layer: &Layer = &graph.layers[0].children()[0];
        assert_eq!(
            layer.layer_type,
            LayerType::Adjustments(LayerAdjustments::with_exposure(-1.5))
        );
        assert_eq!(layer.name, "Darker");
        assert_eq!(layer.opacity, 0.5);
        assert!(!layer.enabled);
    }

    #[test]
    fn test_damaged_graph_is_an_error() {
        assert!(CurrentGraph::from_json(&saved(r#"{"exposure": null}"#)).is_err());
        assert!(CurrentGraph::from_json(&saved("{}")).is_err());
        assert!(CurrentGraph::from_json(r#"{"version": 2}"#).is_err());
    }
}
