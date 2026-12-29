//! Keeps the keys of hosted AI providers (ADR-054) and of a Lumenark Hub (ADR-056) in the keychain
//! of the operating system.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use keyring_core::{CredentialStore, Entry, Error};
use lumenark_ai::{AiError, AiKeychainError, ApiKeySource};
use lumenark_core::ApiKey;
use tracing::warn;

use crate::app_folders::IS_DEVELOPMENT;

/// What the keychain shows as the owner of the keys. Development builds must not remove those of
/// the installed app.
const SERVICE: &str = if IS_DEVELOPMENT {
    "Lumenark (development)"
} else {
    "Lumenark"
};
/// Start of references to keys in the keychain, and to those that are only in memory.
const KEYCHAIN: &str = "keychain:";
const SESSION: &str = "session:";

type OpenKeychain = fn() -> keyring_core::Result<Arc<CredentialStore>>;

/// Stores keys. Every function can take long, because the system may ask for a password.
pub struct ApiKeyStore {
    open: OpenKeychain,
    /// Keys that were used or entered since the app was started, by name.
    known: Mutex<HashMap<String, ApiKey>>,
}

/// A stored key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavedKey {
    /// For the settings. Does not contain the key.
    pub reference: String,
    /// Why the key is forgotten when the app is closed, if it is. The stable
    /// keychain identity lets the app localize its own explanation without
    /// changing the legacy string API used by Hub flows.
    pub problem: Option<AiKeychainError>,
}

impl ApiKeyStore {
    /// Use the keychain of this system.
    pub fn new() -> Self {
        Self::with_keychain(open_keychain)
    }

    pub(crate) fn with_keychain(open: OpenKeychain) -> Self {
        Self {
            open,
            known: Mutex::default(),
        }
    }

    fn known(&self) -> MutexGuard<'_, HashMap<String, ApiKey>> {
        self.known.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn entry(&self, name: &str) -> keyring_core::Result<Entry> {
        Entry::new_in_store(&(self.open)()?, SERVICE, name)
    }

    /// Store a key under this name. Without a keychain, it is only kept until the app is closed,
    /// and never written to a file.
    pub fn save(&self, name: &str, key: &ApiKey) -> SavedKey {
        let entry = self.entry(name);
        let result = entry.and_then(|entry| entry.set_password(key.expose()));
        self.known().insert(name.to_string(), key.clone());
        let (start, problem) = match result {
            Ok(()) => (KEYCHAIN, None),
            Err(e) => {
                warn!(error = %e, "The API key cannot be stored in the keychain");
                (SESSION, Some(keychain_problem(&e)))
            }
        };
        SavedKey {
            reference: format!("{start}{name}"),
            problem,
        }
    }

    /// Store a key under this name, or fail without keeping it, not even in memory. For keys that
    /// users cannot enter again.
    pub fn save_permanently(&self, name: &str, key: &ApiKey) -> Result<(), String> {
        let entry = self.entry(name);
        entry
            .and_then(|entry| entry.set_password(key.expose()))
            .map_err(|e| {
                warn!(error = %e, "The key cannot be stored in the keychain");
                explain(&e)
            })?;
        self.known().insert(name.to_string(), key.clone());
        Ok(())
    }

    /// The key that was stored with [`save_permanently`](Self::save_permanently), if there is one.
    pub fn find(&self, name: &str) -> Result<Option<ApiKey>, String> {
        if let Some(key) = self.known().get(name) {
            return Ok(Some(key.clone()));
        }
        match self.entry(name).and_then(|entry| entry.get_password()) {
            Ok(text) => {
                let key = ApiKey::new(&text);
                if let Some(key) = &key {
                    self.known().insert(name.to_string(), key.clone());
                }
                Ok(key)
            }
            Err(Error::NoEntry) => Ok(None),
            Err(e) => {
                warn!(error = %e, "The key cannot be read from the keychain");
                Err(explain(&e))
            }
        }
    }

    /// Delete a key that was stored under this name.
    pub fn forget(&self, name: &str) -> Result<(), String> {
        self.remove(&format!("{KEYCHAIN}{name}"))
    }

    /// Delete the key that `reference` refers to, retaining the legacy string
    /// result for Hub and other existing callers.
    pub fn remove(&self, reference: &str) -> Result<(), String> {
        self.remove_detailed(reference)
            .map_err(|error| error.to_string())
    }

    /// Delete a key while retaining its stable keychain failure identity for
    /// the AI settings boundary.
    pub fn remove_detailed(&self, reference: &str) -> Result<(), AiKeychainError> {
        let (is_stored, name) = parse(reference);
        self.known().remove(name);
        if !is_stored {
            return Ok(());
        }
        match self.entry(name).and_then(|entry| entry.delete_credential()) {
            Ok(()) | Err(Error::NoEntry) => Ok(()),
            Err(e) => Err(keychain_problem(&e)),
        }
    }

    /// Whether the key is only known until the app is closed.
    pub fn is_temporary(reference: &str) -> bool {
        !parse(reference).0
    }
}

impl Default for ApiKeyStore {
    fn default() -> Self {
        Self::new()
    }
}

impl ApiKeyStore {
    fn api_key_problem(&self, reference: &str) -> Result<ApiKey, AiKeychainError> {
        let (is_stored, name) = parse(reference);
        if let Some(key) = self.known().get(name) {
            return Ok(key.clone());
        }
        if !is_stored {
            return Err(AiKeychainError::Missing);
        }
        let text = match self.entry(name).and_then(|entry| entry.get_password()) {
            Ok(text) => text,
            Err(Error::NoEntry) => return Err(AiKeychainError::Missing),
            Err(e) => {
                warn!(error = %e, "The API key cannot be read from the keychain");
                return Err(keychain_problem(&e));
            }
        };
        let key = ApiKey::new(&text).ok_or(AiKeychainError::Missing)?;
        self.known().insert(name.to_string(), key.clone());
        Ok(key)
    }
}

impl ApiKeySource for ApiKeyStore {
    fn api_key(&self, reference: &str) -> Result<ApiKey, String> {
        self.api_key_problem(reference)
            .map_err(|error| error.to_string())
    }

    fn api_key_detailed(&self, reference: &str) -> Result<ApiKey, AiError> {
        self.api_key_problem(reference).map_err(AiError::Keychain)
    }
}

/// Whether the key is in the keychain, and its name.
fn parse(reference: &str) -> (bool, &str) {
    match reference.strip_prefix(KEYCHAIN) {
        Some(name) => (true, name),
        None => (false, reference.strip_prefix(SESSION).unwrap_or(reference)),
    }
}

/// Classify the OS keychain failure without retaining its potentially
/// sensitive backend diagnostic. The legacy display text stays byte-identical.
fn keychain_problem(e: &Error) -> AiKeychainError {
    match e {
        Error::NoStorageAccess(_) => AiKeychainError::LockedOrUnavailable,
        _ => AiKeychainError::NotWorking,
    }
}

/// Never contains the key, unlike the details of some errors.
fn explain(e: &Error) -> String {
    keychain_problem(e).to_string()
}

#[cfg(target_os = "macos")]
fn open_keychain() -> keyring_core::Result<Arc<CredentialStore>> {
    Ok(apple_native_keyring_store::keychain::Store::new()?)
}

#[cfg(windows)]
fn open_keychain() -> keyring_core::Result<Arc<CredentialStore>> {
    Ok(windows_native_keyring_store::Store::new()?)
}

/// The Secret Service, for example GNOME Keyring or KWallet.
#[cfg(all(unix, not(target_os = "macos")))]
fn open_keychain() -> keyring_core::Result<Arc<CredentialStore>> {
    Ok(zbus_secret_service_keyring_store::Store::new()?)
}

#[cfg(test)]
mod tests {
    use std::sync::LazyLock;

    use super::*;

    const NAME: &str = "mistral-cloud https://api.mistral.ai";

    fn key() -> ApiKey {
        ApiKey::new("sk-secret").unwrap()
    }

    #[test]
    fn test_keys_are_in_the_keychain() {
        // Not the one of the user.
        static KEYCHAIN: LazyLock<Arc<CredentialStore>> =
            LazyLock::new(|| keyring_core::mock::Store::new().unwrap());
        let open = || Ok(Arc::clone(&*KEYCHAIN));
        let store = ApiKeyStore::with_keychain(open);
        let saved = store.save(NAME, &key());
        assert_eq!(saved.problem, None);
        assert!(!ApiKeyStore::is_temporary(&saved.reference));
        assert!(!format!("{saved:?}").contains("secret"));

        // After the app was started again.
        let store = ApiKeyStore::with_keychain(open);
        assert_eq!(store.api_key(&saved.reference), Ok(key()));
        store.remove(&saved.reference).unwrap();
        assert!(store.api_key(&saved.reference).is_err());
        store.remove(&saved.reference).unwrap();
    }

    #[test]
    fn test_without_a_keychain_keys_are_forgotten() {
        let open = || Err(Error::NoStorageAccess("sk-secret".into()));
        let store = ApiKeyStore::with_keychain(open);
        let saved = store.save(NAME, &key());
        let problem = saved.problem.unwrap();
        assert_eq!(problem, AiKeychainError::LockedOrUnavailable);
        assert!(!problem.to_string().contains("secret"));
        assert!(ApiKeyStore::is_temporary(&saved.reference));
        assert_eq!(store.api_key(&saved.reference), Ok(key()));

        let store = ApiKeyStore::with_keychain(open);
        assert!(store.api_key(&saved.reference).is_err());
        assert!(store.api_key(&format!("keychain:{NAME}")).is_err());
        assert!(store.remove(&saved.reference).is_ok());
    }

    /// Needs a keychain that is unlocked: `cargo test -p lumenark-services -- --ignored keychain`.
    #[test]
    #[ignore = "changes the keychain of the user"]
    fn test_the_keychain_of_this_system() {
        let name = "test https://test.invalid";
        let saved = ApiKeyStore::new().save(name, &key());
        assert_eq!(saved.problem, None);
        let store = ApiKeyStore::new();
        assert_eq!(store.api_key(&saved.reference), Ok(key()));
        store.remove(&saved.reference).unwrap();
        assert!(ApiKeyStore::new().api_key(&saved.reference).is_err());
    }
}
