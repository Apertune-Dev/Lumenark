//! Named presets that are saved in a file.

use std::collections::HashSet;
use std::io::ErrorKind;
use std::path::PathBuf;

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use tracing::warn;

/// Something with a name that is unique among others of its kind.
pub trait Preset: Serialize + DeserializeOwned {
    fn name(&self) -> &str;
    fn set_name(&mut self, name: String);
}

#[derive(Debug, thiserror::Error)]
pub enum PresetStoreError {
    #[error("cannot read presets: {0}")]
    Io(#[from] std::io::Error),
    #[error("cannot decode presets: {0}")]
    Json(#[from] serde_json::Error),
    #[error("invalid preset configuration: {0}")]
    Invalid(String),
}

/// Persistent storage for presets of one kind.
///
/// Presets are stored as a JSON file, following the same pattern as
/// [`SettingsFile`](crate::settings). Damaged files are treated as empty.
pub struct PresetStore<P> {
    path: PathBuf,
    presets: Vec<P>,
}

impl<P: Preset> PresetStore<P> {
    /// An empty in-memory store for frontends that have no preset file.
    pub fn empty() -> Self {
        Self {
            path: PathBuf::new(),
            presets: Vec::new(),
        }
    }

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

    /// Read presets strictly for security-sensitive headless frontends.
    /// Unlike [`Self::load`], every I/O/JSON error is returned, unknown fields
    /// are rejected recursively, and empty or duplicate names are invalid.
    /// A missing file is an empty store.
    pub fn load_strict(path: PathBuf) -> Result<Self, PresetStoreError> {
        let content = match std::fs::read_to_string(&path) {
            Ok(content) => content,
            Err(error) if error.kind() == ErrorKind::NotFound => {
                return Ok(Self {
                    path,
                    presets: Vec::new(),
                });
            }
            Err(error) => return Err(error.into()),
        };
        let values: Vec<Value> = serde_json::from_str(&content)?;
        let mut presets = Vec::with_capacity(values.len());
        let mut names = HashSet::with_capacity(values.len());
        for (index, value) in values.into_iter().enumerate() {
            let preset: P = serde_json::from_value(value.clone())?;
            let normalized = serde_json::to_value(&preset)?;
            ensure_known_keys(&normalized, &value, &format!("preset[{index}]"))?;
            let name = preset.name();
            if name.trim().is_empty() || name.trim() != name {
                return Err(PresetStoreError::Invalid(format!(
                    "preset[{index}] has an empty or untrimmed name"
                )));
            }
            if !names.insert(name.to_string()) {
                return Err(PresetStoreError::Invalid(format!(
                    "duplicate preset name {name:?}"
                )));
            }
            presets.push(preset);
        }
        Ok(Self { path, presets })
    }

    /// Write presets to disk.
    pub fn save(&self) -> std::io::Result<()> {
        if self.path.as_os_str().is_empty() {
            return Err(std::io::Error::new(
                ErrorKind::InvalidInput,
                "an in-memory preset store has no output path",
            ));
        }
        if let Some(folder) = self.path.parent() {
            std::fs::create_dir_all(folder)?;
        }
        let content = serde_json::to_string_pretty(&self.presets)?;
        std::fs::write(&self.path, content)
    }

    /// All presets, in insertion order.
    pub fn presets(&self) -> &[P] {
        &self.presets
    }

    /// Find a preset by name.
    pub fn find(&self, name: &str) -> Option<&P> {
        self.presets.iter().find(|p| p.name() == name)
    }

    /// Add or replace a preset with the same name.
    pub fn upsert(&mut self, preset: P) {
        if let Some(existing) = self.presets.iter_mut().find(|p| p.name() == preset.name()) {
            *existing = preset;
        } else {
            self.presets.push(preset);
        }
    }

    /// Remove a preset by name. Returns whether it existed.
    pub fn remove(&mut self, name: &str) -> bool {
        let before = self.presets.len();
        self.presets.retain(|p| p.name() != name);
        self.presets.len() < before
    }

    /// Rename a preset. Returns `false` if the old name was not found or
    /// the new name is already taken.
    pub fn rename(&mut self, old_name: &str, new_name: &str) -> bool {
        if self.find(new_name).is_some() {
            return false;
        }
        let Some(preset) = self.presets.iter_mut().find(|p| p.name() == old_name) else {
            return false;
        };
        preset.set_name(new_name.to_string());
        true
    }
}

fn ensure_known_keys(current: &Value, input: &Value, path: &str) -> Result<(), PresetStoreError> {
    match (current, input) {
        (Value::Object(current), Value::Object(input)) => {
            for (key, value) in input {
                let Some(existing) = current.get(key) else {
                    return Err(PresetStoreError::Invalid(format!(
                        "unknown field '{path}.{key}'"
                    )));
                };
                ensure_known_keys(existing, value, &format!("{path}.{key}"))?;
            }
        }
        (Value::Array(current), Value::Array(input)) => {
            for (index, (existing, value)) in current.iter().zip(input).enumerate() {
                ensure_known_keys(existing, value, &format!("{path}[{index}]"))?;
            }
        }
        _ => {}
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;

    use super::*;

    #[derive(Debug, Serialize, Deserialize)]
    struct TestPreset {
        name: String,
        nested: Nested,
    }

    #[derive(Debug, Serialize, Deserialize)]
    struct Nested {
        value: u32,
    }

    impl Preset for TestPreset {
        fn name(&self) -> &str {
            &self.name
        }

        fn set_name(&mut self, name: String) {
            self.name = name;
        }
    }

    fn write(path: &std::path::Path, content: &str) -> PathBuf {
        std::fs::write(path, content).unwrap();
        path.to_path_buf()
    }

    #[test]
    fn strict_loading_rejects_damage_unknown_fields_and_bad_names() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("presets.json");
        let valid = write(&path, r#"[{"name":"One","nested":{"value":1}}]"#);
        assert_eq!(
            PresetStore::<TestPreset>::load_strict(valid)
                .unwrap()
                .presets()
                .len(),
            1
        );
        let unknown = write(&path, r#"[{"name":"One","nested":{"value":1,"vale":2}}]"#);
        assert!(PresetStore::<TestPreset>::load_strict(unknown).is_err());
        let duplicate = write(
            &path,
            r#"[{"name":"One","nested":{"value":1}},{"name":"One","nested":{"value":2}}]"#,
        );
        assert!(PresetStore::<TestPreset>::load_strict(duplicate).is_err());
        let empty = write(&path, r#"[{"name":" ","nested":{"value":1}}]"#);
        assert!(PresetStore::<TestPreset>::load_strict(empty).is_err());
        let damaged = write(&path, "not json");
        assert!(PresetStore::<TestPreset>::load_strict(damaged).is_err());
        let missing = dir.path().join("missing.json");
        assert!(
            PresetStore::<TestPreset>::load_strict(missing)
                .unwrap()
                .presets()
                .is_empty()
        );
    }
}
