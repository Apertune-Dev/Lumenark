//! Edit graph format version 7, kept only to upgrade old catalogs.
//!
//! Small areas could not be repaired.

use serde_json::{Value, json};

use crate::edit_graph::EditGraph as CurrentGraph;
use crate::error::CoreError;

/// Convert to the current format.
pub fn upgrade(mut graph: Value) -> Result<CurrentGraph, CoreError> {
    graph["repairs"] = json!([]);
    graph["version"] = json!(CurrentGraph::CURRENT_VERSION);
    Ok(serde_json::from_value(graph)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::image_ref::ImageId;
    use crate::repair::{Repair, RepairKind};

    #[test]
    fn test_upgrade() {
        let mut expected = CurrentGraph::new(ImageId::new());
        expected.base.light.contrast = 20.0;
        let mut saved = serde_json::to_value(&expected).unwrap();
        // Everything else is the same as in version 7.
        saved.as_object_mut().unwrap().remove("repairs").unwrap();
        saved["version"] = json!(7);
        let graph = CurrentGraph::from_json(&saved.to_string()).unwrap();
        assert_eq!(graph, expected);
    }

    #[test]
    fn test_repairs_are_saved() {
        let mut graph = CurrentGraph::new(ImageId::new());
        graph.repairs.push(Repair {
            kind: RepairKind::Clone,
            points: vec![[0.5, 0.25]],
            radius: 0.02,
            softness: 0.5,
            offset: [0.1, -0.1],
        });
        let restored = CurrentGraph::from_json(&graph.to_json().unwrap()).unwrap();
        assert_eq!(restored, graph);
    }
}
