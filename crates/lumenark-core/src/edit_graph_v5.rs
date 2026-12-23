//! Edit graph format version 5, kept only to upgrade old catalogs.
//!
//! Noise could not be reduced, and photos not be sharpened.

use serde_json::{Value, json};

use crate::adjustments::{NoiseReduction, Sharpening};
use crate::error::CoreError;

/// Convert to version 6.
pub fn upgrade(mut graph: Value) -> Result<Value, CoreError> {
    let noise_reduction = serde_json::to_value(NoiseReduction::default())?;
    let sharpening = serde_json::to_value(Sharpening::default())?;
    for_all_adjustments(&mut graph, &|adjustments| {
        adjustments["noise_reduction"] = noise_reduction.clone();
        adjustments["sharpening"] = sharpening.clone();
    });
    graph["version"] = json!(6);
    Ok(graph)
}

/// Change the adjustments of the background and of every layer.
pub fn for_all_adjustments(graph: &mut Value, change: &impl Fn(&mut Value)) {
    // Anything else is damaged, which is reported when reading the result.
    if graph["base"].is_object() {
        change(&mut graph["base"]);
    }
    change_layers(&mut graph["layers"], change);
}

fn change_layers(layers: &mut Value, change: &impl Fn(&mut Value)) {
    for layer in layers.as_array_mut().into_iter().flatten() {
        let layer_type = &mut layer["layer_type"];
        if layer_type["type"] == "adjustments" {
            change(layer_type);
        } else {
            change_layers(&mut layer_type["layers"], change);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::adjustments::Adjustments;
    use crate::edit_graph::{EditGraph as CurrentGraph, LayerType};

    #[test]
    fn test_upgrade_from_saved_json() {
        let adjustments = r#"
            "white_balance": {"temperature": 0.0, "tint": 0.0},
            "light": {"exposure": 1.5, "brightness": 0.0, "contrast": 0.0, "shadows": 0.0,
                "highlights": 0.0, "whites": 0.0, "blacks": 0.0},
            "curves": {"rgb": {"points": [[0.0, 0.0], [1.0, 1.0]]},
                "red": {"points": [[0.0, 0.0], [1.0, 1.0]]},
                "green": {"points": [[0.0, 0.0], [1.0, 1.0]]},
                "blue": {"points": [[0.0, 0.0], [1.0, 1.0]]}},
            "color": {"vibrance": 0.0, "saturation": 0.0}"#;
        let rest = r#""enabled": true, "opacity": 1.0, "blend_mode": "normal", "mask": null,
            "color_tag": null"#;
        let json = format!(
            r#"{{
            "image_id": "6f0e4b0c-52c5-4f0e-9d58-0f1a1f3f7a11", "version": 5,
            "lens": {{"is_enabled": true, "profile": null, "distortion_amount": 100.0,
                "vignetting_amount": 100.0, "corrects_fringes": true,
                "manual": {{"distortion": 7.0, "corners": 0.0, "red_cyan": 0.0,
                    "blue_yellow": 0.0}}}},
            "geometry": {{"flipped": false, "quarter_turns": 0, "angle": 0.0,
                "center": [0.5, 0.5], "size": [1.0, 1.0]}},
            "base": {{{adjustments}}},
            "layers": [{{"id": "7f1c1b0e-3c1e-4b53-9d0a-0d8f6a1b2c3d", "name": "Group",
                "layer_type": {{"type": "group", "layers": [
                    {{"id": "8f1c1b0e-3c1e-4b53-9d0a-0d8f6a1b2c3d", "name": "Light",
                    "layer_type": {{"type": "adjustments", {adjustments}}}, {rest}}}]}},
                {rest}}}]
        }}"#
        );
        let graph = CurrentGraph::from_json(&json).unwrap();
        assert_eq!(graph.version, CurrentGraph::CURRENT_VERSION);
        assert_eq!(graph.lens.manual.distortion, 7.0);
        let expected = Adjustments::with_exposure(1.5);
        assert_eq!(graph.base, expected);
        let layer = &graph.layers[0].children()[0];
        assert_eq!(layer.layer_type, LayerType::Adjustments(expected));
    }
}
