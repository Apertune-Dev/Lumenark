//! Edit graph format version 6, kept only to upgrade old catalogs.
//!
//! Single colors could not be changed, and tones not be colored.

use serde_json::{Value, json};

use crate::color_grade::{ColorGrading, ColorMixer};
use crate::edit_graph::EditGraph as CurrentGraph;
use crate::edit_graph_v5::for_all_adjustments;
use crate::error::CoreError;

/// Convert to the current format.
pub fn upgrade(mut graph: Value) -> Result<CurrentGraph, CoreError> {
    let mixer = serde_json::to_value(ColorMixer::default())?;
    let grading = serde_json::to_value(ColorGrading::default())?;
    for_all_adjustments(&mut graph, &|adjustments| {
        adjustments["mixer"] = mixer.clone();
        adjustments["grading"] = grading.clone();
    });
    graph["version"] = json!(CurrentGraph::CURRENT_VERSION);
    Ok(serde_json::from_value(graph)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adjustments::Adjustments;
    use crate::edit_graph::LayerType;

    #[test]
    fn test_upgrade_from_saved_json() {
        let adjustments = r#"
            "noise_reduction": {"luminance": 0.0, "detail": 50.0, "color": 0.0},
            "white_balance": {"temperature": 0.0, "tint": 0.0},
            "light": {"exposure": 0.0, "brightness": 0.0, "contrast": 0.0, "shadows": 0.0,
                "highlights": 0.0, "whites": 0.0, "blacks": 0.0},
            "curves": {"rgb": {"points": [[0.0, 0.0], [1.0, 1.0]]},
                "red": {"points": [[0.0, 0.0], [1.0, 1.0]]},
                "green": {"points": [[0.0, 0.0], [1.0, 1.0]]},
                "blue": {"points": [[0.0, 0.0], [1.0, 1.0]]}},
            "color": {"vibrance": 0.0, "saturation": 0.0},
            "sharpening": {"amount": 40.0, "radius": 1.0, "threshold": 20.0}"#;
        let json = format!(
            r#"{{
            "image_id": "6f0e4b0c-52c5-4f0e-9d58-0f1a1f3f7a11", "version": 6,
            "lens": {{"is_enabled": true, "profile": null, "distortion_amount": 100.0,
                "vignetting_amount": 100.0, "corrects_fringes": true,
                "manual": {{"distortion": 0.0, "corners": 0.0, "red_cyan": 0.0,
                    "blue_yellow": 0.0}}}},
            "geometry": {{"flipped": false, "quarter_turns": 0, "angle": 0.0,
                "center": [0.5, 0.5], "size": [1.0, 1.0]}},
            "base": {{{adjustments}}},
            "layers": [{{"id": "8f1c1b0e-3c1e-4b53-9d0a-0d8f6a1b2c3d", "name": "Sharper",
                "layer_type": {{"type": "adjustments", {adjustments}}},
                "enabled": true, "opacity": 1.0, "blend_mode": "normal", "mask": null,
                "color_tag": null}}]
        }}"#
        );
        let graph = CurrentGraph::from_json(&json).unwrap();
        assert_eq!(graph.version, CurrentGraph::CURRENT_VERSION);
        let mut expected = Adjustments::default();
        expected.sharpening.amount = 40.0;
        assert_eq!(graph.base, expected);
        assert_eq!(
            graph.layers[0].layer_type,
            LayerType::Adjustments(expected.clone())
        );
        assert_eq!(
            CurrentGraph::from_json(&graph.to_json().unwrap()).unwrap(),
            graph
        );
    }
}
