//! Syncing shared projects with a Hub.
//!
//! The catalog finds and applies changes, and this file has the order: receive everything, and
//! only then send. The Hub refuses a change of a value if somebody else has changed it after what
//! this computer knows. So nobody replaces something that they have not seen.

use std::future::Future;

use lumenark_catalog::{Catalog, CatalogError, ReceiveOptions, Received, ReceivedChanges};
use lumenark_core::{MemberRights, NewSharedChange, SharedField, SharedOutcome};
use lumenark_hub::{ChangePage, HubClient, HubError, MAX_CHANGE_BYTES, MAX_CHANGES};
use tokio::runtime::Handle;
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

/// How many numbers before the last known one are asked for again from time to time. The Hub gives
/// numbers to changes before it stores them, so one can appear after a later one.
const OVERLAP: i64 = 200;

/// Why a sync did not finish. It can be repeated at any time.
#[derive(Debug, thiserror::Error)]
pub enum SyncError {
    #[error(transparent)]
    Hub(#[from] HubError),
    #[error(transparent)]
    Catalog(#[from] CatalogError),
    #[error("Stopped")]
    Cancelled,
}

/// The two requests of a sync, so that tests can replace the Hub.
pub trait Exchange {
    /// The changes after a number.
    fn receive(&mut self, project: Uuid, since: i64) -> Result<ChangePage, SyncError>;

    /// Send changes. `cursor` is the last one that this computer has received.
    fn send(
        &mut self,
        project: Uuid,
        cursor: i64,
        changes: &[NewSharedChange],
    ) -> Result<Vec<(Uuid, SharedOutcome)>, SyncError>;

    /// The project has another name. Others only see it in lists, so problems do not matter.
    fn rename(&mut self, _project: Uuid, _name: &str) {}
}

/// Sends the requests to a real Hub.
pub struct HubExchange<'a> {
    pub client: &'a HubClient,
    pub runtime: &'a Handle,
    pub cancel: &'a CancellationToken,
}

impl HubExchange<'_> {
    fn ask<T>(&self, request: impl Future<Output = Result<T, HubError>>) -> Result<T, SyncError> {
        self.runtime.block_on(async {
            tokio::select! {
                () = self.cancel.cancelled() => Err(SyncError::Cancelled),
                answer = request => Ok(answer?),
            }
        })
    }
}

impl Exchange for HubExchange<'_> {
    fn receive(&mut self, project: Uuid, since: i64) -> Result<ChangePage, SyncError> {
        self.ask(self.client.changes(project, since))
    }

    fn send(
        &mut self,
        project: Uuid,
        cursor: i64,
        changes: &[NewSharedChange],
    ) -> Result<Vec<(Uuid, SharedOutcome)>, SyncError> {
        self.ask(self.client.send_changes(project, cursor, changes))
    }

    fn rename(&mut self, project: Uuid, name: &str) {
        if let Err(e) = self.ask(self.client.rename_project(project, name)) {
            tracing::warn!("Cannot rename a project in the Hub: {e}");
        }
    }
}

/// Receive and send everything of a project. `report` has what is different here, also if there is
/// an error, because what was received until then is stored.
///
/// With `is_thorough`, changes that are probably known are received again.
pub fn sync_project(
    catalog: &Catalog,
    project: Uuid,
    exchange: &mut impl Exchange,
    options: ReceiveOptions,
    is_thorough: bool,
    report: &mut ReceivedChanges,
) -> Result<(), SyncError> {
    let result = exchange_all(catalog, project, exchange, options, is_thorough, report);
    if let Err(SyncError::Hub(HubError::AccessEnded)) = result {
        catalog.end_shared_project(project)?;
    }
    result
}

fn exchange_all(
    catalog: &Catalog,
    project: Uuid,
    exchange: &mut impl Exchange,
    options: ReceiveOptions,
    is_thorough: bool,
    report: &mut ReceivedChanges,
) -> Result<(), SyncError> {
    let mut overlap = if is_thorough { OVERLAP } else { 0 };
    loop {
        // The folder can be deleted at any time.
        let Some(shared) = catalog.shared_project(project)? else {
            return Ok(());
        };
        let mut cursor = (shared.cursor - overlap).max(0);
        overlap = 0;
        loop {
            let page = exchange.receive(project, cursor)?;
            let received = Received {
                changes: &page.changes,
                cursor: page.cursor,
            };
            let new = catalog.receive_changes(project, &received, options)?;
            report.images.extend(new.images);
            report.has_folders |= new.has_folders;
            if !page.has_more || page.cursor <= cursor {
                break;
            }
            cursor = page.cursor;
        }

        let changes = catalog.next_changes(project, MAX_CHANGES, MAX_CHANGE_BYTES)?;
        if changes.is_empty() {
            catalog.mark_synced(project)?;
            return Ok(());
        }
        let Some(shared) = catalog.shared_project(project)? else {
            return Ok(());
        };
        let outcomes = exchange.send(project, shared.cursor, &changes)?;
        if outcomes.is_empty() {
            return Err(HubError::Hub("Its answer cannot be read".into()).into());
        }
        catalog.finish_sending(project, &outcomes)?;

        let name = SharedField::Name.name();
        let new_name = changes.iter().find(|change| change.field == name);
        if let Some(new_name) = new_name.and_then(|change| change.value.as_ref()?.value.as_str())
            && shared.rights == MemberRights::Owner
        {
            exchange.rename(project, new_name);
        }
    }
}

#[cfg(test)]
mod tests;
