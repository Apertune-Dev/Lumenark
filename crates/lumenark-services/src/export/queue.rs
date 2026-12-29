//! Photos that wait for their export, kept until the next start.

use std::io::ErrorKind;
use std::path::PathBuf;

use lumenark_core::{FolderId, ImageId};
use serde::{Deserialize, Serialize};
use tracing::warn;

use crate::export::ExportDestination;

/// Photos without an exported file.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct StoredQueue {
    /// The project whose watermark is used.
    pub project: Option<FolderId>,
    /// The virtual folder that the photos were exported from.
    pub place: Option<FolderId>,
    /// Where the files go, if a project suggested it. Otherwise, the settings of the app say it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub files: Option<ExportFiles>,
    pub photos: Vec<StoredPhoto>,
}

/// Where exported files go.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportFiles {
    pub destination: ExportDestination,
    pub folder: Option<PathBuf>,
}

impl ExportFiles {
    /// Whether nothing is missing.
    pub fn is_complete(&self) -> bool {
        !self.destination.needs_folder() || self.folder.is_some()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StoredPhoto {
    pub id: ImageId,
    /// Name of the exported file without extension, once the export was started.
    #[serde(default)]
    pub name: Option<String>,
    /// Why the export failed.
    #[serde(default)]
    pub problem: Option<String>,
}

/// The file that contains the queue. It does not exist while the queue is empty.
#[derive(Debug)]
pub struct ExportQueueFile {
    path: PathBuf,
    /// What the file contains, to write only changes.
    stored: StoredQueue,
}

impl ExportQueueFile {
    /// Read the queue. It is empty if there is no file or it is damaged.
    pub fn load(path: PathBuf) -> (Self, StoredQueue) {
        let stored: StoredQueue = match std::fs::read(&path) {
            Ok(content) => serde_json::from_slice(&content).unwrap_or_else(|e| {
                warn!(error = %e, "The export queue is damaged, using an empty one");
                StoredQueue::default()
            }),
            Err(e) => {
                if e.kind() != ErrorKind::NotFound {
                    warn!(error = %e, "Failed to read the export queue");
                }
                StoredQueue::default()
            }
        };
        let file = Self {
            path,
            stored: stored.clone(),
        };
        (file, stored)
    }

    /// Write the queue if it changed.
    pub fn save(&mut self, queue: StoredQueue) -> std::io::Result<()> {
        if queue == self.stored {
            return Ok(());
        }
        if queue.photos.is_empty() {
            match std::fs::remove_file(&self.path) {
                Err(e) if e.kind() != ErrorKind::NotFound => return Err(e),
                _ => {}
            }
        } else {
            if let Some(folder) = self.path.parent() {
                std::fs::create_dir_all(folder)?;
            }
            // The app could end while it writes.
            let partial = self.path.with_extension("tmp");
            std::fs::write(&partial, serde_json::to_vec(&queue)?)?;
            std::fs::rename(&partial, &self.path)?;
        }
        self.stored = queue;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_queue_is_kept_until_it_is_empty() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("data/queue.json");
        let (mut file, stored) = ExportQueueFile::load(path.clone());
        assert_eq!(stored, StoredQueue::default());
        // Without photos, there is no file.
        file.save(StoredQueue::default()).unwrap();
        assert!(!path.exists());

        let queue = StoredQueue {
            project: Some(FolderId(3)),
            place: Some(FolderId(4)),
            files: Some(ExportFiles {
                destination: ExportDestination::LibraryFolders,
                folder: Some("/smith/Exports".into()),
            }),
            photos: vec![
                StoredPhoto {
                    id: ImageId::new(),
                    name: Some("a_1".into()),
                    problem: Some("Disk full".into()),
                },
                StoredPhoto {
                    id: ImageId::new(),
                    name: None,
                    problem: None,
                },
            ],
        };
        file.save(queue.clone()).unwrap();
        let (mut file, stored) = ExportQueueFile::load(path.clone());
        assert_eq!(stored, queue);

        file.save(StoredQueue::default()).unwrap();
        assert_eq!(
            std::fs::read_dir(dir.path().join("data")).unwrap().count(),
            0
        );
    }

    #[test]
    fn test_damaged_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("queue.json");
        std::fs::write(&path, "{\"photos\": [{\"id\"").unwrap();
        let (_, stored) = ExportQueueFile::load(path);
        assert_eq!(stored, StoredQueue::default());
    }
}
