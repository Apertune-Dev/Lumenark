//! Working with a Lumenark Hub, a server that users run themselves (ADR-056).
//!
//! The requests are in `lumenark-hub`. Nothing here runs unless the user turned the Hub on, which
//! the frontend checks.

mod connection;
mod feedback;
mod gallery;
mod project_watch;
mod shared_files;
mod sync;

pub use connection::{HubCheck, HubConnection, HubSetup, HubStatus, NewConnection, find_own_key};
pub use feedback::ReceivedFeedback;
pub use gallery::{PublishProgress, PublishStatus, PublishWait, publish_estimate};
pub use project_watch::{ProjectState, ProjectWatch, SyncReport, WatchStatus};
pub use shared_files::{load_preview, preview_path};
pub use sync::{Exchange, HubExchange, SyncError, sync_project};
