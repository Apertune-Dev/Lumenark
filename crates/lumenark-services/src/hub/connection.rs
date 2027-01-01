//! Connecting this computer with a Hub.
//!
//! The key is created here and stored in the keychain *before* the Hub gets it. If the answer of
//! the Hub is lost, the key may work already, and it could be the only one that ever does. So it
//! stays in the keychain, and is tried first the next time.

use std::sync::Arc;

use lumenark_core::{ApiKey, MemberRights};
use lumenark_hub::{
    Computer, HubAddress, HubClient, HubError, HubMember, HubProject, HubVersion, PairingCode,
    TrustedCertificate,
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
    /// As another person, with an invitation to a project of somebody.
    Join { code: String },
    /// With the recovery code. All other computers lose their access.
    Recover { code: String },
}

/// The computers of the user, while this one is connected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HubStatus {
    pub version: HubVersion,
    pub computers: Vec<Computer>,
    /// Others cannot create projects and galleries.
    pub is_hub_owner: bool,
}

/// Whether this computer has access already.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HubCheck {
    Connected(HubStatus),
    /// The Hub works, and needs a [`HubSetup`].
    NeedsSetup(HubVersion),
}

/// A computer that was just connected.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct NewConnection {
    pub status: HubStatus,
    /// Of the key of this computer. `None` if nobody knows, because an answer was lost.
    pub key_id: Option<Uuid>,
    /// Must be shown to the user, because it cannot be requested again.
    pub recovery_code: Option<String>,
    /// Whether there should be a recovery code, but the answer with it was lost, or the Hub is too
    /// old to replace one that was used up.
    pub lost_recovery_code: bool,
    /// What the user can use now after an invitation. Empty if nobody knows, because an answer was
    /// lost.
    pub projects: Vec<HubProject>,
}

/// One Hub, and the key of this computer for it.
#[derive(Clone)]
pub struct HubConnection {
    address: HubAddress,
    keys: Arc<ApiKeyStore>,
    /// Certificates that the user trusts by fingerprint, next to those of the system (ADR-070).
    trusted: Arc<Vec<TrustedCertificate>>,
}

impl HubConnection {
    pub fn new(
        address: HubAddress,
        keys: Arc<ApiKeyStore>,
        trusted: Vec<TrustedCertificate>,
    ) -> Self {
        Self {
            address,
            keys,
            trusted: Arc::new(trusted),
        }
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
        let trusted = Arc::clone(&self.trusted);
        tokio::task::spawn_blocking(move || HubClient::new(address, &trusted))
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
            Ok(client) => client
                .computers()
                .await
                .map(|computers| (client, computers)),
            Err(e) => Err(e),
        };
        match computers {
            Ok((client, computers)) => Ok(HubCheck::Connected(HubStatus {
                version,
                computers,
                is_hub_owner: is_hub_owner(&client).await,
            })),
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
                let lost_recovery_code =
                    matches!(setup, HubSetup::First | HubSetup::Recover { .. });
                let projects = match setup {
                    HubSetup::Join { .. } => self.projects().await.unwrap_or_default(),
                    _ => Vec::new(),
                };
                return Ok(NewConnection {
                    status,
                    key_id,
                    recovery_code: None,
                    lost_recovery_code,
                    projects,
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
            HubSetup::Join { code } => client.join(computer, code, name).await.map(|id| (id, None)),
            HubSetup::Recover { code } => client
                .recover(computer, code)
                .await
                .map(|recovered| (recovered.key_id, recovered.recovery_code)),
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
        let (status, projects) = finish_setup(&client, version, &setup, name).await;
        Ok(NewConnection {
            status,
            key_id: Some(key_id),
            lost_recovery_code: recovery_code.is_none()
                && matches!(setup, HubSetup::Recover { .. }),
            recovery_code,
            projects,
        })
    }

    /// A code for another computer of the same person. It gives all of their rights.
    pub async fn create_pairing_code(&self) -> Result<PairingCode, HubError> {
        self.client().await?.create_pairing_code().await
    }

    /// Replace the recovery code of the Hub. The earlier one stops working. If the answer is lost,
    /// there is none that anybody knows.
    pub async fn create_recovery_code(&self) -> Result<String, HubError> {
        self.client().await?.create_recovery_code().await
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

    /// A code that one other person can join a project with.
    pub async fn invite(&self, id: Uuid, rights: MemberRights) -> Result<PairingCode, HubError> {
        self.client().await?.invite(id, rights).await
    }

    /// Join a project of somebody else.
    pub async fn accept_invitation(&self, code: &str) -> Result<HubProject, HubError> {
        let client = self.client().await?;
        let id = client.accept_invitation(code).await?;
        client.project(id).await
    }

    /// A project as the Hub knows it now, with the other people in it.
    pub async fn members(&self, id: Uuid) -> Result<(HubProject, Vec<HubMember>), HubError> {
        let client = self.client().await?;
        Ok((client.project(id).await?, client.members(id).await?))
    }

    pub async fn set_member_rights(
        &self,
        id: Uuid,
        member: &HubMember,
        rights: MemberRights,
    ) -> Result<(), HubError> {
        let client = self.client().await?;
        client.set_member_rights(id, member, rights).await
    }

    pub async fn remove_member(&self, id: Uuid, member: &HubMember) -> Result<(), HubError> {
        match self.client().await?.remove_member(id, member).await {
            // They left in the meantime.
            Err(HubError::NotFound) => Ok(()),
            result => result,
        }
    }

    pub async fn set_deletes_files(&self, id: Uuid, deletes_files: bool) -> Result<(), HubError> {
        let client = self.client().await?;
        client.set_deletes_files(id, deletes_files).await
    }

    /// Stop being a member of a project, with all computers of the user.
    pub async fn leave_project(&self, id: Uuid) -> Result<(), HubError> {
        match self.client().await?.leave_project(id).await {
            // The user is no member any more.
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

/// Tell the Hub the name of the user, and ask what a new computer can use. The computer is connected
/// now. Whatever fails here must not hide the recovery code.
async fn finish_setup(
    client: &HubClient,
    version: HubVersion,
    setup: &HubSetup,
    name: &str,
) -> (HubStatus, Vec<HubProject>) {
    if let Err(e) = client.set_name(name).await {
        warn!(error = %e, "The Hub did not get the name of the user");
    }
    let computers = client.computers().await.unwrap_or_else(|e| {
        warn!(error = %e, "The Hub did not list the connected computers");
        Vec::new()
    });
    let mut projects = Vec::new();
    let is_hub_owner = match setup {
        HubSetup::First | HubSetup::Recover { .. } => true,
        HubSetup::Add { .. } => is_hub_owner(client).await,
        HubSetup::Join { .. } => {
            projects = client.projects().await.unwrap_or_else(|e| {
                warn!(error = %e, "The Hub did not list the project of an invitation");
                Vec::new()
            });
            false
        }
    };
    let status = HubStatus {
        version,
        computers,
        is_hub_owner,
    };
    (status, projects)
}

/// Assumes that they are if the Hub does not say. It refuses what the user cannot do anyway.
async fn is_hub_owner(client: &HubClient) -> bool {
    client.is_hub_owner().await.unwrap_or_else(|e| {
        warn!(error = %e, "Cannot ask who owns the Hub");
        true
    })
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
