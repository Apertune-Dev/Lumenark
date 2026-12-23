//! Develop presets and copy/paste of adjustments between photos.

use std::io::ErrorKind;
use std::path::PathBuf;

use lumenark_core::{AdjustmentKind, Adjustments, EditGraph};
use serde::{Deserialize, Serialize};
use tracing::warn;

/// Adjustments copied from a photo, ready to paste elsewhere.
///
/// Held in app memory as an internal clipboard. Structurally the same as
/// a [`DevelopPreset`] without the name.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CopiedAdjustments {
    /// Which categories were copied.
    pub categories: Vec<AdjustmentKind>,
    /// The copied values. Categories not in `categories` are neutral.
    pub adjustments: Adjustments,
}

impl CopiedAdjustments {
    /// Copy all non-neutral categories from an edit graph's base.
    pub fn from_graph(graph: &EditGraph) -> Option<Self> {
        Self::from_adjustments(&graph.base, graph.base.non_neutral_categories())
    }

    /// Copy specific categories from a set of adjustments.
    pub fn from_adjustments(
        adjustments: &Adjustments,
        categories: Vec<AdjustmentKind>,
    ) -> Option<Self> {
        if categories.is_empty() {
            return None;
        }
        Some(Self {
            adjustments: adjustments.selective_copy(&categories),
            categories,
        })
    }

    /// Paste onto an edit graph's base. Only the copied categories change.
    pub fn paste_to_graph(&self, graph: &mut EditGraph) {
        graph
            .base
            .apply_selective(&self.adjustments, &self.categories);
    }
}

/// A named, reusable set of develop adjustments.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DevelopPreset {
    /// Display name, unique among presets.
    pub name: String,
    /// Which adjustment categories this preset captures.
    pub categories: Vec<AdjustmentKind>,
    /// The captured values. Categories not in `categories` are neutral.
    pub adjustments: Adjustments,
}

impl DevelopPreset {
    /// Create a preset from the current state of an edit graph.
    ///
    /// Captures all non-neutral categories. Returns `None` if the graph
    /// has no edits to save.
    pub fn from_graph(name: String, graph: &EditGraph) -> Option<Self> {
        let copied = CopiedAdjustments::from_graph(graph)?;
        Some(Self {
            name,
            categories: copied.categories,
            adjustments: copied.adjustments,
        })
    }

    /// Create a preset from specific categories of an edit graph.
    pub fn from_graph_selective(
        name: String,
        graph: &EditGraph,
        categories: Vec<AdjustmentKind>,
    ) -> Option<Self> {
        let copied = CopiedAdjustments::from_adjustments(&graph.base, categories)?;
        Some(Self {
            name,
            categories: copied.categories,
            adjustments: copied.adjustments,
        })
    }

    /// Apply this preset to an edit graph's base.
    /// Only the preset's categories are modified.
    pub fn apply_to_graph(&self, graph: &mut EditGraph) {
        graph
            .base
            .apply_selective(&self.adjustments, &self.categories);
    }
}

/// Persistent storage for develop presets.
///
/// Presets are stored as a JSON file, following the same pattern as
/// [`SettingsFile`](crate::settings). Damaged files are treated as empty.
pub struct PresetStore {
    path: PathBuf,
    presets: Vec<DevelopPreset>,
}

impl PresetStore {
    /// Read presets from `path`. Uses an empty list if the file does not
    /// exist or is damaged.
    pub fn load(path: PathBuf) -> Self {
        let presets = match std::fs::read_to_string(&path) {
            Ok(content) => serde_json::from_str(&content).unwrap_or_else(|e| {
                warn!(error = %e, "Preset file is damaged, using empty list");
                Vec::new()
            }),
            Err(e) if e.kind() == ErrorKind::NotFound => Vec::new(),
            Err(e) => {
                warn!(error = %e, "Failed to read presets");
                Vec::new()
            }
        };
        Self { path, presets }
    }

    /// Write presets to disk.
    pub fn save(&self) -> std::io::Result<()> {
        if let Some(folder) = self.path.parent() {
            std::fs::create_dir_all(folder)?;
        }
        let content = serde_json::to_string_pretty(&self.presets)?;
        std::fs::write(&self.path, content)
    }

    /// All presets, in insertion order.
    pub fn presets(&self) -> &[DevelopPreset] {
        &self.presets
    }

    /// Find a preset by name.
    pub fn find(&self, name: &str) -> Option<&DevelopPreset> {
        self.presets.iter().find(|p| p.name == name)
    }

    /// Add or replace a preset with the same name.
    pub fn upsert(&mut self, preset: DevelopPreset) {
        if let Some(existing) = self.presets.iter_mut().find(|p| p.name == preset.name) {
            *existing = preset;
        } else {
            self.presets.push(preset);
        }
    }

    /// Remove a preset by name. Returns whether it existed.
    pub fn remove(&mut self, name: &str) -> bool {
        let before = self.presets.len();
        self.presets.retain(|p| p.name != name);
        self.presets.len() < before
    }

    /// Rename a preset. Returns `false` if the old name was not found or
    /// the new name is already taken.
    pub fn rename(&mut self, old_name: &str, new_name: &str) -> bool {
        if self.find(new_name).is_some() {
            return false;
        }
        let Some(preset) = self.presets.iter_mut().find(|p| p.name == old_name) else {
            return false;
        };
        preset.name = new_name.to_string();
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lumenark_core::{ImageId, MixerColor};

    fn graph_with_edits() -> EditGraph {
        let mut graph = EditGraph::new(ImageId::new());
        graph.base.light.exposure = 1.5;
        graph.base.color.saturation = 40.0;
        graph.base.white_balance.temperature = 10.0;
        graph
    }

    #[test]
    fn test_presets_without_newer_settings_are_kept() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("presets.json");
        let preset = DevelopPreset::from_graph("Old".into(), &graph_with_edits()).unwrap();
        let mut saved = serde_json::to_value([&preset]).unwrap();
        let adjustments = saved[0]["adjustments"].as_object_mut().unwrap();
        // Added after presets.
        for name in ["mixer", "grading"] {
            assert!(adjustments.remove(name).is_some());
        }
        std::fs::write(&path, saved.to_string()).unwrap();
        assert_eq!(PresetStore::load(path).presets(), [preset]);
    }

    #[test]
    fn test_copy_mixer_and_grading() {
        let mut source = EditGraph::new(ImageId::new());
        source.base.mixer.get_mut(MixerColor::Blue).luminance = -30.0;
        source.base.grading.shadows.saturation = 20.0;
        let copied = CopiedAdjustments::from_graph(&source).unwrap();
        assert_eq!(
            copied.categories,
            [AdjustmentKind::Mixer, AdjustmentKind::Grading]
        );
        let mut target = graph_with_edits();
        copied.paste_to_graph(&mut target);
        assert_eq!(target.base.mixer, source.base.mixer);
        assert_eq!(target.base.grading, source.base.grading);
        assert_eq!(target.base.color.saturation, 40.0);
    }

    #[test]
    fn test_copy_all_non_neutral() {
        let graph = graph_with_edits();
        let copied = CopiedAdjustments::from_graph(&graph).unwrap();
        assert_eq!(copied.categories.len(), 3);
        assert!(copied.categories.contains(&AdjustmentKind::Light));
        assert!(copied.categories.contains(&AdjustmentKind::Color));
        assert!(copied.categories.contains(&AdjustmentKind::WhiteBalance));
    }

    #[test]
    fn test_copy_neutral_graph_returns_none() {
        let graph = EditGraph::new(ImageId::new());
        assert!(CopiedAdjustments::from_graph(&graph).is_none());
    }

    #[test]
    fn test_paste_only_affects_copied_categories() {
        let source = graph_with_edits();
        let copied = CopiedAdjustments::from_graph(&source).unwrap();

        let mut target = EditGraph::new(ImageId::new());
        target.base.light.exposure = -1.0;
        target.base.sharpening.amount = 50.0;

        copied.paste_to_graph(&mut target);
        assert_eq!(target.base.light.exposure, 1.5, "pasted");
        assert_eq!(target.base.color.saturation, 40.0, "pasted");
        assert_eq!(
            target.base.sharpening.amount, 50.0,
            "not in clipboard, kept"
        );
    }

    #[test]
    fn test_partial_copy_and_paste() {
        let source = graph_with_edits();
        let copied =
            CopiedAdjustments::from_adjustments(&source.base, vec![AdjustmentKind::Color]).unwrap();
        assert_eq!(copied.categories, vec![AdjustmentKind::Color]);

        let mut target = EditGraph::new(ImageId::new());
        target.base.light.exposure = -1.0;
        copied.paste_to_graph(&mut target);
        assert_eq!(target.base.color.saturation, 40.0, "pasted");
        assert_eq!(target.base.light.exposure, -1.0, "not copied, kept");
    }

    #[test]
    fn test_preset_from_graph_and_apply() {
        let source = graph_with_edits();
        let preset = DevelopPreset::from_graph("Test".to_string(), &source).unwrap();
        assert_eq!(preset.name, "Test");
        assert_eq!(preset.categories.len(), 3);

        let mut target = EditGraph::new(ImageId::new());
        preset.apply_to_graph(&mut target);
        assert_eq!(target.base.light.exposure, 1.5);
        assert_eq!(target.base.color.saturation, 40.0);
    }

    #[test]
    fn test_preset_store_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("presets.json");

        let mut store = PresetStore::load(path.clone());
        assert!(store.presets().is_empty());

        let graph = graph_with_edits();
        let preset = DevelopPreset::from_graph("Warm".to_string(), &graph).unwrap();
        store.upsert(preset);
        store.save().unwrap();

        let loaded = PresetStore::load(path);
        assert_eq!(loaded.presets().len(), 1);
        assert_eq!(loaded.presets()[0].name, "Warm");
        assert_eq!(loaded.presets()[0].categories.len(), 3);
    }

    #[test]
    fn test_preset_store_upsert_replaces() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("presets.json");
        let mut store = PresetStore::load(path);

        let graph = graph_with_edits();
        store.upsert(DevelopPreset::from_graph("A".to_string(), &graph).unwrap());

        let mut graph2 = EditGraph::new(ImageId::new());
        graph2.base.light.exposure = 3.0;
        store.upsert(DevelopPreset::from_graph("A".to_string(), &graph2).unwrap());

        assert_eq!(store.presets().len(), 1, "replaced, not duplicated");
        assert_eq!(store.presets()[0].adjustments.light.exposure, 3.0);
    }

    #[test]
    fn test_preset_store_remove_and_rename() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("presets.json");
        let mut store = PresetStore::load(path);

        let graph = graph_with_edits();
        store.upsert(DevelopPreset::from_graph("A".to_string(), &graph).unwrap());
        store.upsert(DevelopPreset::from_graph("B".to_string(), &graph).unwrap());

        assert!(store.rename("A", "C"));
        assert!(store.find("C").is_some());
        assert!(store.find("A").is_none());
        assert!(!store.rename("C", "B"), "name already taken");

        assert!(store.remove("B"));
        assert!(!store.remove("B"), "already gone");
        assert_eq!(store.presets().len(), 1);
    }

    #[test]
    fn test_preset_store_damaged_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("presets.json");
        std::fs::write(&path, "not json").unwrap();

        let store = PresetStore::load(path);
        assert!(store.presets().is_empty());
    }
}
