//! Edit graph format version 10, kept only to upgrade old catalogs.
//!
//! Color ranges had a single color and no smoothness. No version of the app could create them.

use serde_json::{Value, json};

use crate::edit_graph::EditGraph as CurrentGraph;
use crate::error::CoreError;

/// Convert to the current format.
pub fn upgrade(mut graph: Value) -> Result<CurrentGraph, CoreError> {
    upgrade_layers(&mut graph["layers"]);
    graph["version"] = json!(CurrentGraph::CURRENT_VERSION);
    Ok(serde_json::from_value(graph)?)
}

fn upgrade_layers(layers: &mut Value) {
    // Anything unexpected is damaged, which is reported when reading the result.
    for layer in layers.as_array_mut().into_iter().flatten() {
        if layer["layer_type"]["type"] == "group" {
            upgrade_layers(&mut layer["layer_type"]["layers"]);
        }
        let Some(components) = layer
            .pointer_mut("/mask/components")
            .and_then(Value::as_array_mut)
        else {
            continue;
        };
        for component in components {
            let shape = &mut component["shape"];
            if shape["type"] == "color_range" {
                shape["colors"] = json!([shape["color"].take()]);
                shape["smoothness"] = json!(0.0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::edit_graph::Layer;
    use crate::image_ref::ImageId;
    use crate::mask::{Mask, MaskCombine, MaskComponent, MaskShape};

    #[test]
    fn test_upgrade() {
        let mut layer = Layer::exposure(1.0);
        layer.mask = Some(Mask::new(vec![MaskComponent {
            combine: MaskCombine::Add,
            shape: MaskShape::ColorRange {
                colors: vec![[1.0, 0.5, 0.25]],
                tolerance: 0.5,
                smoothness: 0.0,
            },
        }]));
        let mut expected = CurrentGraph::new(ImageId::new());
        expected.add_layer(Layer::group("Group", vec![layer.clone()]));
        expected.add_layer(layer);

        let current = serde_json::to_string(&expected).unwrap();
        let saved = current
            .replace("\"version\":11", "\"version\":10")
            .replace("\"colors\":[[1.0,0.5,0.25]]", "\"color\":[1.0,0.5,0.25]")
            .replace(",\"smoothness\":0.0", "");
        assert!(!saved.contains("\"smoothness\"") && !saved.contains("colors"));
        assert_eq!(CurrentGraph::from_json(&saved).unwrap(), expected);
        assert_eq!(CurrentGraph::from_json(&current).unwrap(), expected);
    }
}
