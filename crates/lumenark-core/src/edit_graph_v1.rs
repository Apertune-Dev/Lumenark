//! Edit graph format version 1 (Milestone 1), kept only to upgrade old catalogs.

use serde::Deserialize;

use crate::edit_graph::EditGraph as CurrentGraph;
use crate::image_ref::ImageId;

#[derive(Deserialize)]
pub struct EditGraph {
    image_id: ImageId,
    layers: Vec<Layer>,
}

#[derive(Deserialize)]
struct Layer {
    layer_type: LayerType,
    enabled: bool,
    opacity: f32,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum LayerType {
    Exposure { ev: f32 },
}

impl EditGraph {
    /// Convert to the current format.
    ///
    /// Version 1 rendered the opacity-weighted sum of all enabled exposure
    /// layers, and the app only ever created one. That sum becomes the base exposure.
    pub fn upgrade(self) -> CurrentGraph {
        let mut graph = CurrentGraph::new(self.image_id);
        graph.base.light.exposure = self
            .layers
            .iter()
            .filter(|layer| layer.enabled)
            .map(|layer| match layer.layer_type {
                LayerType::Exposure { ev } => ev * layer.opacity,
            })
            .sum();
        graph
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_upgrade_from_saved_json() {
        let json = r#"{
            "image_id": "6f1c1b0e-3c1e-4b53-9d0a-0d8f6a1b2c3d",
            "layers": [
                {"id": "7f1c1b0e-3c1e-4b53-9d0a-0d8f6a1b2c3d", "name": "Exposure",
                 "layer_type": {"type": "exposure", "ev": 1.5}, "enabled": true, "opacity": 1.0},
                {"id": "8f1c1b0e-3c1e-4b53-9d0a-0d8f6a1b2c3d", "name": "Off",
                 "layer_type": {"type": "exposure", "ev": 1.0}, "enabled": false, "opacity": 1.0}
            ],
            "version": 1
        }"#;

        let graph = CurrentGraph::from_json(json).unwrap();
        assert_eq!(graph.version, CurrentGraph::CURRENT_VERSION);
        assert_eq!(graph.base.light.exposure, 1.5);
        assert!(graph.layers.is_empty());
    }
}
