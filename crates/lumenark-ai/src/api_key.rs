//! Where the keys of hosted providers come from.

use lumenark_core::ApiKey;

/// Where keys are stored, usually the keychain of the operating system.
pub trait ApiKeySource: Send + Sync {
    /// The key that [`ProviderConfig::api_key_ref`](crate::ProviderConfig::api_key_ref) refers to,
    /// or a message for the user. Can take long, because the system may ask the user.
    fn api_key(&self, reference: &str) -> Result<ApiKey, String>;
}
