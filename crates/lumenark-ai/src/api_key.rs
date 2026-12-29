//! Where the keys of hosted providers come from.

use lumenark_core::ApiKey;

use crate::AiError;

/// Where keys are stored, usually the keychain of the operating system.
pub trait ApiKeySource: Send + Sync {
    /// The key that [`ProviderConfig::api_key_ref`](crate::ProviderConfig::api_key_ref) refers to,
    /// or a message for the user. Can take long, because the system may ask the user.
    fn api_key(&self, reference: &str) -> Result<ApiKey, String>;

    /// Retrieve a key while retaining a structured keychain failure when the
    /// source can provide one. Third-party sources keep their raw diagnostic
    /// as an unusable-provider error rather than having English text matched.
    fn api_key_detailed(&self, reference: &str) -> Result<ApiKey, AiError> {
        self.api_key(reference).map_err(AiError::Unusable)
    }
}
