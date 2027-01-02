//! What assistants change in the catalog through the MCP server, which is a program of its own.
//!
//! The app and the server can be open at the same time. The server records every change in the
//! audit log of the catalog, so the app only has to look for new records there (ADR-055).

use std::path::Path;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::thread::JoinHandle;
use std::time::Duration;

use lumenark_catalog::{AuditEntry, AuditOutcome, Catalog, CatalogError};
use lumenark_core::ImageId;
use tracing::{debug, warn};

use crate::error::ServiceError;

mod settings;

pub use settings::{AssistantImport, AssistantSettings};

/// Tools that only start or stop something. What that changes has its own record later.
const WITHOUT_CHANGE: [&str; 3] = ["import_folder", "import_stop", "ai_auto_tag"];
/// How often to look for changes.
const INTERVAL: Duration = Duration::from_secs(1);

/// Something that an assistant did.
#[derive(Debug, Clone, PartialEq)]
pub struct AssistantChange {
    /// The photos that it was about. Empty for a new folder.
    pub photos: Vec<ImageId>,
    /// Whether the edits of these photos changed, and not only ratings or keywords.
    pub changes_edits: bool,
}

impl AssistantChange {
    fn new(entry: &AuditEntry) -> Option<Self> {
        // Something may have changed even if the outcome is a failure or unknown.
        let has_changed = entry.outcome != AuditOutcome::Rejected
            && !WITHOUT_CHANGE.contains(&entry.tool.as_str());
        has_changed.then(|| Self {
            photos: entry
                .target_ids
                .iter()
                .filter_map(|id| id.parse().ok().map(ImageId))
                .collect(),
            changes_edits: [
                "develop_",
                "ai_mask_",
                "ai_denoise",
                "ai_sharpen",
                "ai_enlarge",
            ]
            .iter()
            .any(|start| entry.tool.starts_with(start)),
        })
    }
}

/// Finds changes by assistants until it is dropped.
pub struct AssistantWatch {
    changes: Receiver<AssistantChange>,
    /// Ends the thread when it is dropped.
    stop: Option<Sender<()>>,
    thread: Option<JoinHandle<()>>,
}

impl AssistantWatch {
    /// Look for changes after this moment. Calls `on_change` from another thread when there are
    /// some.
    pub fn start(
        catalog: &Catalog,
        on_change: impl Fn() + Send + 'static,
    ) -> Result<Self, ServiceError> {
        let seen = catalog.latest_finished_audit()?;
        let path = catalog.path().to_path_buf();
        let (stop, stopped) = channel::<()>();
        let (sender, changes) = channel();
        let work = move || {
            let result = watch(&path, seen, &stopped, |change| {
                let is_wanted = sender.send(change).is_ok();
                on_change();
                is_wanted
            });
            if let Err(e) = result {
                warn!(error = %e, "Changes by assistants are not shown");
            }
        };
        let thread = std::thread::Builder::new()
            .name("assistants".into())
            .spawn(work)?;
        Ok(Self {
            changes,
            stop: Some(stop),
            thread: Some(thread),
        })
    }

    /// The next change that was not returned yet.
    pub fn next_change(&self) -> Option<AssistantChange> {
        self.changes.try_recv().ok()
    }
}

impl Drop for AssistantWatch {
    /// Waits until the catalog is closed, because it may be replaced next.
    fn drop(&mut self) {
        self.stop = None;
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn watch(
    path: &Path,
    mut seen: i64,
    stopped: &Receiver<()>,
    mut report: impl FnMut(AssistantChange) -> bool,
) -> Result<(), CatalogError> {
    let catalog = Catalog::open(path)?;
    while stopped.recv_timeout(INTERVAL) == Err(RecvTimeoutError::Timeout) {
        let entries = match catalog.finished_audits_after(seen) {
            Ok(entries) => entries,
            Err(e) => {
                // Probably something else is using the catalog.
                debug!(error = %e, "Failed to look for changes by assistants");
                continue;
            }
        };
        for entry in entries {
            seen = entry.id;
            if let Some(change) = AssistantChange::new(&entry)
                && !report(change)
            {
                return Ok(());
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use lumenark_catalog::AuditRecord;

    use super::*;

    fn record(catalog: &Catalog, tool: &str, targets: &[String], outcome: AuditOutcome) {
        let record = AuditRecord {
            transport: "stdio",
            actor: "test",
            tool,
            target_ids: targets,
            detail: None,
        };
        let id = catalog.begin_audit(record).unwrap();
        catalog.finish_audit(id, outcome, None).unwrap();
    }

    #[test]
    fn test_new_changes_are_found() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.lumcat");
        let catalog = Catalog::create(&path).unwrap();
        let id = ImageId::new();
        let targets = [id.to_string()];
        record(&catalog, "library_flag", &targets, AuditOutcome::Success);

        let (sender, called) = channel();
        let watch = AssistantWatch::start(&catalog, move || {
            let _ = sender.send(());
        });
        let watch = watch.unwrap();
        // Another program has a connection of its own.
        let other = Catalog::open(&path).unwrap();
        record(&other, "library_flag", &targets, AuditOutcome::Rejected);
        record(&other, "ai_auto_tag", &targets, AuditOutcome::Success);
        record(
            &other,
            "develop_create_layer",
            &targets,
            AuditOutcome::Success,
        );
        called.recv_timeout(Duration::from_secs(60)).unwrap();
        let expected = AssistantChange {
            photos: vec![id],
            changes_edits: true,
        };
        assert_eq!(watch.next_change(), Some(expected));
        assert_eq!(watch.next_change(), None);
        record(&other, "ai_enlarge", &targets, AuditOutcome::Success);
        called.recv_timeout(Duration::from_secs(60)).unwrap();
        assert!(watch.next_change().unwrap().changes_edits);

        // It ends at once, so that a backup can replace the catalog.
        let start = Instant::now();
        drop(watch);
        assert!(start.elapsed() < INTERVAL);
    }
}
