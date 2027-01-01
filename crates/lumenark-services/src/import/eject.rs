//! Ejecting memory cards after an import, so that the user can take them out.
//!
//! Only the card is ejected, and never the whole card reader, which would be gone for the next card
//! until it is plugged in again. [`VolumeEjector`] hides the system, like `TrashMover` (ADR-036).

#[cfg(all(unix, not(target_os = "macos")))]
mod udisks;
#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use tracing::{info, warn};

use crate::import::photo_import::{FailedFile, ImportSource};

/// Writing what is left to a slow card takes a while, but a faulty one must not block imports forever.
const LONGEST: Duration = Duration::from_secs(120);

fn no_reaction() -> io::Error {
    io::Error::new(io::ErrorKind::TimedOut, "The drive does not react")
}

/// Finds and ejects the memory cards, and cameras that appear as a drive, of this computer.
pub trait VolumeEjector {
    /// The root of the memory card that a file or folder is on. It can be missing by now. `None` if
    /// it is anywhere else, such as on a fixed disk.
    fn card_of(&self, path: &Path) -> Option<PathBuf>;

    /// Write everything to the card and eject it. Waits until it can be taken out.
    fn eject(&self, card: &Path) -> io::Result<()>;
}

/// Ejects with what the operating system has for it.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemEjector;

/// The memory cards that an import reads from, which can be ejected after it.
///
/// Can take a while if a drive reacts slowly.
pub fn cards_of(source: &ImportSource) -> Vec<PathBuf> {
    find_cards(&SystemEjector, source)
}

pub(crate) fn find_cards(ejector: &dyn VolumeEjector, source: &ImportSource) -> Vec<PathBuf> {
    let paths = match source {
        ImportSource::Folder(folder) => std::slice::from_ref(folder),
        ImportSource::Files(files) => files,
        // They do not appear as a drive.
        ImportSource::Camera(_) => &[],
    };
    // Files from the same folder are on the same card.
    let mut folders: Vec<&Path> = match source {
        ImportSource::Files(_) => paths.iter().filter_map(|path| path.parent()).collect(),
        _ => paths.iter().map(PathBuf::as_path).collect(),
    };
    folders.sort();
    folders.dedup();
    let cards = folders.into_iter().filter_map(|path| ejector.card_of(path));
    let mut cards: Vec<_> = cards.collect();
    cards.sort();
    cards.dedup();
    cards
}

/// Eject the cards of an import, except those that `is_needed` by the library. Returns what was
/// ejected, and what was not.
pub(crate) fn eject_cards(
    ejector: &dyn VolumeEjector,
    cards: Vec<PathBuf>,
    is_needed: impl Fn(&Path) -> bool,
) -> (Vec<PathBuf>, Vec<FailedFile>) {
    let (mut ejected, mut failed) = (Vec::new(), Vec::new());
    for card in cards {
        let result = if is_needed(&card) {
            Err(io::Error::other("The library uses files on it"))
        } else {
            ejector.eject(&card)
        };
        match result {
            Ok(()) => {
                info!(card = %card.display(), "Ejected a memory card");
                ejected.push(card);
            }
            Err(e) => {
                warn!(card = %card.display(), error = %e, "Failed to eject a memory card");
                let reason = e.to_string();
                failed.push(FailedFile { path: card, reason });
            }
        }
    }
    (ejected, failed)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Everything in `/cards/<name>` is on a card.
    struct Cards;

    impl VolumeEjector for Cards {
        fn card_of(&self, path: &Path) -> Option<PathBuf> {
            let name = path.strip_prefix("/cards").ok()?.components().next()?;
            Some(Path::new("/cards").join(name))
        }

        fn eject(&self, card: &Path) -> io::Result<()> {
            match card.ends_with("busy") {
                true => Err(io::Error::other("target is busy")),
                false => Ok(()),
            }
        }
    }

    #[test]
    fn test_cards_of_a_source() {
        let find = |source| find_cards(&Cards, &source);
        let folder = |path: &str| ImportSource::Folder(path.into());
        assert_eq!(find(folder("/cards/a/DCIM")), [Path::new("/cards/a")]);
        assert!(find(folder("/home/photos")).is_empty());
        let files = [
            "/cards/b/DCIM/1.jpg",
            "/home/2.jpg",
            "/cards/a/DCIM/3.jpg",
            "/cards/b/4.jpg",
        ];
        let files = ImportSource::Files(files.map(PathBuf::from).to_vec());
        assert_eq!(find(files), [Path::new("/cards/a"), Path::new("/cards/b")]);
    }

    #[test]
    fn test_problems_are_listed_for_each_card() {
        let cards = ["/cards/a", "/cards/busy", "/cards/library"].map(PathBuf::from);
        let is_needed = |card: &Path| card.ends_with("library");
        let (ejected, failed) = eject_cards(&Cards, cards.to_vec(), is_needed);
        assert_eq!(ejected, [Path::new("/cards/a")]);
        let failed: Vec<_> = failed
            .iter()
            .map(|card| (card.path.to_str().unwrap(), card.reason.as_str()))
            .collect();
        let expected = [
            ("/cards/busy", "target is busy"),
            ("/cards/library", "The library uses files on it"),
        ];
        assert_eq!(failed, expected);
    }

    #[test]
    fn test_folders_on_disk_are_not_cards() {
        let dir = tempfile::tempdir().unwrap();
        // A copy of a card, as some users keep it.
        let copy = dir.path().join("card/DCIM/100CANON");
        std::fs::create_dir_all(&copy).unwrap();
        assert_eq!(SystemEjector.card_of(&copy), None);
        assert_eq!(SystemEjector.card_of(Path::new("relative")), None);
        assert!(cards_of(&ImportSource::Folder(copy)).is_empty());
    }
}
