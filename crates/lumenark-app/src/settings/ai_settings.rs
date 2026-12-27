//! Choosing and setting up the providers of AI features.

use std::collections::HashMap;
use std::sync::Arc;

use eframe::egui;
use lumenark_ai::{
    AiCapability, AiProvider, DEFAULT_ENDPOINT, DEFAULT_MODEL, HostedKind, HostedProvider,
    OllamaProvider, ProviderConfig,
};
use lumenark_core::ApiKey;
use lumenark_services::{ApiKeyStore, SavedKey};
use serde::{Deserialize, Serialize};

use crate::app::LumenarkApp;
use crate::settings::window::SettingsPage;
use crate::tasks::{TaskError, TaskResult};
use crate::toggle::ToggleUi;

/// The capabilities that the app uses, and what the settings call them.
const FEATURES: [(AiCapability, &str); 1] = [(AiCapability::AutoTagging, "Suggest keywords")];
const OLLAMA: &str = "ollama-local";
const FIELD_WIDTH: f32 = 240.0;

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
    /// The server that the user allowed sending photos to, for each provider ID. Another address
    /// needs a new permission.
    pub allowed_servers: HashMap<String, String>,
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
                .filter(|provider| provider == OLLAMA || HostedKind::from_id(provider).is_some());
            if let Some(provider) = provider {
                routing.insert(capability.key().to_string(), provider);
            }
        }
        self.routing = routing;
        for config in self.providers.values_mut() {
            // The app was closed since.
            let reference = config.api_key_ref.take();
            config.api_key_ref = reference.filter(|key| !ApiKeyStore::is_temporary(key));
        }
    }

    /// The provider with this ID, or why it cannot be used with these settings.
    pub fn provider(
        &self,
        id: &str,
        keys: &Arc<ApiKeyStore>,
    ) -> Result<Arc<dyn AiProvider>, String> {
        let config = self.config(id);
        let Some(kind) = HostedKind::from_id(id) else {
            let mut ollama = OllamaProvider::new();
            ollama.configure(&config).map_err(|e| e.to_string())?;
            return Ok(Arc::new(ollama));
        };
        let keys = Arc::clone(keys);
        let provider = HostedProvider::new(kind, &config, keys).map_err(|e| e.to_string())?;
        Ok(Arc::new(provider))
    }

    /// Whether photos may be sent to this provider.
    pub fn allows(&self, provider: &dyn AiProvider) -> bool {
        let server = provider.server();
        !provider.is_remote()
            || server.is_some() && self.allowed_servers.get(provider.id()) == server.as_ref()
    }

    fn config(&self, id: &str) -> ProviderConfig {
        self.providers.get(id).cloned().unwrap_or_default()
    }

    /// The providers in use, without duplicates.
    fn used_providers(&self) -> Vec<String> {
        let mut ids: Vec<_> = self.routing.values().cloned().collect();
        ids.sort();
        ids.dedup();
        ids
    }

    fn ui_features(&mut self, ui: &mut egui::Ui) {
        let hosted = HostedKind::ALL.map(|kind| (kind.id(), format!("With {} ☁", kind.name())));
        let choices: Vec<_> = std::iter::once((OLLAMA, "With Ollama".to_string()))
            .chain(hosted)
            .collect();
        for (capability, name) in FEATURES {
            let key = capability.key();
            ui.horizontal(|ui| {
                ui.label(name);
                let used = self.routing.get(key).cloned();
                let is_used = |id: &str| used.as_deref() == Some(id);
                let chosen = choices.iter().find(|(id, _)| is_used(id));
                egui::ComboBox::from_id_salt(key)
                    .width(FIELD_WIDTH)
                    .selected_text(chosen.map_or("Off", |(_, name)| name))
                    .show_ui(ui, |ui| {
                        if ui.selectable_label(used.is_none(), "Off").clicked() {
                            self.routing.remove(key);
                        }
                        for (id, name) in &choices {
                            if ui.selectable_label(is_used(id), name).clicked() {
                                self.routing.insert(key.to_string(), id.to_string());
                            }
                        }
                    });
            });
        }
    }

    /// Rows with the address and model. An empty field uses the default in its hint.
    fn ui_fields(&mut self, ui: &mut egui::Ui, id: &str) {
        let (endpoint, model) = match HostedKind::from_id(id) {
            Some(kind) => (
                kind.default_endpoint()
                    .unwrap_or("Like https://api.openai.com/v1"),
                kind.default_model()
                    .unwrap_or("A model that can see photos"),
            ),
            None => (DEFAULT_ENDPOINT, DEFAULT_MODEL),
        };
        let config = self.providers.entry(id.to_string()).or_default();
        let field = |ui: &mut egui::Ui, value: &mut Option<String>, name, default| {
            ui.label(name);
            let mut text = value.clone().unwrap_or_default();
            let field = egui::TextEdit::singleline(&mut text).hint_text(default);
            if ui.add(field.desired_width(FIELD_WIDTH)).changed() {
                *value = Some(text).filter(|text| !text.is_empty());
            }
            ui.end_row();
        };
        field(ui, &mut config.endpoint, "Address", endpoint);
        field(ui, &mut config.model, "Model", model);
    }

    /// Where photos are sent to, and whether that is allowed.
    fn ui_permission(&mut self, ui: &mut egui::Ui, provider: &dyn AiProvider) {
        let Some(server) = provider.server().filter(|_| provider.is_remote()) else {
            ui.weak("Photos stay on this computer.");
            return;
        };
        let color = ui.visuals().warn_fg_color;
        ui.colored_label(color, format!("☁ Photos are sent to {server}"));
        ui.weak(
            "Only when you ask for keywords, as reduced copies without location and other metadata. \
             The provider decides how long it keeps them.",
        );
        let mut is_allowed = self.allows(provider);
        if ui
            .toggle(&mut is_allowed, "Allow sending photos there")
            .changed()
        {
            let id = provider.id().to_string();
            if is_allowed {
                self.allowed_servers.insert(id, server);
            } else {
                self.allowed_servers.remove(&id);
            }
        }
    }
}

fn introduction(id: &str) -> &'static str {
    match HostedKind::from_id(id) {
        None => {
            "Ollama is a free app that runs AI models on your computer. Install it from \
             ollama.com, and then a model that can see photos, such as llava."
        }
        Some(HostedKind::Mistral) => {
            "You need an account at Mistral AI, a company in France, and an API key from \
             console.mistral.ai. Mistral AI can charge you for each photo."
        }
        Some(HostedKind::Anthropic) => {
            "You need an account at Anthropic, a company in the USA, and an API key from \
             platform.claude.com. Anthropic charges you for each photo. The model \
             claude-haiku-5-5 costs much less than the default."
        }
        Some(HostedKind::OpenAiCompatible) => {
            "OpenAI and many other providers, and also programs for your own computer like \
             LM Studio. Most providers need an API key and charge you for each photo."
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

/// An API key that the user is entering.
#[derive(Default)]
pub(crate) struct KeyEntry {
    text: String,
    is_saving: bool,
    problem: Option<String>,
}

impl LumenarkApp {
    pub(crate) fn ui_ai_settings(&mut self, ui: &mut egui::Ui) {
        let before = self.settings.ai.clone();
        self.settings.ai.ui_features(ui);
        let used = self.settings.ai.used_providers();
        if used.is_empty() {
            ui.weak("Suggested keywords are added with “Suggest keywords” in the Library.");
        }
        for id in used {
            ui.label(introduction(&id));
            let fields = egui::Grid::new(("ai provider", &id)).num_columns(2);
            fields.show(ui, |ui| {
                self.settings.ai.ui_fields(ui, &id);
                if let Some(kind) = HostedKind::from_id(&id) {
                    self.ui_api_key(ui, kind);
                }
            });
            if let Some(problem) = &self.key_entry.problem {
                ui.colored_label(ui.visuals().warn_fg_color, problem);
            }
            match self.settings.ai.provider(&id, &self.api_keys) {
                Ok(provider) => {
                    self.settings.ai.ui_permission(ui, &*provider);
                    self.ui_ai_check(ui, provider);
                }
                Err(e) => {
                    ui.colored_label(ui.visuals().warn_fg_color, e);
                }
            }
        }
        if self.settings.ai != before {
            let after = &self.settings.ai;
            if after.providers != before.providers || after.routing != before.routing {
                self.ai_check = AiCheck::default();
            }
            if after.routing != before.routing {
                self.key_entry = KeyEntry::default();
            }
            self.save_settings();
        }
    }

    /// Row with the key, or whether there is one.
    fn ui_api_key(&mut self, ui: &mut egui::Ui, kind: HostedKind) {
        let config = self.settings.ai.config(kind.id());
        // Without an address, nobody knows where the key may be sent.
        let Some(name) = HostedProvider::key_name(kind, &config) else {
            return;
        };
        ui.label("API key");
        if let Some(reference) = HostedProvider::key_reference(kind, &config) {
            ui.horizontal(|ui| {
                ui.label(if ApiKeyStore::is_temporary(reference) {
                    "✔ Kept until you close Lumenark"
                } else {
                    "✔ In the keychain of this computer"
                });
                if ui.button("Remove key").clicked() {
                    self.remove_api_key(ui.ctx(), kind, reference);
                }
            });
        } else {
            ui.horizontal(|ui| {
                let field = egui::TextEdit::singleline(&mut self.key_entry.text).password(true);
                let field = ui.add(field.desired_width(FIELD_WIDTH));
                let key = ApiKey::new(&self.key_entry.text);
                let can_save = key.is_some() && !self.key_entry.is_saving;
                let button = ui.add_enabled(can_save, egui::Button::new("Save key"));
                let is_entered =
                    field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if let Some(key) = key
                    && can_save
                    && (button.clicked() || is_entered)
                {
                    self.save_api_key(ui.ctx(), kind, name, key);
                }
                if self.key_entry.is_saving {
                    ui.spinner();
                }
            });
        }
        ui.end_row();
    }

    /// Store a key for the server in `name`, in place of the previous one of this provider.
    fn save_api_key(&mut self, ctx: &egui::Context, kind: HostedKind, name: String, key: ApiKey) {
        self.key_entry = KeyEntry {
            is_saving: true,
            ..KeyEntry::default()
        };
        let keys = Arc::clone(&self.api_keys);
        let previous = self.settings.ai.config(kind.id()).api_key_ref;
        self.tasks.run(
            ctx,
            move || {
                let saved = keys.save(&name, &key);
                if let Some(previous) = previous.filter(|key| *key != saved.reference)
                    && let Err(e) = keys.remove(&previous)
                {
                    tracing::warn!(error = %e, "Failed to delete the previous API key");
                }
                Ok(saved)
            },
            move |result| TaskResult::ApiKeySaved { kind, result },
        );
    }

    pub(crate) fn finish_saving_api_key(
        &mut self,
        kind: HostedKind,
        result: Result<SavedKey, TaskError>,
    ) {
        self.key_entry.is_saving = false;
        let saved = match result {
            Ok(saved) => saved,
            Err(e) => {
                self.key_entry.problem = Some(e.to_string());
                return;
            }
        };
        self.key_entry.problem = saved.problem;
        let id = kind.id().to_string();
        let config = self.settings.ai.providers.entry(id).or_default();
        config.api_key_ref = Some(saved.reference);
        self.ai_check = AiCheck::default();
        self.save_settings();
    }

    /// The caller saves the settings.
    fn remove_api_key(&mut self, ctx: &egui::Context, kind: HostedKind, reference: &str) {
        self.key_entry = KeyEntry::default();
        if let Some(config) = self.settings.ai.providers.get_mut(kind.id()) {
            config.api_key_ref = None;
        }
        let keys = Arc::clone(&self.api_keys);
        let reference = reference.to_string();
        self.tasks.run(
            ctx,
            move || Ok(keys.remove(&reference)),
            TaskResult::ApiKeyRemoved,
        );
    }

    pub(crate) fn finish_removing_api_key(
        &mut self,
        result: Result<Result<(), String>, TaskError>,
    ) {
        let result = result.unwrap_or_else(|e| Err(e.to_string()));
        self.key_entry.problem = result
            .err()
            .map(|e| format!("The API key could not be deleted from the keychain: {e}"));
    }

    fn ui_ai_check(&mut self, ui: &mut egui::Ui, provider: Arc<dyn AiProvider>) {
        ui.horizontal(|ui| {
            let button = egui::Button::new("Check connection");
            let button = ui.add_enabled(!self.ai_check.is_running, button);
            if button.on_hover_text("Sends no photo").clicked() {
                self.start_ai_check(ui.ctx(), provider);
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

    fn start_ai_check(&mut self, ctx: &egui::Context, provider: Arc<dyn AiProvider>) {
        self.ai_check = AiCheck {
            is_running: true,
            result: None,
        };
        let id = provider.id().to_string();
        let config = self.settings.ai.config(&id);
        self.tasks.run_async(
            ctx,
            async move {
                let health = provider.health_check().await?;
                Ok((health.available, health.message))
            },
            move |result| TaskResult::AiChecked { id, config, result },
        );
    }

    pub(crate) fn finish_ai_check(
        &mut self,
        id: &str,
        config: &ProviderConfig,
        result: Result<(bool, String), TaskError>,
    ) {
        let ai = &self.settings.ai;
        if *config != ai.config(id) || !ai.routing.values().any(|used| used == id) {
            // The user changed it since.
            return;
        }
        self.ai_check = AiCheck {
            is_running: false,
            result: Some(result.unwrap_or_else(|e| (false, e.to_string()))),
        };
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

    fn provider(settings: &AiSettings, id: &str) -> Result<Arc<dyn AiProvider>, String> {
        // Does not open the keychain before a request needs a key.
        settings.provider(id, &Arc::new(ApiKeyStore::new()))
    }

    #[test]
    fn test_old_names() {
        let expected = with_routing(&[("auto_tagging", OLLAMA)]);
        assert_eq!(expected.used_providers(), [OLLAMA]);
        let old = [("autotagging", OLLAMA), ("denoise", "onnx-local")];
        assert_eq!(with_routing(&old), expected);
        assert_eq!(provider(&expected, OLLAMA).unwrap().id(), OLLAMA);
        assert!(
            with_routing(&[("autotagging", "stub-local")])
                .routing
                .is_empty()
        );
        for kind in HostedKind::ALL {
            let settings = with_routing(&[("auto_tagging", kind.id())]);
            assert_eq!(settings.used_providers(), [kind.id()]);
        }
    }

    #[test]
    fn test_each_address_needs_permission() {
        let mut settings = AiSettings::default();
        assert!(settings.allows(&*provider(&settings, OLLAMA).unwrap()));
        let set_address = |settings: &mut AiSettings, address: &str| {
            let config = settings.providers.entry(OLLAMA.into()).or_default();
            config.endpoint = Some(address.into());
        };
        set_address(&mut settings, "studio:11434");
        let studio = provider(&settings, OLLAMA).unwrap();
        assert!(studio.is_remote() && !settings.allows(&*studio));
        let server = studio.server().unwrap();
        settings.allowed_servers.insert(OLLAMA.into(), server);
        assert!(settings.allows(&*studio));
        set_address(&mut settings, "studio.example.com:11434");
        assert!(!settings.allows(&*provider(&settings, OLLAMA).unwrap()));
        // Auto-tagging then opens the settings.
        set_address(&mut settings, "http://");
        assert!(provider(&settings, OLLAMA).is_err());
    }

    #[test]
    fn test_hosted_providers_need_a_key_and_permission() {
        let id = HostedKind::Mistral.id();
        let mut settings = with_routing(&[("auto_tagging", id)]);
        assert!(provider(&settings, id).err().unwrap().contains("API key"));
        let name = HostedProvider::key_name(HostedKind::Mistral, &ProviderConfig::default());
        let name = name.unwrap();
        let config = settings.providers.entry(id.into()).or_default();
        config.api_key_ref = Some(format!("keychain:{name}"));
        let mistral = provider(&settings, id).unwrap();
        assert!(mistral.is_remote() && !settings.allows(&*mistral));

        settings.update_names();
        assert!(provider(&settings, id).is_ok());
        let config = settings.providers.entry(id.into()).or_default();
        config.api_key_ref = Some(format!("session:{name}"));
        assert!(provider(&settings, id).is_ok());
        // After the app was started again.
        settings.update_names();
        assert!(provider(&settings, id).is_err());
    }
}
