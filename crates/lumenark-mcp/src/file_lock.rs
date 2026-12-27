//! Advisory interprocess ownership for files used by a headless server.
//!
//! Locking never changes the catalog, settings, or preset contents. Existing
//! files use platform-identity locks in the user cache, so symlink and hard-link
//! aliases cannot acquire different locks. New files use normalized path
//! sidecars until an identity exists.

use std::fs::{File, OpenOptions};
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};

use fs2::FileExt;
use same_file::Handle;

use crate::error::McpError;
use crate::settings::McpOptions;

/// One held sidecar lock. Closing the file releases it, including on a crash.
pub(crate) struct FileLock {
    file: File,
    // Keeps the identity source open for the same lifetime as the lock.
    _identity: Option<Handle>,
}

impl FileLock {
    #[cfg(test)]
    fn acquire(path: &Path) -> Result<Self, McpError> {
        let normalized = normalize_path(path, true)?;
        Self::acquire_normalized(&normalized)
    }

    fn acquire_normalized(path: &Path) -> Result<Self, McpError> {
        let identity = if path.exists() {
            Some(identity_lock(path)?)
        } else {
            None
        };
        let lock_path = identity
            .as_ref()
            .map(|(path, _)| path.clone())
            .unwrap_or_else(|| sidecar_path(path));
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(&lock_path)
            .map_err(|error| lock_error(&lock_path, error))?;
        file.try_lock_exclusive().map_err(|error| {
            // Windows has its own code for this, which is not `WouldBlock`.
            if error.raw_os_error() == fs2::lock_contended_error().raw_os_error() {
                McpError::Lock(format!(
                    "{} is already in use by another MCP server",
                    path.display()
                ))
            } else {
                lock_error(&lock_path, error)
            }
        })?;
        Ok(Self {
            file,
            _identity: identity.map(|(_, handle)| handle),
        })
    }
}

impl Drop for FileLock {
    fn drop(&mut self) {
        // Closing the descriptor is the fallback if explicit unlocking fails.
        let _ = self.file.unlock();
    }
}

/// Normalize existing files through their canonical target. For a new file,
/// canonicalize its parent and append the filename. `create_parent` is used for
/// configuration files, never to create a missing catalog itself.
pub(crate) fn normalize_path(path: &Path, create_parent: bool) -> Result<PathBuf, McpError> {
    if path.exists() {
        return std::fs::canonicalize(path).map_err(|error| lock_error(path, error));
    }
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    if create_parent {
        std::fs::create_dir_all(parent).map_err(|error| lock_error(parent, error))?;
    }
    let parent = std::fs::canonicalize(parent).map_err(|error| lock_error(parent, error))?;
    let filename = path
        .file_name()
        .ok_or_else(|| McpError::Lock(format!("{} does not name a file", path.display())))?;
    Ok(parent.join(filename))
}

/// Normalize every configured I/O path as well as its lock identity.
pub(crate) fn normalize_options(options: &mut McpOptions) -> Result<(), McpError> {
    for value in [
        &mut options.settings_path,
        &mut options.develop_presets_path,
        &mut options.export_presets_path,
    ]
    .into_iter()
    .flatten()
    {
        *value = normalize_path(value, true)?;
    }
    Ok(())
}

/// Acquire all file ownership before the catalog is opened or migrated.
/// Input paths may be aliases; both locking and deduplication use normalized
/// identities.
pub(crate) fn acquire_locks(
    catalog_path: &Path,
    options: &McpOptions,
) -> Result<Vec<FileLock>, McpError> {
    let mut paths = Vec::new();
    if catalog_path != Path::new(":memory:") {
        paths.push(catalog_path.to_path_buf());
    }
    paths.extend(options.settings_path.iter().cloned());
    paths.extend(options.develop_presets_path.iter().cloned());
    paths.extend(options.export_presets_path.iter().cloned());

    let mut unique = Vec::new();
    for path in paths {
        let normalized = normalize_path(&path, true)?;
        if !unique.contains(&normalized) {
            unique.push(normalized);
        }
    }
    unique
        .iter()
        .map(|path| FileLock::acquire_normalized(path))
        .collect()
}

#[derive(Default)]
struct IdentityHasher {
    bytes: Vec<u8>,
}

impl Hasher for IdentityHasher {
    fn finish(&self) -> u64 {
        0 // The full identity bytes are used instead of this truncated hash.
    }

    fn write(&mut self, bytes: &[u8]) {
        self.bytes.extend_from_slice(bytes);
    }
}

/// Existing files use their platform identity, so hard links and symlinks share
/// one user-local lock. New files use their normalized sidecar path instead.
fn identity_lock(path: &Path) -> Result<(PathBuf, Handle), McpError> {
    let handle = Handle::from_path(path).map_err(|error| lock_error(path, error))?;
    let mut hasher = IdentityHasher::default();
    handle.hash(&mut hasher);
    if hasher.bytes.is_empty() {
        return Err(McpError::Lock(format!(
            "platform file identity is unavailable for {}",
            path.display()
        )));
    }
    let identity = hasher
        .bytes
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    // The same for development builds, so that they cannot use a file at the same time either.
    let directories = directories::ProjectDirs::from("dev", "lumenark", "lumenark")
        .ok_or_else(|| McpError::Lock("cannot determine the user cache directory".to_string()))?;
    let directory = directories.cache_dir().join("mcp-file-locks");
    std::fs::create_dir_all(&directory).map_err(|error| lock_error(&directory, error))?;
    Ok((directory.join(format!("identity-{identity}.lock")), handle))
}

fn sidecar_path(path: &Path) -> PathBuf {
    let mut lock = path.as_os_str().to_os_string();
    lock.push(".lock");
    PathBuf::from(lock)
}

fn lock_error(path: &Path, error: std::io::Error) -> McpError {
    McpError::Lock(format!("cannot lock {}: {error}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exclusive_lock_is_rejected_until_the_first_owner_drops_it() {
        let dir = tempfile::tempdir().unwrap();
        let catalog = dir.path().join("catalog.lumcat");
        std::fs::write(&catalog, b"test").unwrap();
        let first = FileLock::acquire(&catalog).unwrap();
        let Err(error) = FileLock::acquire(&catalog) else {
            panic!("locked twice");
        };
        assert!(error.to_string().contains("already in use"), "{error}");
        drop(first);
        let second = FileLock::acquire(&catalog).unwrap();
        drop(second);
        assert_eq!(std::fs::read(&catalog).unwrap(), b"test");
    }

    #[cfg(unix)]
    #[test]
    fn symlink_aliases_share_one_lock_identity() {
        let dir = tempfile::tempdir().unwrap();
        let real = dir.path().join("real.lumcat");
        let alias = dir.path().join("alias.lumcat");
        std::fs::write(&real, b"test").unwrap();
        std::os::unix::fs::symlink(&real, &alias).unwrap();
        let first = FileLock::acquire(&real).unwrap();
        assert!(FileLock::acquire(&alias).is_err());
        drop(first);
        assert!(FileLock::acquire(&alias).is_ok());
    }

    #[cfg(unix)]
    #[test]
    fn hard_link_aliases_share_one_lock_identity() {
        let dir = tempfile::tempdir().unwrap();
        let real = dir.path().join("real.lumcat");
        let alias = dir.path().join("hard-link.lumcat");
        std::fs::write(&real, b"test").unwrap();
        std::fs::hard_link(&real, &alias).unwrap();
        let first = FileLock::acquire(&real).unwrap();
        assert!(FileLock::acquire(&alias).is_err());
        drop(first);
        assert!(FileLock::acquire(&alias).is_ok());
    }
}
