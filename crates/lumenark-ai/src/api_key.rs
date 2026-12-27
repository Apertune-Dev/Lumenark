//! Keys for hosted providers. They are only read when a request needs them, and never appear in
//! settings, logs, or messages.

/// The key of a user for a hosted provider.
#[derive(Clone, PartialEq, Eq)]
pub struct ApiKey(String);

impl ApiKey {
    /// `None` if `text` cannot be a key, for example because it contains spaces.
    pub fn new(text: &str) -> Option<Self> {
        let text = text.trim();
        let is_key = !text.is_empty() && text.chars().all(|c| c.is_ascii_graphic());
        is_key.then(|| Self(text.to_string()))
    }

    /// The key itself, to send or store it.
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Debug for ApiKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ApiKey(…)")
    }
}

/// Where keys are stored, usually the keychain of the operating system.
pub trait ApiKeySource: Send + Sync {
    /// The key that [`ProviderConfig::api_key_ref`](crate::ProviderConfig::api_key_ref) refers to,
    /// or a message for the user. Can take long, because the system may ask the user.
    fn api_key(&self, reference: &str) -> Result<ApiKey, String>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_keys_are_checked_and_hidden() {
        let key = ApiKey::new(" secret-1\n").unwrap();
        assert_eq!(key.expose(), "secret-1");
        assert!(!format!("{key:?}").contains("secret"));
        for text in ["", "  ", "two words", "line\nbreak", "ключ"] {
            assert!(ApiKey::new(text).is_none(), "{text}");
        }
    }
}
