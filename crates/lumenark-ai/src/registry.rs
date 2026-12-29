//! Registry of AI providers.
//!
//! Providers register at startup. The routing table in settings maps each
//! capability to a provider ID, and the registry resolves IDs to providers.

use std::collections::HashMap;
use std::sync::{Arc, RwLock};

use crate::{AiCapability, AiConfigError, AiError, AiProvider};

/// A registry of AI providers, keyed by provider ID.
///
/// Thread-safe: providers can be registered and looked up from any thread.
#[derive(Default)]
pub struct ProviderRegistry {
    providers: RwLock<HashMap<String, Arc<dyn AiProvider>>>,
}

impl ProviderRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a provider. Replaces any existing provider with the same ID.
    pub fn register(&self, provider: impl AiProvider + 'static) {
        let id = provider.id().to_string();
        self.providers
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .insert(id, Arc::new(provider));
    }

    /// Look up a provider by ID.
    pub fn get(&self, id: &str) -> Option<Arc<dyn AiProvider>> {
        self.providers
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .get(id)
            .cloned()
    }

    /// Find the provider assigned to a capability in the routing table.
    pub fn for_capability(
        &self,
        capability: AiCapability,
        routing: &HashMap<String, String>,
    ) -> Result<Arc<dyn AiProvider>, AiError> {
        let provider_id = routing
            .get(capability.key())
            .ok_or(AiError::NoProvider(capability))?;
        let provider = self.get(provider_id).ok_or_else(|| {
            AiError::Configuration(AiConfigError::ProviderNotSetUp(provider_id.clone()))
        })?;
        if !provider.capabilities().contains(&capability) {
            return Err(AiError::UnsupportedCapability(
                provider_id.clone(),
                capability,
            ));
        }
        Ok(provider)
    }

    /// List all registered providers.
    pub fn list(&self) -> Vec<Arc<dyn AiProvider>> {
        self.providers
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .values()
            .cloned()
            .collect()
    }

    /// Whether any provider is registered.
    pub fn is_empty(&self) -> bool {
        self.providers
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .is_empty()
    }

    /// Number of registered providers.
    pub fn len(&self) -> usize {
        self.providers
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_keys_are_the_serialized_names() {
        for capability in AiCapability::ALL {
            let name = serde_json::to_value(capability).unwrap();
            assert_eq!(name.as_str(), Some(capability.key()));
        }
    }
    use crate::stub::StubProvider;

    #[test]
    fn test_register_and_lookup() {
        let registry = ProviderRegistry::new();
        registry.register(StubProvider::new("test-provider", &[]));
        assert_eq!(registry.len(), 1);
        assert!(registry.get("test-provider").is_some());
        assert!(registry.get("nonexistent").is_none());
    }

    #[test]
    fn test_routing_lookup() {
        let registry = ProviderRegistry::new();
        registry.register(StubProvider::new(
            "local",
            &[AiCapability::Denoise, AiCapability::Sharpen],
        ));

        let mut routing = HashMap::new();
        routing.insert("denoise".to_string(), "local".to_string());

        let provider = registry
            .for_capability(AiCapability::Denoise, &routing)
            .unwrap();
        assert_eq!(provider.id(), "local");
    }

    #[test]
    fn test_routing_no_provider() {
        let registry = ProviderRegistry::new();
        let routing = HashMap::new();
        let result = registry.for_capability(AiCapability::Denoise, &routing);
        assert!(matches!(result, Err(AiError::NoProvider(_))));
    }

    #[test]
    fn test_routing_unsupported_capability() {
        let registry = ProviderRegistry::new();
        registry.register(StubProvider::new("local", &[AiCapability::Denoise]));

        let mut routing = HashMap::new();
        routing.insert("sharpen".to_string(), "local".to_string());

        let result = registry.for_capability(AiCapability::Sharpen, &routing);
        assert!(matches!(
            result,
            Err(AiError::UnsupportedCapability(_, AiCapability::Sharpen))
        ));
    }

    #[test]
    fn test_list_providers() {
        let registry = ProviderRegistry::new();
        assert!(registry.is_empty());
        registry.register(StubProvider::new("a", &[]));
        registry.register(StubProvider::new("b", &[]));
        assert_eq!(registry.len(), 2);
        let list = registry.list();
        assert_eq!(list.len(), 2);
    }
}
