//! Choosing and setting up the providers of AI features.

use std::collections::HashMap;

use eframe::egui;
use lumenark_ai::{
    AiCapability, AiProvider, DEFAULT_ENDPOINT, DEFAULT_MODEL, OllamaProvider, ProviderConfig,
    ProviderRegistry,
};
use serde::{Deserialize, Serialize};
use tracing::warn;

use crate::app::LumenarkApp;
use crate::settings::window::SettingsPage;
use crate::tasks::{TaskError, TaskResult};
use crate::toggle::ToggleUi;

/// The capabilities that the app uses, and what the settings call them.
const FEATURES: [(AiCapability, &str); 1] = [(AiCapability::AutoTagging, "Suggest keywords")];
const OLLAMA: &str = "ollama-local";

/// AI integration settings: provider routing and configuration.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AiSettings {
    /// Maps [`AiCapability::key`] → provider ID.
    /// Empty means no provider is assigned for that capability.
    pub routing: HashMap<String, String>,
    /// Provider-specific configuration, keyed by provider ID.
    /// API keys are NOT stored here — they go in the OS keychain.
    pub providers: HashMap<String, ProviderConfig>,
    /// Whether the user allowed sending photos to the current address on another computer.
    pub cloud_warning_acknowledged: bool,
}

impl AiSettings {
    /// Older versions used other names for capabilities, and offered some without an effect.
    pub fn update_names(&mut self) {
        let mut routing = HashMap::new();
        for (capability, _) in FEATURES {
            let old_key = format!("{capability:?}").to_lowercase();
            let provider = self.routing.remove(capability.key());
            // There were providers for tests.
            let provider = provider
                .or_else(|| self.routing.remove(&old_key))
                .filter(|provider| provider == OLLAMA);
            if let Some(provider) = provider {
                routing.insert(capability.key().to_string(), provider);
            }
        }
        self.routing = routing;
    }

    /// Ollama, or why it cannot be used with these settings.
    fn ollama(&self) -> Result<OllamaProvider, String> {
        let mut ollama = OllamaProvider::new();
        if let Some(config) = self.providers.get(OLLAMA) {
            ollama.configure(config).map_err(|e| e.to_string())?;
        }
        Ok(ollama)
    }

    /// All providers that can be used.
    pub fn registry(&self) -> ProviderRegistry {
        let registry = ProviderRegistry::new();
        match self.ollama() {
            Ok(ollama) => registry.register(ollama),
            Err(e) => warn!(error = %e, "Ollama cannot be used"),
        }
        registry
    }

    fn ui_features(&mut self, ui: &mut egui::Ui) {
        for (capability, name) in FEATURES {
            let key = capability.key();
            ui.horizontal(|ui| {
                ui.label(name);
                let is_on = self.routing.contains_key(key);
                egui::ComboBox::from_id_salt(key)
                    .selected_text(if is_on { "With Ollama" } else { "Off" })
                    .show_ui(ui, |ui| {
                        if ui.selectable_label(!is_on, "Off").clicked() {
                            self.routing.remove(key);
                        }
                        if ui.selectable_label(is_on, "With Ollama").clicked() {
                            self.routing.insert(key.to_string(), OLLAMA.to_string());
                        }
                    });
            });
        }
    }

    fn ui_ollama(&mut self, ui: &mut egui::Ui) {
        ui.label(
            "Ollama is a free app that runs AI models on your computer. Install it from \
             ollama.com, and then a model that can see photos, such as llava.",
        );
        let config = self.providers.entry(OLLAMA.to_string()).or_default();
        let field = |ui: &mut egui::Ui, value: &mut Option<String>, name, default| {
            ui.label(name);
            let mut text = value.clone().unwrap_or_default();
            let field = egui::TextEdit::singleline(&mut text).hint_text(default);
            let is_changed = ui.add(field.desired_width(240.0)).changed();
            if is_changed {
                *value = Some(text).filter(|text| !text.is_empty());
            }
            ui.end_row();
            is_changed
        };
        let mut has_new_address = false;
        egui::Grid::new("ollama").num_columns(2).show(ui, |ui| {
            has_new_address = field(ui, &mut config.endpoint, "Address", DEFAULT_ENDPOINT);
            field(ui, &mut config.model, "Model", DEFAULT_MODEL);
        });
        if has_new_address {
            // The user allowed another one.
            self.cloud_warning_acknowledged = false;
        }
        match self.ollama() {
            Ok(ollama) if ollama.is_remote() => {
                ui.colored_label(
                    ui.visuals().warn_fg_color,
                    format!("☁ Photos are sent to {}", ollama.address()),
                );
                let text = "Allow sending photos to this computer";
                ui.toggle(&mut self.cloud_warning_acknowledged, text);
            }
            Ok(_) => {
                ui.weak("Photos stay on this computer.");
            }
            Err(e) => {
                ui.colored_label(ui.visuals().error_fg_color, e);
            }
        }
    }
}

/// Checking the connection to a provider.
#[derive(Default)]
pub(crate) struct AiCheck {
    is_running: bool,
    /// Whether it works, and a message about it.
    result: Option<(bool, String)>,
}

impl LumenarkApp {
    pub(crate) fn ui_ai_settings(&mut self, ui: &mut egui::Ui) {
        let before = self.settings.ai.clone();
        self.settings.ai.ui_features(ui);
        if self.settings.ai.routing.is_empty() {
            ui.weak("Suggested keywords are added with “Suggest keywords” in the Library.");
        } else {
            self.settings.ai.ui_ollama(ui);
            self.ui_ai_check(ui);
        }
        if self.settings.ai != before {
            if self.settings.ai.providers != before.providers {
                self.ai_check = AiCheck::default();
            }
            self.ai_registry = self.settings.ai.registry();
            self.save_settings();
        }
    }

    fn ui_ai_check(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            let button = egui::Button::new("Check connection");
            if ui.add_enabled(!self.ai_check.is_running, button).clicked() {
                self.start_ai_check(ui.ctx());
            }
            if self.ai_check.is_running {
                ui.spinner();
            }
        });
        if let Some((works, message)) = &self.ai_check.result {
            if *works {
                ui.label(format!("✔ {message}"));
            } else {
                ui.colored_label(ui.visuals().error_fg_color, message);
            }
        }
    }

    fn start_ai_check(&mut self, ctx: &egui::Context) {
        let ollama = match self.settings.ai.ollama() {
            Ok(ollama) => ollama,
            Err(e) => {
                self.ai_check.result = Some((false, e));
                return;
            }
        };
        self.ai_check = AiCheck {
            is_running: true,
            result: None,
        };
        let config = self.ollama_config();
        self.tasks.run_async(
            ctx,
            async move {
                let health = ollama.health_check().await?;
                Ok((health.available, health.message))
            },
            move |result| TaskResult::AiChecked { config, result },
        );
    }

    pub(crate) fn finish_ai_check(
        &mut self,
        config: &ProviderConfig,
        result: Result<(bool, String), TaskError>,
    ) {
        if *config != self.ollama_config() {
            // The user changed it since.
            return;
        }
        self.ai_check = AiCheck {
            is_running: false,
            result: Some(result.unwrap_or_else(|e| (false, e.to_string()))),
        };
    }

    fn ollama_config(&self) -> ProviderConfig {
        let config = self.settings.ai.providers.get(OLLAMA);
        config.cloned().unwrap_or_default()
    }

    /// Show the settings, because something is missing there.
    pub(crate) fn open_ai_settings(&mut self, reason: &str) {
        self.show_status(reason);
        self.settings_window.open(Some(SettingsPage::Ai));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with_routing(routing: &[(&str, &str)]) -> AiSettings {
        let routing = routing.iter();
        let routing = routing.map(|(key, provider)| (key.to_string(), provider.to_string()));
        let mut settings = AiSettings {
            routing: routing.collect(),
            ..AiSettings::default()
        };
        settings.update_names();
        settings
    }

    #[test]
    fn test_old_names() {
        let expected = with_routing(&[("auto_tagging", OLLAMA)]);
        assert_eq!(expected.routing.len(), 1);
        let old = [("autotagging", OLLAMA), ("denoise", "onnx-local")];
        assert_eq!(with_routing(&old), expected);
        let provider = expected
            .registry()
            .for_capability(AiCapability::AutoTagging, &expected.routing);
        assert_eq!(provider.unwrap().id(), OLLAMA);
        assert!(
            with_routing(&[("autotagging", "stub-local")])
                .routing
                .is_empty()
        );
    }

    #[test]
    fn test_ollama_address() {
        let mut settings = with_routing(&[("auto_tagging", OLLAMA)]);
        assert!(!settings.ollama().unwrap().is_remote());
        let config = settings.providers.entry(OLLAMA.into()).or_default();
        config.endpoint = Some("studio:11434".into());
        assert!(settings.ollama().unwrap().is_remote());
        let config = settings.providers.entry(OLLAMA.into()).or_default();
        config.endpoint = Some("http://".into());
        assert!(settings.ollama().is_err());
        // Auto-tagging then opens the settings.
        assert!(settings.registry().is_empty());
    }
}
