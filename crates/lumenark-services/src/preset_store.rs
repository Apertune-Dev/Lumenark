//! Named presets that are saved in a file.

use std::io::ErrorKind;
use std::path::PathBuf;

use serde::Serialize;
use serde::de::DeserializeOwned;
use tracing::warn;

/// Something with a name that is unique among others of its kind.
pub trait Preset: Serialize + DeserializeOwned {
    fn name(&self) -> &str;
    fn set_name(&mut self, name: String);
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
