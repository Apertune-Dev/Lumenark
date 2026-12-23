//! Settings and panel layout that are kept until the next start.

use std::collections::HashMap;
use std::io::ErrorKind;
use std::path::PathBuf;

use eframe::egui;
use egui_dock::{DockState, NodeIndex};
use lumenark_ai::ProviderConfig;
use lumenark_core::{
    ColorSpace, OutputSharpening, SharpenPreset, WatermarkColor, WatermarkConfig, WatermarkPosition,
};
use lumenark_image::{Display, ImageError, Profile};
use lumenark_services::{BackupSettings, BitDepth, EncodeOptions};
use serde::{Deserialize, Deserializer, Serialize};
use tracing::warn;

use crate::develop_tabs::DevelopTab;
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
    /// Whether PNG and TIFF exports have 16 bits per channel instead of 8.
    pub export_16_bits: bool,
    pub export_color_space: ColorSpace,
    /// Output sharpening preset for exports; None turns it off.
    pub export_sharpen_preset: Option<SharpenPreset>,
    /// Strength of output sharpening, from 0 to 100.
    pub export_sharpen_amount: f32,
    /// What to do when the export destination already exists.
    pub export_overwrite_policy: lumenark_services::OverwritePolicy,
    pub screen: Screen,
    pub soft_proof: SoftProofSettings,
    pub watermark: WatermarkSettings,
    pub ai: AiSettings,
    pub import: ImportSettings,
    pub backup: BackupSettings,
    /// Whether the Develop module shows the photos of the library.
    pub show_filmstrip: bool,
    /// Which tools the Develop module shows.
    #[serde(deserialize_with = "tab_or_default")]
    pub develop_tab: DevelopTab,
    /// Layout of the side panels.
    #[serde(deserialize_with = "dock_or_default")]
    pub dock: DockState<Tab>,
    /// Customizable keyboard shortcuts.
    pub shortcuts: crate::shortcuts::Shortcuts,
}

/// Rendering intent for soft proofing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ProofIntent {
    /// Compresses the whole gamut so that all colors fit.
    #[default]
    Perceptual,
    /// Keeps in-gamut colors exact and clips out-of-gamut colors.
    RelativeColorimetric,
}

impl ProofIntent {
    pub fn name(self) -> &'static str {
        match self {
            Self::Perceptual => "Perceptual",
            Self::RelativeColorimetric => "Relative Colorimetric",
        }
    }

    pub const ALL: [Self; 2] = [Self::Perceptual, Self::RelativeColorimetric];

    pub(crate) fn to_image(self) -> lumenark_image::ProofIntent {
        match self {
            Self::Perceptual => lumenark_image::ProofIntent::Perceptual,
            Self::RelativeColorimetric => lumenark_image::ProofIntent::RelativeColorimetric,
        }
    }
}

/// Soft proofing settings: simulating a printer profile in the preview.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct SoftProofSettings {
    /// Whether soft proofing is active.
    pub enabled: bool,
    /// Path of the printer ICC profile.
    pub profile: Option<PathBuf>,
    /// Rendering intent for the proof transform.
    pub intent: ProofIntent,
    /// Whether to highlight colors the printer cannot reproduce.
    pub gamut_warning: bool,
}

/// Global watermark applied on export when no project watermark overrides it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WatermarkSettings {
    /// Whether the global watermark is applied on export.
    pub enabled: bool,
    /// The watermark text and appearance.
    pub config: WatermarkConfig,
}

/// Resolve which watermark applies on export: the project's when it has one,
/// otherwise the global one when enabled with text.
pub(crate) fn resolve_watermark(
    project: Option<WatermarkConfig>,
    global: &WatermarkSettings,
) -> Option<WatermarkConfig> {
    if let Some(project) = project {
        return Some(project);
    }
    if global.enabled && !global.config.is_empty() {
        return Some(global.config.clone());
    }
    None
}

/// AI integration settings: provider routing and configuration.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct AiSettings {
    /// Maps capability name (snake_case) → provider ID.
    /// Empty means no provider is assigned for that capability.
    pub routing: HashMap<String, String>,
    /// Provider-specific configuration, keyed by provider ID.
    /// API keys are NOT stored here — they go in the OS keychain.
    pub providers: HashMap<String, ProviderConfig>,
    /// Whether the user has acknowledged the cloud data warning.
    pub cloud_warning_acknowledged: bool,
}

/// How the screen shows colors.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Screen {
    Standard(ColorSpace),
    /// ICC profile file.
    Profile(PathBuf),
}

impl Default for Screen {
    fn default() -> Self {
        Self::Standard(ColorSpace::Srgb)
    }
}

impl Screen {
    pub fn display(&self) -> Result<Display, ImageError> {
        Ok(match self {
            Self::Standard(ColorSpace::Srgb) => Display::default(),
            Self::Standard(color_space) => Display::new(&Profile::of(*color_space)),
            Self::Profile(path) => Display::new(&Profile::read(path)?),
        })
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: ThemePreset::default(),
            export_quality: 90,
            export_16_bits: true,
            export_color_space: ColorSpace::Srgb,
            export_sharpen_preset: None,
            export_sharpen_amount: 30.0,
            export_overwrite_policy: lumenark_services::OverwritePolicy::Overwrite,
            screen: Screen::default(),
            soft_proof: SoftProofSettings::default(),
            watermark: WatermarkSettings::default(),
            ai: AiSettings::default(),
            import: ImportSettings::default(),
            backup: BackupSettings::default(),
            show_filmstrip: true,
            develop_tab: DevelopTab::default(),
            dock: default_dock(),
            shortcuts: crate::shortcuts::Shortcuts::default(),
        }
    }
}

impl Settings {
    /// Controls for the format of exports. `place` tells apart the panels that show them.
    pub fn ui_export(&mut self, ui: &mut egui::Ui, place: &str) {
        ui.horizontal(|ui| {
            ui.label("Color space");
            egui::ComboBox::from_id_salt(("export color space", place))
                .selected_text(self.export_color_space.name())
                .show_ui(ui, |ui| {
                    for color_space in ColorSpace::ALL {
                        ui.selectable_value(
                            &mut self.export_color_space,
                            color_space,
                            color_space.name(),
                        );
                    }
                })
                .response
                .on_hover_text(
                    "sRGB looks right everywhere. The others contain more colors, for \
                     printing or editing. Use 16 bits for ProPhoto RGB.",
                );
        });
        ui.horizontal(|ui| {
            ui.label("JPEG quality");
            ui.add(egui::Slider::new(&mut self.export_quality, 1..=100));
        });
        ui.horizontal(|ui| {
            ui.label("PNG and TIFF");
            ui.radio_value(&mut self.export_16_bits, true, "16 bits")
                .on_hover_text("For editing in another app. Large files.");
            ui.radio_value(&mut self.export_16_bits, false, "8 bits")
                .on_hover_text("For sharing. Smaller files.");
        });
        ui.horizontal(|ui| {
            ui.label("Output sharpening");
            let mut preset = self.export_sharpen_preset;
            egui::ComboBox::from_id_salt(("export sharpening", place))
                .selected_text(preset.map_or("Off", SharpenPreset::name))
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut preset, None, "Off");
                    for option in [
                        SharpenPreset::Screen,
                        SharpenPreset::PrintGlossy,
                        SharpenPreset::PrintMatte,
                    ] {
                        ui.selectable_value(&mut preset, Some(option), option.name());
                    }
                })
                .response
                .on_hover_text(
                    "Sharpens the exported image for its output medium, after resizing. \
                     Screen is for viewing at 100% zoom, the print presets for paper.",
                );
            self.export_sharpen_preset = preset;
        });
        ui.horizontal(|ui| {
            ui.label("Sharpening amount");
            ui.add_enabled(
                self.export_sharpen_preset.is_some(),
                egui::Slider::new(&mut self.export_sharpen_amount, 0.0..=100.0),
            );
        });
        ui.horizontal(|ui| {
            ui.label("If the file exists");
            egui::ComboBox::from_id_salt(("export overwrite policy", place))
                .selected_text(match self.export_overwrite_policy {
                    lumenark_services::OverwritePolicy::Error => "Ask",
                    lumenark_services::OverwritePolicy::Rename => "Rename",
                    lumenark_services::OverwritePolicy::Skip => "Skip",
                    lumenark_services::OverwritePolicy::Overwrite => "Overwrite",
                })
                .show_ui(ui, |ui| {
                    use lumenark_services::OverwritePolicy;
                    ui.selectable_value(
                        &mut self.export_overwrite_policy,
                        OverwritePolicy::Overwrite,
                        "Overwrite",
                    )
                    .on_hover_text("Replace the existing file");
                    ui.selectable_value(
                        &mut self.export_overwrite_policy,
                        OverwritePolicy::Rename,
                        "Rename",
                    )
                    .on_hover_text("Add _1, _2, etc. to the file name");
                    ui.selectable_value(
                        &mut self.export_overwrite_policy,
                        OverwritePolicy::Skip,
                        "Skip",
                    )
                    .on_hover_text("Do not export if the file exists");
                });
        });
    }

    /// Controls for soft proofing. Returns whether the user changed them.
    pub fn ui_soft_proof(&mut self, ui: &mut egui::Ui) -> bool {
        let before = self.soft_proof.clone();

        ui.horizontal(|ui| {
            ui.checkbox(&mut self.soft_proof.enabled, "Soft proof");
            if self.soft_proof.enabled {
                let name = self
                    .soft_proof
                    .profile
                    .as_ref()
                    .and_then(|p| p.file_name())
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| "No profile".to_string());
                if ui
                    .button(format!("Profile: {name}"))
                    .on_hover_text("Printer ICC profile to simulate.")
                    .clicked()
                {
                    let file = rfd::FileDialog::new()
                        .add_filter("Color profiles", &["icc", "icm", "ICC", "ICM"])
                        .pick_file();
                    if let Some(path) = file {
                        self.soft_proof.profile = Some(path);
                    }
                }
            }
        });

        if self.soft_proof.enabled {
            ui.horizontal(|ui| {
                ui.label("Intent");
                egui::ComboBox::from_id_salt("proof intent")
                    .selected_text(self.soft_proof.intent.name())
                    .show_ui(ui, |ui| {
                        for intent in ProofIntent::ALL {
                            ui.selectable_value(&mut self.soft_proof.intent, intent, intent.name());
                        }
                    });
                ui.checkbox(&mut self.soft_proof.gamut_warning, "Gamut warning")
                    .on_hover_text("Highlight colors the printer cannot reproduce.");
            });
        }

        self.soft_proof != before
    }

    /// Controls for the global watermark. Returns whether the user changed them.
    pub fn ui_watermark(&mut self, ui: &mut egui::Ui) -> bool {
        let before = self.watermark.clone();
        ui.checkbox(&mut self.watermark.enabled, "Watermark on export")
            .on_hover_text("Applied to every export. A project watermark overrides this.");
        if self.watermark.enabled {
            ui_watermark_fields(ui, "global_watermark", &mut self.watermark.config);
        }
        self.watermark != before
    }

    /// Controls for AI provider routing. Returns whether the user changed them.
    ///
    /// `providers` is the list of registered providers from the registry.
    pub fn ui_ai(
        &mut self,
        ui: &mut egui::Ui,
        providers: &[std::sync::Arc<dyn lumenark_ai::AiProvider>],
    ) -> bool {
        let before = self.ai.clone();

        if providers.is_empty() {
            ui.label("No AI providers registered.");
            ui.label("Providers are added in a future update.");
            return false;
        }

        ui.label("Assign a provider to each AI capability:");
        ui.separator();

        egui::Grid::new("ai_routing")
            .num_columns(providers.len() + 1)
            .spacing([8.0, 4.0])
            .show(ui, |ui| {
                // Header row: capability name + provider names.
                ui.label("");
                for provider in providers {
                    let cloud = if provider.is_remote() { " ☁" } else { "" };
                    ui.label(format!("{}{}", provider.display_name(), cloud));
                }
                ui.end_row();

                // One row per capability.
                for capability in lumenark_ai::AiCapability::ALL {
                    ui.label(capability.name());
                    let key = format!("{capability:?}").to_lowercase();
                    for provider in providers {
                        let selected =
                            self.ai.routing.get(&key) == Some(&provider.id().to_string());
                        let supports = provider.capabilities().contains(&capability);
                        if supports {
                            if ui.radio(selected, "").clicked() {
                                self.ai
                                    .routing
                                    .insert(key.clone(), provider.id().to_string());
                            }
                        } else {
                            ui.add_enabled(false, egui::Button::new("–"));
                        }
                    }
                    ui.end_row();
                }
            });

        ui.separator();
        ui.checkbox(
            &mut self.ai.cloud_warning_acknowledged,
            "I understand that hosted providers send image data off this machine",
        );

        self.ai.routing != before.routing
            || self.ai.cloud_warning_acknowledged != before.cloud_warning_acknowledged
    }

    /// Controls for how the screen shows colors. Returns whether the user changed them.
    pub fn ui_screen(&mut self, ui: &mut egui::Ui) -> bool {
        let before = self.screen.clone();
        let name = match &self.screen {
            Screen::Standard(color_space) => color_space.name().to_string(),
            Screen::Profile(path) => path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned(),
        };
        ui.horizontal(|ui| {
            egui::ComboBox::from_id_salt("screen")
                .selected_text(name)
                .show_ui(ui, |ui| {
                    // No screen can show ProPhoto RGB.
                    let color_spaces = ColorSpace::ALL
                        .into_iter()
                        .filter(|color_space| *color_space != ColorSpace::ProPhotoRgb);
                    for color_space in color_spaces {
                        let screen = Screen::Standard(color_space);
                        ui.selectable_value(&mut self.screen, screen, color_space.name());
                    }
                })
                .response
                .on_hover_text(
                    "The colors your screen can show. The screens of most new Macs have \
                     Display P3.",
                );
            if ui
                .button("Profile…")
                .on_hover_text("Use the profile of a calibrated screen (ICC file).")
                .clicked()
            {
                let file = rfd::FileDialog::new()
                    .add_filter("Color profiles", &["icc", "icm", "ICC", "ICM"])
                    .pick_file();
                if let Some(path) = file {
                    self.screen = Screen::Profile(path);
                }
            }
        });
        self.screen != before
    }

    pub fn encode_options(&self) -> EncodeOptions {
        EncodeOptions {
            jpeg_quality: self.export_quality,
            color_space: self.export_color_space,
            bit_depth: if self.export_16_bits {
                BitDepth::Sixteen
            } else {
                BitDepth::Eight
            },
        }
    }

    /// Output sharpening for an export, or None when it is off.
    pub fn output_sharpening(&self) -> Option<OutputSharpening> {
        self.export_sharpen_preset.map(|preset| OutputSharpening {
            preset,
            amount: self.export_sharpen_amount,
        })
    }
}

/// The editable fields of a text watermark, shared by the Settings window and
/// the project settings dialog. `id` keeps the widget ids unique per location.
pub(crate) fn ui_watermark_fields(ui: &mut egui::Ui, id: &str, config: &mut WatermarkConfig) {
    ui.horizontal(|ui| {
        ui.label("Text");
        ui.text_edit_singleline(&mut config.text);
    });
    ui.horizontal(|ui| {
        ui.label("Position");
        egui::ComboBox::from_id_salt((id, "position"))
            .selected_text(config.position.name())
            .show_ui(ui, |ui| {
                for position in WatermarkPosition::ALL {
                    ui.selectable_value(&mut config.position, position, position.name());
                }
            });
    });
    ui.horizontal(|ui| {
        ui.label("Size");
        ui.add(egui::Slider::new(&mut config.scale, 0.01..=0.15).suffix(" of width"));
    });
    ui.horizontal(|ui| {
        ui.label("Opacity");
        ui.add(egui::Slider::new(&mut config.opacity, 0.0..=1.0));
    });
    ui.horizontal(|ui| {
        ui.label("Color");
        for color in [WatermarkColor::White, WatermarkColor::Black] {
            ui.selectable_value(&mut config.color, color, color.name());
        }
    });
}

/// Layers above the settings of the selected one.
pub fn default_dock() -> DockState<Tab> {
    let mut dock = DockState::new(vec![Tab::Layers]);
    dock.main_surface_mut()
        .split_below(NodeIndex::root(), 0.3, vec![Tab::Tools]);
    dock
}

fn quality<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u8, D::Error> {
    Ok(u8::deserialize(deserializer)?.clamp(1, 100))
}

/// Versions of the app can have different tabs.
fn tab_or_default<'de, D: Deserializer<'de>>(deserializer: D) -> Result<DevelopTab, D::Error> {
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(serde_json::from_value(value).unwrap_or_default())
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
        settings.show_filmstrip = false;
        settings.develop_tab = DevelopTab::Lens;
        settings.export_color_space = ColorSpace::AdobeRgb;
        settings.export_sharpen_preset = Some(SharpenPreset::PrintMatte);
        settings.export_sharpen_amount = 45.0;
        settings.screen = Screen::Profile("screen.icc".into());
        settings.dock = DockState::new(vec![Tab::Layers, Tab::Tools]);
        settings.watermark = WatermarkSettings {
            enabled: true,
            config: WatermarkConfig {
                text: "© 2025 Name".into(),
                position: WatermarkPosition::BottomRight,
                scale: 0.05,
                opacity: 0.6,
                color: WatermarkColor::Black,
            },
        };
        file.save(&settings).unwrap();

        let (_, restored) = SettingsFile::load(path);
        assert_eq!(restored.theme, ThemePreset::Light);
        assert_eq!(restored.export_quality, 75);
        assert!(!restored.show_filmstrip);
        assert_eq!(restored.develop_tab, DevelopTab::Lens);
        assert_eq!(restored.export_color_space, ColorSpace::AdobeRgb);
        assert_eq!(
            restored.export_sharpen_preset,
            Some(SharpenPreset::PrintMatte)
        );
        assert_eq!(restored.export_sharpen_amount, 45.0);
        assert_eq!(restored.screen, settings.screen);
        assert_eq!(restored.watermark, settings.watermark);
        let tabs: Vec<_> = restored.dock.iter_all_tabs().map(|(_, tab)| *tab).collect();
        assert_eq!(tabs, [Tab::Layers, Tab::Tools]);
    }

    #[test]
    fn test_resolve_watermark_project_overrides_global() {
        let project = WatermarkConfig {
            text: "Project".into(),
            ..WatermarkConfig::default()
        };
        let global = WatermarkSettings {
            enabled: true,
            config: WatermarkConfig {
                text: "Global".into(),
                ..WatermarkConfig::default()
            },
        };
        // The project watermark wins.
        assert_eq!(
            resolve_watermark(Some(project.clone()), &global),
            Some(project)
        );
    }

    #[test]
    fn test_resolve_watermark_global_fallback() {
        let global = WatermarkSettings {
            enabled: true,
            config: WatermarkConfig {
                text: "Global".into(),
                ..WatermarkConfig::default()
            },
        };
        // No project watermark: the global one applies.
        assert_eq!(
            resolve_watermark(None, &global).map(|c| c.text),
            Some("Global".to_string())
        );
    }

    #[test]
    fn test_resolve_watermark_none() {
        // Global disabled.
        let disabled = WatermarkSettings {
            enabled: false,
            config: WatermarkConfig {
                text: "Global".into(),
                ..WatermarkConfig::default()
            },
        };
        assert_eq!(resolve_watermark(None, &disabled), None);
        // Global enabled but empty text.
        let empty = WatermarkSettings {
            enabled: true,
            config: WatermarkConfig::default(),
        };
        assert_eq!(resolve_watermark(None, &empty), None);
        // Neither project nor global.
        assert_eq!(resolve_watermark(None, &WatermarkSettings::default()), None);
    }

    #[test]
    fn test_output_sharpening_settings() {
        let mut settings = Settings::default();
        assert_eq!(settings.output_sharpening(), None);
        settings.export_sharpen_preset = Some(SharpenPreset::Screen);
        assert_eq!(
            settings.output_sharpening(),
            Some(OutputSharpening {
                preset: SharpenPreset::Screen,
                amount: 30.0,
            })
        );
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
        let other_tab = load(r#"{"export_quality": 40, "develop_tab": "Unknown"}"#);
        assert_eq!(other_tab.export_quality, 40);
        assert_eq!(other_tab.develop_tab, DevelopTab::Light);

        // An unusable layout does not affect other settings.
        let only_tools = serde_json::to_string(&DockState::new(vec![Tab::Tools])).unwrap();
        for dock in ["3", only_tools.as_str()] {
            let settings = load(&format!(r#"{{"export_quality": 50, "dock": {dock}}}"#));
            assert_eq!(settings.export_quality, 50);
            assert_eq!(settings.dock.iter_all_tabs().count(), 2);
        }
    }
}
