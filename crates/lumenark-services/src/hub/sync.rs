//! Syncing shared projects with a Hub.
//!
//! The catalog finds and applies changes, and this file has the order: receive everything, and
//! only then send. The Hub refuses a change of a value if somebody else has changed it after what
//! this computer knows. So nobody replaces something that they have not seen.

use std::collections::HashSet;
use std::future::Future;
use std::time::{Duration, Instant};

use lumenark_catalog::{Catalog, CatalogError, ReceiveOptions, Received, ReceivedChanges};
use lumenark_core::{MemberRights, NewSharedChange, SharedField, SharedOutcome};
use lumenark_hub::{ChangePage, HubClient, HubError, MAX_CHANGE_BYTES, MAX_CHANGES, MAX_PAGE};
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
    /// How long sending took.
    pub sending: Duration,
    /// How many changes to ask for at once.
    page: usize,
}

impl<'a> HubExchange<'a> {
    pub fn new(client: &'a HubClient, runtime: &'a Handle, cancel: &'a CancellationToken) -> Self {
        Self {
            client,
            runtime,
            cancel,
            sending: Duration::ZERO,
            page: MAX_PAGE,
        }
    }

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
        let mut page = self.page;
        let changes = self.ask(self.client.changes(project, since, &mut page));
        self.page = page;
        changes
    }

    fn send(
        &mut self,
        project: Uuid,
        cursor: i64,
        changes: &[NewSharedChange],
    ) -> Result<Vec<(Uuid, SharedOutcome)>, SyncError> {
        let start = Instant::now();
        let outcomes = self.ask(self.client.send_changes(project, cursor, changes));
        self.sending += start.elapsed();
        outcomes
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
    // If the user goes on with the same values meanwhile, only the last ones are sent later.
    let mut sent = HashSet::new();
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

        let changes = catalog.next_changes(project, MAX_CHANGES, MAX_CHANGE_BYTES, &sent)?;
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
        let accepted = outcomes.iter().filter(|(_, outcome)| {
            // The others are not finished.
            matches!(outcome, SharedOutcome::Accepted(_))
        });
        let accepted: HashSet<_> = accepted.map(|(id, _)| *id).collect();
        let accepted = changes.iter().filter(|c| accepted.contains(&c.id));
        sent.extend(accepted.map(|change| (change.record, change.field.clone())));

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
