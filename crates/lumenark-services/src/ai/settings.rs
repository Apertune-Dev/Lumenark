//! Which providers the user chose for AI features. The app and the MCP server use the same choices.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use lumenark_ai::{
    AiCapability, AiError, AiProvider, HostedKind, HostedProvider, ModelCatalogEntry,
    OllamaProvider, ProviderConfig,
};
use serde::{Deserialize, Serialize};

use crate::api_keys::ApiKeyStore;

/// The capabilities that need a provider and that something uses.
const USED: [AiCapability; 1] = [AiCapability::AutoTagging];

/// A locally downloaded AI model that the user acknowledged.
///
/// Settings keep only its path and what the user agreed to, never the
/// weights. The file can be changed or missing, so it must be checked again
/// before it is used.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DownloadedModel {
    /// Stable catalog ID of the model.
    pub catalog_id: String,
    /// Version string from the catalog entry at download time.
    pub version: String,
    /// Absolute path to the downloaded model file.
    pub path: PathBuf,
    /// BLAKE3 hash the user acknowledged at download time.
    pub blake3: [u8; 32],
    /// Fingerprint of the reviewed metadata the user acknowledged.
    pub review_fingerprint: [u8; 32],
}

impl DownloadedModel {
    /// Whether the user agreed to exactly this entry. Otherwise the catalog has another version by now.
    pub fn is_version_of(&self, entry: &ModelCatalogEntry) -> bool {
        self.blake3 == entry.blake3
            && entry
                .review_fingerprint()
                .is_ok_and(|fingerprint| fingerprint == self.review_fingerprint)
    }
}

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
    /// Like `allowed_servers`, but for photos that an assistant chooses through the MCP server. The user has to allow
    /// both.
    pub servers_for_assistants: HashMap<String, String>,
    /// Locally downloaded AI models, keyed by catalog ID. Only paths and
    /// acknowledged hashes are stored, never model weights.
    pub downloaded_models: HashMap<String, DownloadedModel>,
}

impl AiSettings {
    /// The ID of Ollama, which is the only provider that is not a [`HostedKind`].
    pub const OLLAMA: &str = "ollama-local";

    /// Older versions used other names for capabilities, and offered some without an effect.
    pub fn update_names(&mut self) {
        let mut routing = HashMap::new();
        for capability in USED {
            let old_key = format!("{capability:?}").to_lowercase();
            let provider = self.routing.remove(capability.key());
            // There were providers for tests.
            let provider = provider
                .or_else(|| self.routing.remove(&old_key))
                .filter(|provider| {
                    provider == Self::OLLAMA || HostedKind::from_id(provider).is_some()
                });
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

    /// The provider that the user chose for this, if there is one.
    pub fn provider_for(&self, capability: AiCapability) -> Option<&str> {
        self.routing.get(capability.key()).map(String::as_str)
    }

    /// The provider with this ID, or the neutral reason it cannot be used with these settings.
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

    /// Whether assistants may send photos to this provider.
    pub fn allows_assistants(&self, provider: &dyn AiProvider) -> bool {
        !provider.is_remote()
            || self.allows(provider)
                && self.servers_for_assistants.get(provider.id()) == provider.server().as_ref()
    }

    /// How the user configured this provider.
    pub fn config(&self, id: &str) -> ProviderConfig {
        self.providers.get(id).cloned().unwrap_or_default()
    }

    /// The providers in use, without duplicates.
    pub fn used_providers(&self) -> Vec<String> {
        let mut ids: Vec<_> = self.routing.values().cloned().collect();
        ids.sort();
        ids.dedup();
        ids
    }
}

#[cfg(test)]
mod tests {
    use lumenark_ai::AiConfigError;

    use super::*;

    const OLLAMA: &str = AiSettings::OLLAMA;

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
        let local = provider(&settings, OLLAMA).unwrap();
        assert!(settings.allows(&*local) && settings.allows_assistants(&*local));
        let set_address = |settings: &mut AiSettings, address: &str| {
            let config = settings.providers.entry(OLLAMA.into()).or_default();
            config.endpoint = Some(address.into());
        };
        set_address(&mut settings, "studio:11434");
        let studio = provider(&settings, OLLAMA).unwrap();
        assert!(studio.is_remote() && !settings.allows(&*studio));
        let server = studio.server().unwrap();
        settings
            .allowed_servers
            .insert(OLLAMA.into(), server.clone());
        assert!(settings.allows(&*studio) && !settings.allows_assistants(&*studio));
        settings
            .servers_for_assistants
            .insert(OLLAMA.into(), server);
        assert!(settings.allows_assistants(&*studio));
        settings.allowed_servers.clear();
        assert!(!settings.allows_assistants(&*studio));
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
        assert!(matches!(
            provider(&settings, id).err().unwrap(),
            AiError::Configuration(AiConfigError::EnterApiKey)
        ));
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

    #[test]
    fn test_downloaded_models_are_kept_without_their_weights() {
        let model = DownloadedModel {
            catalog_id: "model".to_string(),
            version: "1".to_string(),
            path: PathBuf::from("models").join("model.onnx"),
            blake3: [1; 32],
            review_fingerprint: [2; 32],
        };
        let mut settings = AiSettings::default();
        let models = &mut settings.downloaded_models;
        models.insert(model.catalog_id.clone(), model);
        let text = serde_json::to_string(&settings).unwrap();
        assert_eq!(serde_json::from_str::<AiSettings>(&text).unwrap(), settings);
        // Settings of earlier versions have none.
        let earlier: AiSettings = serde_json::from_str("{}").unwrap();
        assert!(earlier.downloaded_models.is_empty());
    }
}
