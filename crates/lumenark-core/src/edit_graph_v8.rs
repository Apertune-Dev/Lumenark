//! Edit graph format version 8, kept only to upgrade old catalogs.
//!
//! The perspective could not be corrected.

use serde_json::{Value, json};

use crate::edit_graph::EditGraph as CurrentGraph;
use crate::error::CoreError;
use crate::perspective::Perspective;

/// Convert to the current format.
pub fn upgrade(mut graph: Value) -> Result<CurrentGraph, CoreError> {
    graph["geometry"]["perspective"] = serde_json::to_value(Perspective::default())?;
    graph["version"] = json!(CurrentGraph::CURRENT_VERSION);
    Ok(serde_json::from_value(graph)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::image_ref::ImageId;

    #[test]
    fn test_upgrade() {
        let mut expected = CurrentGraph::new(ImageId::new());
        expected.geometry.angle = 2.0;
        let mut saved = serde_json::to_value(&expected).unwrap();
        // Everything else is the same as in version 8.
        let geometry = saved["geometry"].as_object_mut().unwrap();
        geometry.remove("perspective").unwrap();
        saved["version"] = json!(8);
        let graph = CurrentGraph::from_json(&saved.to_string()).unwrap();
        assert_eq!(graph, expected);

        expected.geometry.perspective.vertical = 25.0;
        let restored = CurrentGraph::from_json(&expected.to_json().unwrap()).unwrap();
        assert_eq!(restored, expected);
    }
}
