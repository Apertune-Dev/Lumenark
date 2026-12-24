//! Effects of plugins as a part of the saved edits.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// An effect that a plugin applies to everything below its layer.
///
/// It stays in the edits if the plugin is not installed.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PluginEffect {
    /// Identifies the plugin, for example `org.example.glow`.
    pub plugin: String,
    /// Its name for the user, also without the plugin.
    pub name: String,
    /// Settings that the user changed. The plugin has defaults for all others.
    pub values: BTreeMap<String, f32>,
}
