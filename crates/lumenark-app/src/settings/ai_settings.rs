//! Choosing and setting up the providers of AI features.

use std::collections::HashMap;
use std::sync::Arc;

use eframe::egui;
use lumenark_ai::{
    AiCapability, AiError, AiKeychainError, AiProvider, DEFAULT_ENDPOINT, DEFAULT_MODEL,
    HostedKind, HostedProvider, OllamaProvider, ProviderConfig, ProviderHealthDisplay,
};
use lumenark_core::ApiKey;
use lumenark_services::{ApiKeyStore, SavedKey};
use serde::{Deserialize, Serialize};

use crate::app::{AiProblem, LumenarkApp, ai_error_text, ai_health_text, ai_problem_text};
use crate::localization::{Localizer, MessageArgs, MessageId, StatusMessage};
use crate::settings::window::SettingsPage;
use crate::tasks::{TaskError, TaskResult};
use crate::toggle::ToggleUi;

/// The capabilities that the app uses, and their registered feature labels.
const FEATURES: [(AiCapability, MessageId); 1] = [(
    AiCapability::AutoTagging,
    MessageId::AiFeatureSuggestKeywords,
)];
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

    /// The provider with this ID, or the neutral reason it cannot be used with
    /// these settings. Display text is mapped only at the app boundary.
    pub fn provider(
        &self,
        id: &str,
        keys: &Arc<ApiKeyStore>,
    ) -> Result<Arc<dyn AiProvider>, AiError> {
        let config = self.config(id);
        let Some(kind) = HostedKind::from_id(id) else {
            let mut ollama = OllamaProvider::new();
            ollama.configure(&config)?;
            return Ok(Arc::new(ollama));
        };
        let keys = Arc::clone(keys);
        let provider = HostedProvider::new(kind, &config, keys)?;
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

    fn ui_features(&mut self, ui: &mut egui::Ui, localization: &Localizer) {
        let choice = |id: &str| {
            let args = MessageArgs::new().with("provider", id);
            localization.format(MessageId::AiProviderChoice, &args)
        };
        let hosted = HostedKind::ALL.map(|kind| (kind.id().to_string(), choice(kind.id())));
        let choices: Vec<_> = std::iter::once((OLLAMA.to_string(), choice(OLLAMA)))
            .chain(hosted)
            .collect();
        let off = localization.text(MessageId::AiProviderOff);
        for (capability, feature) in FEATURES {
            let key = capability.key();
            let feature = localization.text(feature);
            ui.horizontal(|ui| {
                ui.label(feature);
                let used = self.routing.get(key).cloned();
                let is_used = |id: &str| used.as_deref() == Some(id);
                let chosen = choices.iter().find(|(id, _)| is_used(id));
                let selected = chosen.map_or_else(|| off.clone(), |(_, name)| name.clone());
                egui::ComboBox::from_id_salt(key)
                    .width(FIELD_WIDTH)
                    .selected_text(selected)
                    .show_ui(ui, |ui| {
                        if ui.selectable_label(used.is_none(), off.as_str()).clicked() {
                            self.routing.remove(key);
                        }
                        for (id, name) in &choices {
                            if ui.selectable_label(is_used(id), name.as_str()).clicked() {
                                self.routing.insert(key.to_string(), id.to_string());
                            }
                        }
                    });
            });
        }
    }

    /// Rows with the address and model. An empty field uses the default in its hint.
    fn ui_fields(&mut self, ui: &mut egui::Ui, localization: &Localizer, id: &str) {
        let (endpoint, model) = match HostedKind::from_id(id) {
            Some(kind) => (
                kind.default_endpoint()
                    .map(str::to_string)
                    .unwrap_or_else(|| localization.text(MessageId::AiSettingsEndpointHint)),
                kind.default_model()
                    .map(str::to_string)
                    .unwrap_or_else(|| localization.text(MessageId::AiSettingsModelHint)),
            ),
            None => (DEFAULT_ENDPOINT.to_string(), DEFAULT_MODEL.to_string()),
        };
        let config = self.providers.entry(id.to_string()).or_default();
        let field =
            |ui: &mut egui::Ui, value: &mut Option<String>, name: MessageId, default: String| {
                ui.label(localization.text(name));
                let mut text = value.clone().unwrap_or_default();
                let field = egui::TextEdit::singleline(&mut text).hint_text(default);
                if ui.add(field.desired_width(FIELD_WIDTH)).changed() {
                    *value = Some(text).filter(|text| !text.is_empty());
                }
                ui.end_row();
            };
        field(
            ui,
            &mut config.endpoint,
            MessageId::AiSettingsAddress,
            endpoint,
        );
        field(ui, &mut config.model, MessageId::AiSettingsModel, model);
    }

    /// Where photos are sent to, and whether that is allowed.
    fn ui_permission(
        &mut self,
        ui: &mut egui::Ui,
        localization: &Localizer,
        provider: &dyn AiProvider,
    ) {
        let Some(server) = provider.server().filter(|_| provider.is_remote()) else {
            ui.weak(localization.text(MessageId::AiPermissionLocal));
            return;
        };
        let color = ui.visuals().warn_fg_color;
        let args = MessageArgs::new().with("server", server.as_str());
        ui.colored_label(
            color,
            localization.format(MessageId::AiPermissionRemote, &args),
        );
        ui.weak(localization.text(MessageId::AiPermissionExplanation));
        let mut is_allowed = self.allows(provider);
        if ui
            .toggle(
                &mut is_allowed,
                localization.text(MessageId::AiPermissionAllow),
            )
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

/// The registered introduction for a provider, selected without caching text.
fn introduction(id: &str) -> MessageId {
    match HostedKind::from_id(id) {
        None => MessageId::AiIntroductionOllama,
        Some(HostedKind::Mistral) => MessageId::AiIntroductionMistral,
        Some(HostedKind::Anthropic) => MessageId::AiIntroductionAnthropic,
        Some(HostedKind::OpenAiCompatible) => MessageId::AiIntroductionOpenAiCompatible,
    }
}

/// The result of a connection check, retained as neutral data. Structured
/// health text and raw fallback diagnostics retain their distinct origins.
#[derive(Clone, Debug)]
enum AiCheckResult {
    Health {
        works: bool,
        message: ProviderHealthDisplay,
    },
    Problem(AiProblem),
}

/// Checking the connection to a provider.
#[derive(Default)]
pub(crate) struct AiCheck {
    is_running: bool,
    result: Option<AiCheckResult>,
}

/// An API key that the user is entering.
#[derive(Default)]
pub(crate) struct KeyEntry {
    text: String,
    is_saving: bool,
    problem: Option<AiProblem>,
}

impl LumenarkApp {
    pub(crate) fn ui_ai_settings(&mut self, ui: &mut egui::Ui) {
        let localization = Arc::clone(&self.localization);
        let before = self.settings.ai.clone();
        self.settings.ai.ui_features(ui, &localization);
        let used = self.settings.ai.used_providers();
        if used.is_empty() {
            ui.weak(localization.text(MessageId::AiSettingsEmptyHint));
        }
        for id in used {
            ui.label(localization.text(introduction(&id)));
            let fields = egui::Grid::new(("ai provider", &id)).num_columns(2);
            fields.show(ui, |ui| {
                self.settings.ai.ui_fields(ui, &localization, &id);
                if let Some(kind) = HostedKind::from_id(&id) {
                    self.ui_api_key(ui, kind);
                }
            });
            if let Some(problem) = &self.key_entry.problem {
                ui.colored_label(
                    ui.visuals().warn_fg_color,
                    ai_problem_text(&localization, problem),
                );
            }
            match self.settings.ai.provider(&id, &self.api_keys) {
                Ok(provider) => {
                    self.settings
                        .ai
                        .ui_permission(ui, &localization, &*provider);
                    self.ui_ai_check(ui, provider);
                }
                Err(error) => {
                    ui.colored_label(
                        ui.visuals().warn_fg_color,
                        ai_error_text(&localization, &error),
                    );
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
        let localization = Arc::clone(&self.localization);
        let config = self.settings.ai.config(kind.id());
        // Without an address, nobody knows where the key may be sent.
        let Some(name) = HostedProvider::key_name(kind, &config) else {
            return;
        };
        ui.label(localization.text(MessageId::AiApiKeyLabel));
        if let Some(reference) = HostedProvider::key_reference(kind, &config) {
            ui.horizontal(|ui| {
                let id = if ApiKeyStore::is_temporary(reference) {
                    MessageId::AiApiKeyTemporary
                } else {
                    MessageId::AiApiKeyKeychain
                };
                ui.label(localization.text(id));
                if ui
                    .button(localization.text(MessageId::AiApiKeyRemove))
                    .clicked()
                {
                    self.remove_api_key(ui.ctx(), kind, reference);
                }
            });
        } else {
            ui.horizontal(|ui| {
                let field = egui::TextEdit::singleline(&mut self.key_entry.text).password(true);
                let field = ui.add(field.desired_width(FIELD_WIDTH));
                let key = ApiKey::new(&self.key_entry.text);
                let can_save = key.is_some() && !self.key_entry.is_saving;
                let button = ui.add_enabled(
                    can_save,
                    egui::Button::new(localization.text(MessageId::AiApiKeySave)),
                );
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
            Err(error) => {
                self.key_entry.problem = Some(AiProblem::from_task(&error));
                return;
            }
        };
        let SavedKey { reference, problem } = saved;
        self.key_entry.problem = problem.map(AiProblem::Keychain);
        let id = kind.id().to_string();
        let config = self.settings.ai.providers.entry(id).or_default();
        config.api_key_ref = Some(reference);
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
            move || Ok(keys.remove_detailed(&reference)),
            TaskResult::ApiKeyRemoved,
        );
    }

    pub(crate) fn finish_removing_api_key(
        &mut self,
        result: Result<Result<(), AiKeychainError>, TaskError>,
    ) {
        self.key_entry.problem = match result {
            Ok(Ok(())) => None,
            Ok(Err(details)) => Some(AiProblem::KeychainRemoval(details)),
            Err(error) => Some(AiProblem::TaskKeychainRemoval(error.to_string())),
        };
    }

    fn ui_ai_check(&mut self, ui: &mut egui::Ui, provider: Arc<dyn AiProvider>) {
        let localization = Arc::clone(&self.localization);
        ui.horizontal(|ui| {
            let button = egui::Button::new(localization.text(MessageId::AiCheckConnection));
            let button = ui.add_enabled(!self.ai_check.is_running, button);
            if button
                .on_hover_text(localization.text(MessageId::AiCheckNoPhotoHint))
                .clicked()
            {
                self.start_ai_check(ui.ctx(), provider);
            }
            if self.ai_check.is_running {
                ui.spinner();
            }
        });
        match &self.ai_check.result {
            Some(AiCheckResult::Health { works, message }) => {
                let text = ai_health_text(&localization, *works, message);
                if *works {
                    ui.label(text);
                } else {
                    ui.colored_label(ui.visuals().error_fg_color, text);
                }
            }
            Some(AiCheckResult::Problem(problem)) => {
                ui.colored_label(
                    ui.visuals().error_fg_color,
                    ai_problem_text(&localization, problem),
                );
            }
            None => {}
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
                let display = health
                    .display
                    .unwrap_or(ProviderHealthDisplay::Raw(health.message));
                Ok((health.available, display))
            },
            move |result| TaskResult::AiChecked { id, config, result },
        );
    }

    pub(crate) fn finish_ai_check(
        &mut self,
        id: &str,
        config: &ProviderConfig,
        result: Result<(bool, ProviderHealthDisplay), TaskError>,
    ) {
        let ai = &self.settings.ai;
        if *config != ai.config(id) || !ai.routing.values().any(|used| used == id) {
            // The user changed it since.
            return;
        }
        let result = match result {
            Ok((works, message)) => AiCheckResult::Health { works, message },
            Err(error) => AiCheckResult::Problem(AiProblem::from_task(&error)),
        };
        self.ai_check = AiCheck {
            is_running: false,
            result: Some(result),
        };
    }

    /// Show the settings, because something is missing there. The status keeps
    /// its owned message source and re-renders after a language change.
    pub(crate) fn open_ai_settings(&mut self, reason: StatusMessage) {
        self.show_status_message(reason);
        self.settings_window.open(Some(SettingsPage::Ai));
    }
}

#[cfg(test)]
mod tests {
    use lumenark_ai::AiConfigError;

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

    fn provider(settings: &AiSettings, id: &str) -> Result<Arc<dyn AiProvider>, AiError> {
        // Does not open the keychain before a request needs a key.
        settings.provider(id, &Arc::new(ApiKeyStore::new()))
    }

    #[test]
    fn test_ai_settings_labels_and_introductions_keep_exact_english() {
        let localization = Localizer::bootstrap();
        for (id, expected) in [
            (
                OLLAMA,
                "Ollama is a free app that runs AI models on your computer. Install it from ollama.com, and then a model that can see photos, such as llava.",
            ),
            (
                HostedKind::Mistral.id(),
                "You need an account at Mistral AI, a company in France, and an API key from console.mistral.ai. Mistral AI can charge you for each photo.",
            ),
            (
                HostedKind::Anthropic.id(),
                "You need an account at Anthropic, a company in the USA, and an API key from platform.claude.com. Anthropic charges you for each photo. The model claude-haiku-5-5 costs much less than the default.",
            ),
            (
                HostedKind::OpenAiCompatible.id(),
                "OpenAI and many other providers, and also programs for your own computer like LM Studio. Most providers need an API key and charge you for each photo.",
            ),
        ] {
            assert_eq!(localization.text(introduction(id)), expected);
        }
        for (id, expected) in [
            (OLLAMA, "With Ollama"),
            (HostedKind::Mistral.id(), "With Mistral AI ☁"),
            (HostedKind::Anthropic.id(), "With Anthropic Claude ☁"),
            (
                HostedKind::OpenAiCompatible.id(),
                "With another server (OpenAI-compatible) ☁",
            ),
        ] {
            let args = MessageArgs::new().with("provider", id);
            assert_eq!(
                localization.format(MessageId::AiProviderChoice, &args),
                expected
            );
        }
        for (id, expected) in [
            (MessageId::AiFeatureSuggestKeywords, "Suggest keywords"),
            (MessageId::AiProviderOff, "Off"),
            (
                MessageId::AiSettingsEmptyHint,
                "Suggested keywords are added with “Suggest keywords” in the Library.",
            ),
            (MessageId::AiSettingsAddress, "Address"),
            (MessageId::AiSettingsModel, "Model"),
            (
                MessageId::AiSettingsEndpointHint,
                "Like https://api.openai.com/v1",
            ),
            (
                MessageId::AiSettingsModelHint,
                "A model that can see photos",
            ),
            (
                MessageId::AiPermissionLocal,
                "Photos stay on this computer.",
            ),
            (
                MessageId::AiPermissionExplanation,
                "Only when you ask for keywords, as reduced copies without location and other metadata. The provider decides how long it keeps them.",
            ),
            (MessageId::AiPermissionAllow, "Allow sending photos there"),
            (MessageId::AiApiKeyLabel, "API key"),
            (
                MessageId::AiApiKeyTemporary,
                "✔ Kept until you close Lumenark",
            ),
            (
                MessageId::AiApiKeyKeychain,
                "✔ In the keychain of this computer",
            ),
            (MessageId::AiApiKeyRemove, "Remove key"),
            (MessageId::AiApiKeySave, "Save key"),
            (MessageId::AiCheckConnection, "Check connection"),
            (MessageId::AiCheckNoPhotoHint, "Sends no photo"),
        ] {
            assert_eq!(localization.text(id), expected, "{id:?}");
        }
        let args = MessageArgs::new().with("server", "https://example.test");
        assert_eq!(
            localization.format(MessageId::AiPermissionRemote, &args),
            "☁ Photos are sent to https://example.test"
        );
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
        let error = provider(&settings, id).err().unwrap();
        assert!(matches!(
            error,
            AiError::Configuration(AiConfigError::EnterApiKey)
        ));
        assert!(ai_error_text(&Localizer::bootstrap(), &error).contains("API key"));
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
