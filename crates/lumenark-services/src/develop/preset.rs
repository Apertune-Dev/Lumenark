//! Develop presets and copy/paste of adjustments between photos.

use lumenark_catalog::Catalog;
use lumenark_core::{AdjustmentKind, Adjustments, CreativeLook, EditGraph};
use serde::{Deserialize, Serialize};

use crate::error::ServiceError;
use crate::preset_store::{Preset, PresetStore};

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
    /// The look, if there was one. Missing in presets that were saved before looks existed.
    #[serde(default)]
    pub look: Option<CreativeLook>,
}

impl CopiedAdjustments {
    /// Copy the look and all categories from an edit graph's base that were edited. What a RAW
    /// photo started with depends on its ISO value, so it is not for others.
    pub fn from_graph(graph: &EditGraph) -> Option<Self> {
        let categories = graph.edited_categories();
        if categories.is_empty() && graph.look.is_none() {
            return None;
        }
        Some(Self {
            adjustments: graph.base.selective_copy(&categories),
            categories,
            look: graph.look.clone(),
        })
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
            look: None,
        })
    }

    /// How many different things this contains.
    pub fn count(&self) -> usize {
        self.categories.len() + usize::from(self.look.is_some())
    }

    /// Paste onto an edit graph's base. Only the copied categories change, and the look if
    /// there was one.
    pub fn paste_to_graph(&self, graph: &mut EditGraph) {
        graph
            .base
            .apply_selective(&self.adjustments, &self.categories);
        if self.look.is_some() {
            graph.look.clone_from(&self.look);
        }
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
    /// The look, if there was one. Missing in presets that were saved before looks existed.
    #[serde(default)]
    pub look: Option<CreativeLook>,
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
            look: copied.look,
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
            look: copied.look,
        })
    }

    /// The adjustments of this preset, ready to paste.
    pub fn to_copied(&self) -> CopiedAdjustments {
        CopiedAdjustments {
            categories: self.categories.clone(),
            adjustments: self.adjustments.clone(),
            look: self.look.clone(),
        }
    }

    /// Apply this preset to an edit graph's base.
    /// Only the preset's categories are modified.
    pub fn apply_to_graph(&self, graph: &mut EditGraph) {
        graph
            .base
            .apply_selective(&self.adjustments, &self.categories);
        if self.look.is_some() {
            graph.look.clone_from(&self.look);
        }
    }
}

impl Preset for DevelopPreset {
    fn name(&self) -> &str {
        &self.name
    }

    fn set_name(&mut self, name: String) {
        self.name = name;
    }
}

/// Rename a preset, also in the projects that use it. Returns `false` if the new name is taken or
/// the preset does not exist.
pub fn rename_develop_preset(
    presets: &mut PresetStore<DevelopPreset>,
    catalog: Option<&Catalog>,
    old_name: &str,
    new_name: &str,
) -> Result<bool, ServiceError> {
    if !presets.rename(old_name, new_name) {
        return Ok(false);
    }
    presets.save()?;
    if let Some(catalog) = catalog {
        catalog.rename_develop_preset(old_name, new_name)?;
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::PresetStore;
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
        assert!(saved[0].as_object_mut().unwrap().remove("look").is_some());
        std::fs::write(&path, saved.to_string()).unwrap();
        assert_eq!(PresetStore::<DevelopPreset>::load(path).presets(), [preset]);
    }

    #[test]
    fn test_copy_look() {
        let mut source = EditGraph::new(ImageId::new());
        source.look = lumenark_core::LookGroup::Film.looks().pop();
        let copied = CopiedAdjustments::from_graph(&source).unwrap();
        assert_eq!(copied.count(), 1);
        let mut target = graph_with_edits();
        copied.paste_to_graph(&mut target);
        assert_eq!(target.look, source.look);
        assert_eq!(target.base.color.saturation, 40.0);

        // Photos keep their look if the copied photo had none.
        let copied = CopiedAdjustments::from_graph(&graph_with_edits()).unwrap();
        copied.paste_to_graph(&mut target);
        assert_eq!(target.look, source.look);

        let preset = DevelopPreset::from_graph("Look".into(), &source).unwrap();
        let mut target = EditGraph::new(ImageId::new());
        preset.apply_to_graph(&mut target);
        assert_eq!(target.look, source.look);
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

        let mut store = PresetStore::<DevelopPreset>::load(path.clone());
        assert!(store.presets().is_empty());

        let graph = graph_with_edits();
        let preset = DevelopPreset::from_graph("Warm".to_string(), &graph).unwrap();
        store.upsert(preset);
        store.save().unwrap();

        let loaded = PresetStore::<DevelopPreset>::load(path);
        assert_eq!(loaded.presets().len(), 1);
        assert_eq!(loaded.presets()[0].name, "Warm");
        assert_eq!(loaded.presets()[0].categories.len(), 3);
    }

    #[test]
    fn test_preset_store_upsert_replaces() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("presets.json");
        let mut store = PresetStore::<DevelopPreset>::load(path);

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
        let mut store = PresetStore::<DevelopPreset>::load(path);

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

        let store = PresetStore::<DevelopPreset>::load(path);
        assert!(store.presets().is_empty());
    }
}
