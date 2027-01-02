//! Error types for lumenark-plugin.

use thiserror::Error;

/// The stable, language-neutral identity of a plugin error.
///
/// Frontends use this instead of comparing the English `Display` text. The
/// payload accessors on [`PluginError`] keep diagnostics from the plugin,
/// manifest, WebAssembly runtime, or operating system separate from the
/// app-owned wrapper that a frontend may localize.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PluginErrorKind {
    NotAPlugin,
    Manifest,
    TooNew,
    TooLarge,
    Access,
    Incomplete,
    Damaged,
    TooSlow,
    Stopped,
}

impl PluginErrorKind {
    /// The stable key for this error identity, never display text.
    pub fn key(self) -> &'static str {
        match self {
            Self::NotAPlugin => "not-a-plugin",
            Self::Manifest => "manifest",
            Self::TooNew => "too-new",
            Self::TooLarge => "too-large",
            Self::Access => "access",
            Self::Incomplete => "incomplete",
            Self::Damaged => "damaged",
            Self::TooSlow => "too-slow",
            Self::Stopped => "stopped",
        }
    }
}

#[derive(Error, Debug, Clone, PartialEq, Eq)]
pub enum PluginError {
    #[error("this is not a plugin for Lumenark")]
    NotAPlugin,

    #[error("the description of the plugin is wrong: {0}")]
    Manifest(String),

    #[error("the plugin needs a newer version of Lumenark")]
    TooNew,

    #[error("the plugin file is too large")]
    TooLarge,

    #[error("the plugin wants access to something that Lumenark does not allow: {0}")]
    Access(String),

    #[error("the plugin is incomplete: {0}")]
    Incomplete(String),

    #[error("the plugin is damaged: {0}")]
    Damaged(String),

    #[error("the plugin took too long")]
    TooSlow,

    #[error("the plugin stopped with an error: {0}")]
    Stopped(String),
}

impl PluginError {
    /// The stable identity used by app-boundary error mapping.
    pub fn kind(&self) -> PluginErrorKind {
        match self {
            Self::NotAPlugin => PluginErrorKind::NotAPlugin,
            Self::Manifest(_) => PluginErrorKind::Manifest,
            Self::TooNew => PluginErrorKind::TooNew,
            Self::TooLarge => PluginErrorKind::TooLarge,
            Self::Access(_) => PluginErrorKind::Access,
            Self::Incomplete(_) => PluginErrorKind::Incomplete,
            Self::Damaged(_) => PluginErrorKind::Damaged,
            Self::TooSlow => PluginErrorKind::TooSlow,
            Self::Stopped(_) => PluginErrorKind::Stopped,
        }
    }

    /// The raw payload supplied by the manifest, plugin, runtime, or OS.
    ///
    /// This is not a translated message and must not be matched as English.
    /// Producers may flatten mixed host and plugin details into this payload;
    /// frontends must leave it verbatim until a neutral descriptor is available.
    /// Variants without a payload return `None`.
    pub fn details(&self) -> Option<&str> {
        match self {
            Self::Manifest(details)
            | Self::Access(details)
            | Self::Incomplete(details)
            | Self::Damaged(details)
            | Self::Stopped(details) => Some(details.as_str()),
            Self::NotAPlugin | Self::TooNew | Self::TooLarge | Self::TooSlow => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stable_kinds_and_payloads_preserve_the_error_contract() {
        for (error, kind, key, details, display) in [
            (
                PluginError::NotAPlugin,
                PluginErrorKind::NotAPlugin,
                "not-a-plugin",
                None,
                "this is not a plugin for Lumenark",
            ),
            (
                PluginError::Manifest("bad manifest".into()),
                PluginErrorKind::Manifest,
                "manifest",
                Some("bad manifest"),
                "the description of the plugin is wrong: bad manifest",
            ),
            (
                PluginError::TooNew,
                PluginErrorKind::TooNew,
                "too-new",
                None,
                "the plugin needs a newer version of Lumenark",
            ),
            (
                PluginError::TooLarge,
                PluginErrorKind::TooLarge,
                "too-large",
                None,
                "the plugin file is too large",
            ),
            (
                PluginError::Access("network".into()),
                PluginErrorKind::Access,
                "access",
                Some("network"),
                "the plugin wants access to something that Lumenark does not allow: network",
            ),
            (
                PluginError::Incomplete("memory".into()),
                PluginErrorKind::Incomplete,
                "incomplete",
                Some("memory"),
                "the plugin is incomplete: memory",
            ),
            (
                PluginError::Damaged("wasm diagnostic".into()),
                PluginErrorKind::Damaged,
                "damaged",
                Some("wasm diagnostic"),
                "the plugin is damaged: wasm diagnostic",
            ),
            (
                PluginError::TooSlow,
                PluginErrorKind::TooSlow,
                "too-slow",
                None,
                "the plugin took too long",
            ),
            (
                PluginError::Stopped("trap diagnostic".into()),
                PluginErrorKind::Stopped,
                "stopped",
                Some("trap diagnostic"),
                "the plugin stopped with an error: trap diagnostic",
            ),
        ] {
            assert_eq!(error.kind(), kind);
            assert_eq!(kind.key(), key);
            assert_eq!(error.details(), details);
            assert_eq!(error.to_string(), display);
        }
    }
}
