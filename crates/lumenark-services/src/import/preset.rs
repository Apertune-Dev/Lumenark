//! Edits and keywords that photos get while they are imported.

use lumenark_core::CustomTemplateId;
use serde::{Deserialize, Serialize};

use crate::develop::preset::{CopiedAdjustments, DevelopPreset};
use crate::error::ServiceError;
use crate::preset_store::{Preset, PresetStore};

/// The edits that new photos start with.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StartingEdits {
    #[default]
    None,
    /// A develop preset with this name.
    Preset(String),
    /// Those of the previous photo. Only for watched folders.
    Previous,
}

impl StartingEdits {
    /// The adjustments that are known before the import. Fails if the preset does not exist.
    pub fn adjustments(
        &self,
        presets: &PresetStore<DevelopPreset>,
    ) -> Result<Option<CopiedAdjustments>, ServiceError> {
        let Self::Preset(name) = self else {
            return Ok(None);
        };
        let preset = presets.find(name);
        let preset = preset.ok_or_else(|| ServiceError::PresetMissing(name.clone()))?;
        Ok(Some(preset.to_copied()))
    }
}

/// A named choice for imports.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportPreset {
    pub name: String,
    pub edits: StartingEdits,
    /// As the user typed them, see [`parse_keywords`].
    pub keywords: String,
    /// Fills in custom fields. Another library does not have it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_template: Option<CustomTemplateId>,
}

impl Preset for ImportPreset {
    fn name(&self) -> &str {
        &self.name
    }

    fn set_name(&mut self, name: String) {
        self.name = name;
    }
}

/// Read keywords that are separated by commas, like `Client X, Places/Italy`. Each has the names of
/// the keywords that contain it, starting at the top level.
pub fn parse_keywords(text: &str) -> Vec<Vec<String>> {
    let mut keywords = Vec::new();
    for keyword in text.split([',', ';', '\n']) {
        let names = keyword.split('/').map(str::trim);
        let names = names.filter(|name| !name.is_empty()).map(String::from);
        let names: Vec<_> = names.collect();
        if !names.is_empty() && !keywords.contains(&names) {
            keywords.push(names);
        }
    }
    keywords
}

#[cfg(test)]
mod tests {
    use lumenark_core::{AdjustmentKind, Adjustments};

    use super::*;

    #[test]
    fn test_parse_keywords() {
        let expected: [&[&str]; 3] = [&["Client X"], &["Places", "Italy"], &["b"]];
        let text = " Client X,Places / Italy,, b; b,/ ,";
        assert_eq!(parse_keywords(text), expected);
        assert!(parse_keywords("").is_empty());
    }

    #[test]
    fn test_starting_edits() {
        let dir = tempfile::tempdir().unwrap();
        let mut presets = PresetStore::load(dir.path().join("presets.json"));
        let warm = StartingEdits::Preset("Warm".into());
        let missing = warm.adjustments(&presets);
        assert!(matches!(missing, Err(ServiceError::PresetMissing(_))));
        presets.upsert(DevelopPreset {
            name: "Warm".into(),
            categories: vec![AdjustmentKind::Light],
            adjustments: Adjustments::default(),
            look: None,
        });
        assert!(warm.adjustments(&presets).unwrap().is_some());
        for edits in [StartingEdits::None, StartingEdits::Previous] {
            assert!(edits.adjustments(&presets).unwrap().is_none());
        }
    }

    #[test]
    fn test_presets_are_saved() {
        let path = tempfile::tempdir().unwrap().path().join("a/import.json");
        let mut store = PresetStore::load(path.clone());
        for edits in [StartingEdits::Previous, StartingEdits::Preset("B".into())] {
            store.upsert(ImportPreset {
                name: format!("{edits:?}"),
                edits,
                keywords: "a, b/c".into(),
                custom_template: Some(CustomTemplateId::new()),
            });
        }
        store.save().unwrap();
        let loaded = PresetStore::<ImportPreset>::load(path);
        assert_eq!(loaded.presets(), store.presets());
    }

    #[test]
    fn test_presets_of_older_versions_have_no_template() {
        let old = r#"{"name":"A","edits":"none","keywords":"a"}"#;
        let preset: ImportPreset = serde_json::from_str(old).unwrap();
        assert_eq!(preset.custom_template, None);
        assert_eq!(serde_json::to_string(&preset).unwrap(), old);
    }
}
