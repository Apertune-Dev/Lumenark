//! Edit graph format version 4, kept only to upgrade old catalogs.
//!
//! The lens could not be corrected.

use serde_json::{Value, json};

use crate::edit_graph::EditGraph as CurrentGraph;
use crate::error::CoreError;
use crate::lens::LensCorrection;

/// Convert to the current format.
pub fn upgrade(mut graph: Value) -> Result<CurrentGraph, CoreError> {
    graph["lens"] = serde_json::to_value(LensCorrection::default())?;
    graph["version"] = json!(CurrentGraph::CURRENT_VERSION);
    Ok(serde_json::from_value(graph)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_upgrade_from_saved_json() {
        let json = r#"{
            "image_id": "6f0e4b0c-52c5-4f0e-9d58-0f1a1f3f7a11",
            "version": 4,
            "geometry": {"flipped": true, "quarter_turns": 1, "angle": 2.0,
                "center": [0.5, 0.5], "size": [0.8, 0.8]},
            "base": {
                "white_balance": {"temperature": 0.0, "tint": 0.0},
                "light": {"exposure": 1.5, "brightness": 0.0, "contrast": 0.0, "shadows": 0.0,
                    "highlights": 0.0, "whites": 0.0, "blacks": 0.0},
                "curves": {"rgb": {"points": [[0.0, 0.0], [1.0, 1.0]]},
                    "red": {"points": [[0.0, 0.0], [1.0, 1.0]]},
                    "green": {"points": [[0.0, 0.0], [1.0, 1.0]]},
                    "blue": {"points": [[0.0, 0.0], [1.0, 1.0]]}},
                "color": {"vibrance": 0.0, "saturation": 0.0}
            },
            "layers": []
        }"#;
        let graph = CurrentGraph::from_json(json).unwrap();
        assert_eq!(graph.version, CurrentGraph::CURRENT_VERSION);
        assert_eq!(graph.base.light.exposure, 1.5);
        assert_eq!(graph.geometry.angle, 2.0);
        assert!(graph.lens.is_neutral());
    }
}
