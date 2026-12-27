//! Connecting this computer with a Hub.
//!
//! The key is created here and stored in the keychain *before* the Hub gets it. If the answer of
//! the Hub is lost, the key may work already, and it could be the only one that ever does. So it
//! stays in the keychain, and is tried first the next time.

use std::sync::Arc;

use lumenark_core::ApiKey;
use lumenark_hub::{
    Computer, HubAddress, HubClient, HubError, HubProject, HubVersion, PairingCode,
};
use tracing::warn;
use uuid::Uuid;

use crate::ApiKeyStore;

const KEY_BYTES: usize = 32;

/// How this computer gets access.
#[derive(Clone, PartialEq, Eq)]
pub enum HubSetup {
    /// The Hub is new, and this is the first computer.
    First,
    /// With a code of a connected computer of the same person.
    Add { code: String },
    /// With the recovery code. All other computers lose their access.
    Recover { code: String },
}

/// The computers of the user, while this one is connected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HubStatus {
    pub version: HubVersion,
    pub computers: Vec<Computer>,
}

/// Whether this computer has access already.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HubCheck {
    Connected(HubStatus),
    /// The Hub works, and needs a [`HubSetup`].
    NeedsSetup(HubVersion),
}

/// A computer that was just connected.
#[derive(Clone, PartialEq, Eq)]
pub struct NewConnection {
    pub status: HubStatus,
    /// Of the key of this computer. `None` if nobody knows, because an answer was lost.
    pub key_id: Option<Uuid>,
    /// Must be shown to the user, because it cannot be requested again.
    pub recovery_code: Option<String>,
    /// Whether there should be a recovery code, but the answer with it was lost.
    pub lost_recovery_code: bool,
}

/// One Hub, and the key of this computer for it.
#[derive(Clone)]
pub struct HubConnection {
    address: HubAddress,
    keys: Arc<ApiKeyStore>,
}

impl HubConnection {
    pub fn new(address: HubAddress, keys: Arc<ApiKeyStore>) -> Self {
        Self { address, keys }
    }

    /// Address of the Hub, to tell whose galleries are whose.
    pub fn server(&self) -> &str {
        self.address.origin()
    }

    /// Name of the key in the keychain. It contains the server, so that another one never gets it.
    pub(super) fn key_name(&self) -> String {
        format!("hub {}", self.address.origin())
    }

    /// Use the keychain, which can ask the user for a password.
    async fn with_keys<T: Send + 'static>(
        &self,
        work: impl FnOnce(&ApiKeyStore, &str) -> Result<T, String> + Send + 'static,
    ) -> Result<T, HubError> {
        let (keys, name) = (Arc::clone(&self.keys), self.key_name());
        tokio::task::spawn_blocking(move || work(&keys, &name))
            .await
            .map_err(|e| HubError::Local(e.to_string()))?
            .map_err(HubError::Local)
    }

    /// Reads the certificates of the system, which can take a moment.
    async fn open(&self) -> Result<HubClient, HubError> {
        let address = self.address.clone();
        tokio::task::spawn_blocking(move || HubClient::new(address))
            .await
            .map_err(|e| HubError::Local(e.to_string()))?
    }

    /// Sends the key of this computer. Fails if there is none.
    pub(super) async fn client(&self) -> Result<HubClient, HubError> {
        let key = self.with_keys(ApiKeyStore::find).await?;
        let key = key.ok_or(HubError::KeyRefused)?;
        Ok(self.open().await?.with_key(key))
    }

    /// Check the address and the version, and then the key of this computer, if it has one.
    pub async fn check(&self) -> Result<HubCheck, HubError> {
        let version = self.open().await?.version().await?;
        let computers = match self.client().await {
            Ok(client) => client.computers().await,
            Err(e) => Err(e),
        };
        match computers {
            Ok(computers) => Ok(HubCheck::Connected(HubStatus { version, computers })),
            Err(HubError::KeyRefused) => Ok(HubCheck::NeedsSetup(version)),
            Err(e) => Err(e),
        }
    }

    /// Get access for this computer. `computer` is its name for the user, and `name` that of the
    /// user for others.
    pub async fn set_up(
        &self,
        setup: HubSetup,
        computer: &str,
        name: &str,
    ) -> Result<NewConnection, HubError> {
        let version = match self.check().await? {
            // An earlier answer of the Hub was lost.
            HubCheck::Connected(status) => {
                let key_id = find_own_key(&status.computers, computer, None);
                let lost_recovery_code = setup == HubSetup::First;
                return Ok(NewConnection {
                    status,
                    key_id,
                    recovery_code: None,
                    lost_recovery_code,
                });
            }
            HubCheck::NeedsSetup(version) => version,
        };
        let key = new_key()?;
        let saved = key.clone();
        self.with_keys(move |keys, name| {
            keys.save_permanently(name, &saved).map_err(|e| {
                format!("{e}. Lumenark needs it for the key of the Hub, so nothing was sent")
            })
        })
        .await?;
        let client = self.open().await?.with_key(key);
        let result = match &setup {
            HubSetup::First => client.enroll(computer).await.map(|enrolled| {
                let code = Some(enrolled.recovery_code);
                (enrolled.key_id, code)
            }),
            HubSetup::Add { code } => client.pair(computer, code).await.map(|id| (id, None)),
            HubSetup::Recover { code } => client.recover(computer, code).await.map(|id| (id, None)),
        };
        let (key_id, recovery_code) = match result {
            Ok(connected) => connected,
            Err(e) => {
                if !e.is_uncertain()
                    && let Err(e) = self.with_keys(ApiKeyStore::forget).await
                {
                    // It has no access, and is replaced the next time.
                    warn!(error = %e, "Failed to delete an unused key of a Hub");
                }
                return Err(e);
            }
        };
        // The computer is connected now. Whatever fails after this must not hide the recovery code.
        if let Err(e) = client.set_name(name).await {
            warn!(error = %e, "The Hub did not get the name of the user");
        }
        let computers = client.computers().await.unwrap_or_else(|e| {
            warn!(error = %e, "The Hub did not list the connected computers");
            Vec::new()
        });
        Ok(NewConnection {
            status: HubStatus { version, computers },
            key_id: Some(key_id),
            recovery_code,
            lost_recovery_code: false,
        })
    }

    /// A code for another computer of the same person. It gives all of their rights.
    pub async fn create_pairing_code(&self) -> Result<PairingCode, HubError> {
        self.client().await?.create_pairing_code().await
    }

    /// The projects in the Hub that the user has access to.
    pub async fn projects(&self) -> Result<Vec<HubProject>, HubError> {
        self.client().await?.projects().await
    }

    pub async fn create_project(
        &self,
        name: &str,
        has_originals: bool,
    ) -> Result<HubProject, HubError> {
        let client = self.client().await?;
        client.create_project(name, has_originals).await
    }

    /// Stop sharing a project for everybody. They keep what they have.
    pub async fn delete_project(&self, id: Uuid) -> Result<(), HubError> {
        match self.client().await?.delete_project(id).await {
            // Somebody else did it.
            Err(HubError::NotFound | HubError::AccessEnded) => Ok(()),
            result => result,
        }
    }

    pub async fn set_name(&self, name: &str) -> Result<(), HubError> {
        self.client().await?.set_name(name).await
    }

    /// Take the access from another computer, and list the remaining ones.
    pub async fn remove_computer(&self, id: Uuid) -> Result<Vec<Computer>, HubError> {
        let client = self.client().await?;
        client.revoke(id).await?;
        client.computers().await
    }

    /// Take the access from this computer and delete its key. If the Hub cannot be reached, the
    /// key stays, so that the user can try again.
    pub async fn disconnect(&self, key_id: Uuid) -> Result<(), HubError> {
        match self.client().await {
            Ok(client) => match client.revoke(key_id).await {
                Ok(()) | Err(HubError::KeyRefused) => {}
                Err(e) => return Err(e),
            },
            Err(HubError::KeyRefused) => {}
            Err(e) => return Err(e),
        }
        self.forget().await
    }

    /// Delete the key from this computer without telling the Hub.
    pub async fn forget(&self) -> Result<(), HubError> {
        self.with_keys(ApiKeyStore::forget).await
    }
}

/// The key of this computer in the list of the Hub: the known one, or the only one with its name.
pub fn find_own_key(computers: &[Computer], name: &str, known: Option<Uuid>) -> Option<Uuid> {
    if let Some(known) = known {
        return Some(known);
    }
    let mut same = computers.iter().filter(|computer| computer.label == name);
    let found = same.next()?;
    same.next().is_none().then_some(found.id)
}

/// Random, as the Hub needs it: 32 bytes in hexadecimal digits.
fn new_key() -> Result<ApiKey, HubError> {
    let failed = || HubError::Local("This computer cannot create a key".into());
    let mut bytes = [0; KEY_BYTES];
    getrandom::fill(&mut bytes).map_err(|_| failed())?;
    let text: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
    ApiKey::new(&text).ok_or_else(failed)
}

#[cfg(test)]
mod tests;
