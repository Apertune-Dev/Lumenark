//! Edit graph — the non-destructive edit state for an image.
//!
//! The edit graph is an ordered list of layers. Each layer applies one
//! adjustment operation. Rendering evaluates the graph from bottom to top.
//! The original image file is never modified.

use crate::image_ref::ImageId;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Unique identifier for a layer within an edit graph.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct LayerId(pub Uuid);

impl LayerId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

impl Default for LayerId {
    fn default() -> Self {
        Self::new()
    }
}

/// A single adjustment layer in the edit graph.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Layer {
    /// Unique identifier for this layer.
    pub id: LayerId,
    /// The type of adjustment this layer applies.
    pub layer_type: LayerType,
    /// Whether this layer is currently enabled.
    pub enabled: bool,
    /// Layer opacity (0.0 = invisible, 1.0 = full strength).
    pub opacity: f32,
    /// Human-readable name for this layer.
    pub name: String,
}

impl Layer {
    /// Create a new exposure adjustment layer.
    pub fn exposure(ev: f32) -> Self {
        Self {
            id: LayerId::new(),
            layer_type: LayerType::Exposure { ev },
            enabled: true,
            opacity: 1.0,
            name: "Exposure".to_string(),
        }
    }

    /// Create a new layer with a custom name.
    pub fn with_name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }
}

/// The type of adjustment a layer applies.
///
/// In Milestone 1, only Exposure is supported. Additional layer types
/// will be added in future milestones.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum LayerType {
    /// Exposure adjustment in EV (stops). Range: -2.0 to +2.0.
    Exposure { ev: f32 },
}

impl LayerType {
    /// Returns a human-readable description of this layer type.
    pub fn description(&self) -> String {
        match self {
            Self::Exposure { ev } => format!("Exposure {:+.2} EV", ev),
        }
    }
}

/// The complete non-destructive edit state for one image.
///
/// Serialized to JSON for storage in the catalog database.
/// The original image file is never modified — this graph is the
/// single source of truth for all edits.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EditGraph {
    /// The image this edit graph belongs to.
    pub image_id: ImageId,
    /// Ordered list of layers. Index 0 is the bottom layer.
    pub layers: Vec<Layer>,
    /// Version of the edit graph format (for future migrations).
    pub version: u32,
}

impl EditGraph {
    /// Current edit graph format version.
    pub const CURRENT_VERSION: u32 = 1;

    /// Create a new, empty edit graph for an image.
    pub fn new(image_id: ImageId) -> Self {
        Self {
            image_id,
            layers: Vec::new(),
            version: Self::CURRENT_VERSION,
        }
    }

    /// Add a layer to the top of the stack.
    pub fn add_layer(&mut self, layer: Layer) {
        self.layers.push(layer);
    }

    /// Remove a layer by its ID.
    pub fn remove_layer(&mut self, layer_id: LayerId) -> bool {
        if let Some(pos) = self.layers.iter().position(|l| l.id == layer_id) {
            self.layers.remove(pos);
            true
        } else {
            false
        }
    }

    /// Get a mutable reference to a layer by its ID.
    pub fn get_layer_mut(&mut self, layer_id: LayerId) -> Option<&mut Layer> {
        self.layers.iter_mut().find(|l| l.id == layer_id)
    }

    /// Get an immutable reference to a layer by its ID.
    pub fn get_layer(&self, layer_id: LayerId) -> Option<&Layer> {
        self.layers.iter().find(|l| l.id == layer_id)
    }

    /// Get the total exposure adjustment from all enabled exposure layers.
    ///
    /// Multiple exposure layers stack multiplicatively in the render pipeline,
    /// but for simple UI display we sum the EV values.
    pub fn total_exposure_ev(&self) -> f32 {
        self.layers
            .iter()
            .filter(|l| l.enabled)
            .map(|l| {
                let base = match &l.layer_type {
                    LayerType::Exposure { ev } => *ev,
                };
                base * l.opacity
            })
            .sum()
    }

    /// Set the exposure, updating the first exposure layer or adding one.
    ///
    /// Layers of other types are never touched.
    pub fn set_exposure(&mut self, new_ev: f32) {
        let existing = self
            .layers
            .iter_mut()
            .find(|l| matches!(l.layer_type, LayerType::Exposure { .. }));

        match existing {
            Some(layer) => layer.layer_type = LayerType::Exposure { ev: new_ev },
            None => self.add_layer(Layer::exposure(new_ev)),
        }
    }

    /// Check if the edit graph has any enabled layers (i.e., any edits).
    pub fn has_edits(&self) -> bool {
        self.layers.iter().any(|l| l.enabled)
    }

    /// Serialize to JSON string.
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(self)
    }

    /// Deserialize from JSON string.
    pub fn from_json(json: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_edit_graph_new() {
        let image_id = ImageId::new();
        let graph = EditGraph::new(image_id);
        assert_eq!(graph.image_id, image_id);
        assert!(graph.layers.is_empty());
        assert_eq!(graph.version, EditGraph::CURRENT_VERSION);
        assert!(!graph.has_edits());
    }

    #[test]
    fn test_add_and_remove_layer() {
        let image_id = ImageId::new();
        let mut graph = EditGraph::new(image_id);

        let layer = Layer::exposure(0.5);
        let layer_id = layer.id;
        graph.add_layer(layer);

        assert_eq!(graph.layers.len(), 1);
        assert!(graph.has_edits());

        assert!(graph.remove_layer(layer_id));
        assert!(graph.layers.is_empty());
        assert!(!graph.has_edits());
    }

    #[test]
    fn test_total_exposure_ev() {
        let image_id = ImageId::new();
        let mut graph = EditGraph::new(image_id);

        graph.add_layer(Layer::exposure(0.5));
        graph.add_layer(Layer::exposure(0.3));

        assert!((graph.total_exposure_ev() - 0.8).abs() < 0.001);
    }

    #[test]
    fn test_set_exposure_reuses_layer() {
        let mut graph = EditGraph::new(ImageId::new());
        graph.set_exposure(0.5);
        let layer_id = graph.layers[0].id;
        graph.set_exposure(-1.0);

        assert_eq!(graph.layers.len(), 1);
        assert_eq!(graph.layers[0].id, layer_id);
        assert!((graph.total_exposure_ev() + 1.0).abs() < 0.001);
    }

    #[test]
    fn test_disabled_layer_not_counted() {
        let image_id = ImageId::new();
        let mut graph = EditGraph::new(image_id);

        let mut layer = Layer::exposure(1.0);
        layer.enabled = false;
        graph.add_layer(layer);
        graph.add_layer(Layer::exposure(0.5));

        assert!((graph.total_exposure_ev() - 0.5).abs() < 0.001);
    }

    #[test]
    fn test_opacity_affects_exposure() {
        let image_id = ImageId::new();
        let mut graph = EditGraph::new(image_id);

        let mut layer = Layer::exposure(1.0);
        layer.opacity = 0.5;
        graph.add_layer(layer);

        assert!((graph.total_exposure_ev() - 0.5).abs() < 0.001);
    }

    #[test]
    fn test_json_roundtrip() {
        let image_id = ImageId::new();
        let mut graph = EditGraph::new(image_id);
        graph.add_layer(Layer::exposure(0.35).with_name("Brighten"));
        graph.add_layer(Layer::exposure(-0.15).with_name("Darken sky"));

        let json = graph.to_json().unwrap();
        let deserialized = EditGraph::from_json(&json).unwrap();

        assert_eq!(graph.image_id, deserialized.image_id);
        assert_eq!(graph.layers.len(), deserialized.layers.len());
        assert_eq!(graph.version, deserialized.version);

        for (orig, deser) in graph.layers.iter().zip(deserialized.layers.iter()) {
            assert_eq!(orig.id, deser.id);
            assert_eq!(orig.name, deser.name);
            assert_eq!(orig.enabled, deser.enabled);
            assert!((orig.opacity - deser.opacity).abs() < 0.001);
        }
    }

    #[test]
    fn test_layer_type_description() {
        let lt = LayerType::Exposure { ev: 0.5 };
        assert_eq!(lt.description(), "Exposure +0.50 EV");

        let lt = LayerType::Exposure { ev: -1.25 };
        assert_eq!(lt.description(), "Exposure -1.25 EV");
    }

    #[test]
    fn test_get_layer_mut() {
        let image_id = ImageId::new();
        let mut graph = EditGraph::new(image_id);
        let layer = Layer::exposure(0.0);
        let layer_id = layer.id;
        graph.add_layer(layer);

        if let Some(l) = graph.get_layer_mut(layer_id) {
            l.layer_type = LayerType::Exposure { ev: 1.0 };
        }

        assert!((graph.total_exposure_ev() - 1.0).abs() < 0.001);
    }
}
