//! Keys for servers that users have access to, like hosted AI providers and a Lumenark Hub. They
//! are only read when a request needs them, and never appear in settings, logs, or messages.

/// The key of a user for a server.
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
