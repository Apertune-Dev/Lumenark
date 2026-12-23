//! Edit graph format version 9, kept only to upgrade old catalogs.
//!
//! Photos could not be black and white, and had no vignette or grain.

use serde_json::{Value, json};

use crate::color_grade::BlackWhite;
use crate::edit_graph::EditGraph as CurrentGraph;
use crate::edit_graph_v5::for_all_adjustments;
use crate::effects::{Grain, Vignette};
use crate::error::CoreError;

/// Convert to the current format.
pub fn upgrade(mut graph: Value) -> Result<CurrentGraph, CoreError> {
    let black_white = serde_json::to_value(BlackWhite::default())?;
    let vignette = serde_json::to_value(Vignette::default())?;
    let grain = serde_json::to_value(Grain::default())?;
    for_all_adjustments(&mut graph, &|adjustments| {
        adjustments["black_white"] = black_white.clone();
        adjustments["vignette"] = vignette.clone();
        adjustments["grain"] = grain.clone();
    });
    graph["version"] = json!(CurrentGraph::CURRENT_VERSION);
    Ok(serde_json::from_value(graph)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::edit_graph::{Layer, LayerType};
    use crate::image_ref::ImageId;

    #[test]
    fn test_upgrade() {
        let mut expected = CurrentGraph::new(ImageId::new());
        expected.base.light.contrast = 12.0;
        expected.add_layer(Layer::group("Group", vec![Layer::exposure(1.0)]));
        let mut saved = serde_json::to_value(&expected).unwrap();
        // Everything else is the same as in version 9.
        for_all_adjustments(&mut saved, &|adjustments| {
            let adjustments = adjustments.as_object_mut().unwrap();
            for name in ["black_white", "vignette", "grain"] {
                adjustments.remove(name).unwrap();
            }
        });
        saved["version"] = json!(9);
        let graph = CurrentGraph::from_json(&saved.to_string()).unwrap();
        assert_eq!(graph, expected);

        if let LayerType::Adjustments(adjustments) = &mut Layer::exposure(0.0).layer_type {
            adjustments.black_white.enabled = true;
            expected.base = adjustments.clone();
        }
        let restored = CurrentGraph::from_json(&expected.to_json().unwrap()).unwrap();
        assert_eq!(restored, expected);
    }
}
