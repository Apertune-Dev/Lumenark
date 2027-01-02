//! Working with a Lumenark Hub, a server that users run themselves (ADR-056).
//!
//! The requests are in `lumenark-hub`. Nothing here runs unless the user turned the Hub on, which
//! the frontend checks.

use std::time::Duration;

mod connection;
mod feedback;
mod gallery;
mod project_watch;
mod received_files;
mod shared_files;
mod sync;

/// A Hub could ask for any time with `Retry-After`, but the application waits no longer than
/// this, so that a malicious Hub cannot stop the syncing.
const MAX_BUSY: Duration = Duration::from_secs(15 * 60);

pub use connection::{HubCheck, HubConnection, HubSetup, HubStatus, NewConnection, find_own_key};
pub use feedback::ReceivedFeedback;
pub use gallery::{PublishProgress, PublishStatus, PublishWait, publish_estimate};
pub use project_watch::{
    FeedbackNews, ProjectState, ProjectWatch, SyncReport, WatchStatus, shared_settings,
};
pub use received_files::{DeletedPhotos, delete_received_photos};
pub use shared_files::{load_preview, preview_path};
pub use sync::{Exchange, HubExchange, SyncError, sync_project};
