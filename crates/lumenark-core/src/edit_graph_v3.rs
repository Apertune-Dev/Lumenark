//! Edit graph format version 3 (Milestone 7 and later), kept only to upgrade old catalogs.
//!
//! Layers had only the adjustments that were added to them; the others were `null` or
//! missing. Photos could not be cropped.

use serde_json::{Value, json};

use crate::adjustments::Adjustments;
use crate::edit_graph::EditGraph as CurrentGraph;
use crate::error::CoreError;
use crate::geometry::Geometry;

/// Convert to the current format.
pub fn upgrade(mut graph: Value) -> Result<CurrentGraph, CoreError> {
    graph["geometry"] = serde_json::to_value(Geometry::default())?;
    graph["version"] = json!(CurrentGraph::CURRENT_VERSION);
    let neutral = serde_json::to_value(Adjustments::default())?;
    upgrade_layers(&mut graph["layers"], &neutral);
    Ok(serde_json::from_value(graph)?)
}

fn upgrade_layers(layers: &mut Value, neutral: &Value) {
    for layer in layers.as_array_mut().into_iter().flatten() {
        let layer_type = &mut layer["layer_type"];
        if layer_type["type"] == "adjustments" {
            for (name, value) in neutral.as_object().into_iter().flatten() {
                if layer_type[name].is_null() {
                    layer_type[name] = value.clone();
                }
            }
        } else {
            upgrade_layers(&mut layer_type["layers"], neutral);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adjustments::Light;
    use crate::edit_graph::LayerType;

    #[test]
    fn test_upgrade_from_saved_json() {
        let light = r#"{"exposure": 0.0, "brightness": 0.0, "contrast": 0.0, "shadows": 30.0,
            "highlights": 0.0, "whites": 0.0, "blacks": 0.0}"#;
        let curve = r#"{"points": [[0.0, 0.0], [1.0, 1.0]]}"#;
        let json = format!(
            r#"{{
            "image_id": "6f1c1b0e-3c1e-4b53-9d0a-0d8f6a1b2c3d", "version": 3,
            "base": {{"white_balance": {{"temperature": 5.0, "tint": 0.0}}, "light": {light},
                "curves": {{"rgb": {curve}, "red": {curve}, "green": {curve}, "blue": {curve}}},
                "color": {{"vibrance": 0.0, "saturation": 0.0}}}},
            "layers": [{{"id": "7f1c1b0e-3c1e-4b53-9d0a-0d8f6a1b2c3d", "name": "Group",
                "layer_type": {{"type": "group", "layers": [
                    {{"id": "8f1c1b0e-3c1e-4b53-9d0a-0d8f6a1b2c3d", "name": "Light",
                    "layer_type": {{"type": "adjustments", "white_balance": null,
                        "light": {light}, "curves": null, "color": null}},
                    "enabled": true, "opacity": 1.0, "blend_mode": "normal", "mask": null,
                    "color_tag": null}}]}},
                "enabled": true, "opacity": 1.0, "blend_mode": "normal", "mask": null,
                "color_tag": null}}]
        }}"#
        );
        let graph = CurrentGraph::from_json(&json).unwrap();
        assert_eq!(graph.version, CurrentGraph::CURRENT_VERSION);
        assert!(graph.geometry.is_neutral());
        assert_eq!(graph.base.white_balance.temperature, 5.0);
        let expected = Adjustments {
            light: Light {
                shadows: 30.0,
                ..Light::default()
            },
            ..Adjustments::default()
        };
        let layer = &graph.layers[0].children()[0];
        assert_eq!(layer.layer_type, LayerType::Adjustments(expected));
    }
}
