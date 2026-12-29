//! Configuration for the headless MCP frontend.
//!
//! This is deliberately separate from the desktop's egui-coupled `Settings`.
//! Only the small allowlist exposed by the settings tools lives here.

use std::io::Write;
use std::path::{Path, PathBuf};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::error::McpError;

pub const MIN_AUDIT_LIMIT: u32 = 1;
pub const MAX_AUDIT_LIMIT: u32 = 10_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum FieldOrigin {
    #[default]
    Default,
    File,
}

impl FieldOrigin {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::File => "file",
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct SettingsOrigins {
    pub read_only: FieldOrigin,
    pub audit_limit: FieldOrigin,
}

/// Settings that are safe to expose to a local stdio client.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct HeadlessSettings {
    /// Reject all catalog/develop writes. This can be tightened by a client,
    /// but never loosened through MCP.
    pub read_only: bool,
    /// Maximum number of records returned by `mcp_audit_list` by default.
    pub audit_limit: u32,
}

impl Default for HeadlessSettings {
    fn default() -> Self {
        Self {
            read_only: false,
            audit_limit: 1_000,
        }
    }
}

impl HeadlessSettings {
    pub fn validate(&self) -> Result<(), McpError> {
        if !(MIN_AUDIT_LIMIT..=MAX_AUDIT_LIMIT).contains(&self.audit_limit) {
            return Err(McpError::Settings(format!(
                "audit_limit must be between {MIN_AUDIT_LIMIT} and {MAX_AUDIT_LIMIT}"
            )));
        }
        Ok(())
    }

    /// Load strictly. Damaged security-relevant configuration must not silently
    /// turn into a writable default.
    pub fn load(path: Option<&Path>) -> Result<Self, McpError> {
        Self::load_detailed(path).map(|(settings, _)| settings)
    }

    pub(crate) fn load_detailed(path: Option<&Path>) -> Result<(Self, SettingsOrigins), McpError> {
        let Some(path) = path else {
            return Ok((Self::default(), SettingsOrigins::default()));
        };
        let content = match std::fs::read_to_string(path) {
            Ok(content) => content,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Ok((Self::default(), SettingsOrigins::default()));
            }
            Err(error) => return Err(McpError::Io(error)),
        };
        let value: serde_json::Value = serde_json::from_str(&content)?;
        let object = value.as_object().ok_or_else(|| {
            McpError::Settings("headless settings must be a JSON object".to_string())
        })?;
        let settings: Self = serde_json::from_value(value.clone())?;
        settings.validate()?;
        let origins = SettingsOrigins {
            read_only: if object.contains_key("read_only") {
                FieldOrigin::File
            } else {
                FieldOrigin::Default
            },
            audit_limit: if object.contains_key("audit_limit") {
                FieldOrigin::File
            } else {
                FieldOrigin::Default
            },
        };
        Ok((settings, origins))
    }

    /// Persist when a settings path was configured. Returns whether disk was
    /// written; tests and embedders can intentionally use memory-only settings.
    pub fn save(&self, path: Option<&Path>) -> Result<bool, McpError> {
        self.validate()?;
        let Some(path) = path else {
            return Ok(false);
        };
        let parent = path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        std::fs::create_dir_all(parent)?;
        let mut content = serde_json::to_string_pretty(self)?;
        content.push('\n');
        let mut temporary = tempfile::NamedTempFile::new_in(parent)?;
        temporary.write_all(content.as_bytes())?;
        temporary.as_file().sync_all()?;
        // `persist` atomically replaces the destination on all supported
        // desktop platforms. A failure leaves the previous file in place.
        temporary.persist(path).map_err(|error| error.error)?;
        Ok(true)
    }
}

/// Startup paths and overrides. These are not client-writable settings.
#[derive(Debug, Clone, Default)]
pub struct McpOptions {
    pub settings_path: Option<PathBuf>,
    pub develop_presets_path: Option<PathBuf>,
    pub export_presets_path: Option<PathBuf>,
    /// The settings of the app. The server only reads them, for what the user chose for AI features and imports.
    pub app_settings_path: Option<PathBuf>,
    /// A command-line safety override. It can only enable read-only mode.
    pub read_only: bool,
}

impl McpOptions {
    /// Defaults matching the desktop's configuration directory, with a
    /// separate file for headless MCP safety settings.
    pub fn for_catalog(_catalog: &Path) -> Self {
        let config = lumenark_services::app_folders()
            .map(|dirs| dirs.config_dir().to_path_buf())
            .unwrap_or_else(|| PathBuf::from("."));
        Self {
            settings_path: Some(config.join("mcp-settings.json")),
            develop_presets_path: Some(config.join("presets.json")),
            export_presets_path: Some(config.join("export-presets.json")),
            app_settings_path: Some(config.join("settings.json")),
            read_only: false,
        }
    }

    pub fn load_settings(&self) -> Result<HeadlessSettings, McpError> {
        // CLI overrides are effective policy only. Keeping them out of this
        // struct prevents an unrelated save from persisting `--read-only`.
        HeadlessSettings::load(self.settings_path.as_deref())
    }

    pub(crate) fn load_settings_detailed(
        &self,
    ) -> Result<(HeadlessSettings, SettingsOrigins), McpError> {
        HeadlessSettings::load_detailed(self.settings_path.as_deref())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn damaged_settings_are_not_silently_writable() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        std::fs::write(&path, "{\"read_only\":false,\"audit_limit\":0}").unwrap();
        assert!(HeadlessSettings::load(Some(&path)).is_err());
        std::fs::write(&path, "not json").unwrap();
        assert!(HeadlessSettings::load(Some(&path)).is_err());
    }

    #[test]
    fn settings_round_trip_and_memory_only_save() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nested/settings.json");
        let settings = HeadlessSettings {
            read_only: true,
            audit_limit: 42,
        };
        assert!(settings.save(Some(&path)).unwrap());
        assert_eq!(HeadlessSettings::load(Some(&path)).unwrap(), settings);
        assert!(!settings.save(None).unwrap());
        let entries = std::fs::read_dir(dir.path())
            .unwrap()
            .filter_map(Result::ok)
            .count();
        assert_eq!(entries, 1, "only the nested settings directory remains");
    }

    #[test]
    fn cli_read_only_is_not_loaded_into_file_backed_settings() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        std::fs::write(&path, "{\"read_only\":false,\"audit_limit\":42}").unwrap();
        let options = McpOptions {
            settings_path: Some(path),
            read_only: true,
            ..McpOptions::default()
        };
        let settings = options.load_settings().unwrap();
        assert!(!settings.read_only);
        assert_eq!(settings.audit_limit, 42);
    }

    #[test]
    fn failed_atomic_save_does_not_replace_the_destination() {
        let dir = tempfile::tempdir().unwrap();
        let parent_file = dir.path().join("not-a-directory");
        std::fs::write(&parent_file, b"preserve me").unwrap();
        let path = parent_file.join("settings.json");
        let settings = HeadlessSettings::default();
        assert!(settings.save(Some(&path)).is_err());
        assert_eq!(std::fs::read(&parent_file).unwrap(), b"preserve me");
    }
}
