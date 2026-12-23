//! Settings and panel layout that are kept until the next start.

use std::io::ErrorKind;
use std::path::PathBuf;

use eframe::egui;
use egui_dock::{DockState, NodeIndex};
use lumenark_services::{BitDepth, EncodeOptions};
use serde::{Deserialize, Deserializer, Serialize};
use tracing::warn;

use crate::import_dialog::ImportSettings;
use crate::theme::ThemePreset;

/// Dockable panel tabs. Canvas is NOT a dock tab — it is a fixed central panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Tab {
    Tools,
    Layers,
}

/// Everything the user can set up in the app, except for edits.
#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub theme: ThemePreset,
    /// JPEG quality of exports, from 1 to 100.
    #[serde(deserialize_with = "quality")]
    pub export_quality: u8,
    /// Whether PNG exports have 16 bits per channel instead of 8.
    pub export_16_bits: bool,
    pub import: ImportSettings,
    /// Layout of the side panels.
    #[serde(deserialize_with = "dock_or_default")]
    pub dock: DockState<Tab>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: ThemePreset::default(),
            export_quality: 90,
            export_16_bits: true,
            import: ImportSettings::default(),
            dock: default_dock(),
        }
    }
}

impl Settings {
    /// Controls for the format of exports.
    pub fn ui_export(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label("JPEG quality");
            ui.add(egui::Slider::new(&mut self.export_quality, 1..=100));
        });
        ui.horizontal(|ui| {
            ui.label("PNG");
            ui.radio_value(&mut self.export_16_bits, true, "16 bits")
                .on_hover_text("For editing in another app. Large files.");
            ui.radio_value(&mut self.export_16_bits, false, "8 bits")
                .on_hover_text("For sharing. Smaller files.");
        });
    }

    pub fn encode_options(&self) -> EncodeOptions {
        EncodeOptions {
            jpeg_quality: self.export_quality,
            png_depth: if self.export_16_bits {
                BitDepth::Sixteen
            } else {
                BitDepth::Eight
            },
        }
    }
}

/// Tools above Layers.
pub fn default_dock() -> DockState<Tab> {
    let mut dock = DockState::new(vec![Tab::Tools]);
    dock.main_surface_mut()
        .split_below(NodeIndex::root(), 0.6, vec![Tab::Layers]);
    dock
}

fn quality<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u8, D::Error> {
    Ok(u8::deserialize(deserializer)?.clamp(1, 100))
}

/// Only the layout is lost if it comes from an incompatible version, or if it
/// lacks a panel, which could not be opened again.
fn dock_or_default<'de, D: Deserializer<'de>>(deserializer: D) -> Result<DockState<Tab>, D::Error> {
    let mut value = serde_json::Value::deserialize(deserializer)?;
    replace_missing_coordinates(&mut value);
    let is_complete = |dock: &DockState<Tab>| {
        let count = |tab| dock.iter_all_tabs().filter(|(_, t)| **t == tab).count();
        count(Tab::Tools) == 1 && count(Tab::Layers) == 1
    };
    let dock = serde_json::from_value(value).ok().filter(is_complete);
    Ok(dock.unwrap_or_else(|| {
        warn!("Panel layout is not usable, using the default");
        default_dock()
    }))
}

/// Panels that were never drawn have infinite coordinates, which JSON stores as
/// `null`. The actual ones are calculated when drawing.
fn replace_missing_coordinates(value: &mut serde_json::Value) {
    match value {
        serde_json::Value::Object(fields) => {
            for (name, field) in fields {
                if field.is_null() && (name == "x" || name == "y") {
                    *field = 0.into();
                }
                replace_missing_coordinates(field);
            }
        }
        serde_json::Value::Array(values) => {
            values.iter_mut().for_each(replace_missing_coordinates);
        }
        _ => {}
    }
}

/// The file that contains the settings.
pub struct SettingsFile {
    path: PathBuf,
    /// What the file contains, to write only changes.
    content: String,
}

impl SettingsFile {
    /// Read the settings. Uses defaults if there are none or they are damaged.
    pub fn load(path: PathBuf) -> (Self, Settings) {
        let content = std::fs::read_to_string(&path).unwrap_or_else(|e| {
            if e.kind() != ErrorKind::NotFound {
                warn!(error = %e, "Failed to read settings");
            }
            String::new()
        });
        let settings = if content.is_empty() {
            Settings::default()
        } else {
            serde_json::from_str(&content).unwrap_or_else(|e| {
                warn!(error = %e, "Settings are damaged, using defaults");
                Settings::default()
            })
        };
        (Self { path, content }, settings)
    }

    /// Write the settings if they changed.
    pub fn save(&mut self, settings: &Settings) -> std::io::Result<()> {
        let content = serde_json::to_string_pretty(settings)?;
        if content != self.content {
            if let Some(folder) = self.path.parent() {
                std::fs::create_dir_all(folder)?;
            }
            std::fs::write(&self.path, &content)?;
            self.content = content;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_settings_are_restored() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("new folder/settings.json");
        let (mut file, mut settings) = SettingsFile::load(path.clone());
        settings.theme = ThemePreset::Light;
        settings.export_quality = 75;
        settings.dock = DockState::new(vec![Tab::Layers, Tab::Tools]);
        file.save(&settings).unwrap();

        let (_, restored) = SettingsFile::load(path);
        assert_eq!(restored.theme, ThemePreset::Light);
        assert_eq!(restored.export_quality, 75);
        let tabs: Vec<_> = restored.dock.iter_all_tabs().map(|(_, tab)| *tab).collect();
        assert_eq!(tabs, [Tab::Layers, Tab::Tools]);
    }

    #[test]
    fn test_damaged_settings() {
        let load = |content: &str| {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().join("settings.json");
            std::fs::write(&path, content).unwrap();
            SettingsFile::load(path).1
        };
        assert_eq!(load("{").export_quality, 90);
        assert_eq!(load(r#"{"export_quality": 0}"#).export_quality, 1);

        // An unusable layout does not affect other settings.
        let only_tools = serde_json::to_string(&DockState::new(vec![Tab::Tools])).unwrap();
        for dock in ["3", only_tools.as_str()] {
            let settings = load(&format!(r#"{{"export_quality": 50, "dock": {dock}}}"#));
            assert_eq!(settings.export_quality, 50);
            assert_eq!(settings.dock.iter_all_tabs().count(), 2);
        }
    }
}
