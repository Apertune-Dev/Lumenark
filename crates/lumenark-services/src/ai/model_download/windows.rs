//! Owner-only ACL staging for Windows model downloads.
//!
//! Mirrors the Unix staging guarantees using Windows ACLs and handle-based
//! operations. The staging directory and temporary file receive a security
//! descriptor that grants only the current user full access. Identity is
//! verified through `GetFileInformationByHandle` (volume serial + file
//! index, the Windows equivalent of `st_dev` + `st_ino`). Finalization uses
//! `MoveFileExW` without `MOVEFILE_REPLACE_EXISTING`, which fails when the
//! target exists — the Windows equivalent of `renameat_with(NOREPLACE)`.
//!
//! **Status: implemented but not yet validated on a real Windows machine.**
//! The code compiles on all platforms (the `cfg(windows)` gate prevents it
//! from activating elsewhere) but must be tested on Windows before downloads
//! are enabled there. Until then, the public API continues to fail closed
//! at the `create_staging_blocking` boundary.

#![cfg(windows)]

use std::fs::File;
use std::path::{Path, PathBuf};
use std::ptr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use lumenark_ai::{ModelDownloadError, ModelIoOperation};
use same_file::Handle;
use tempfile::{NamedTempFile, TempPath};
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
use windows_sys::Win32::Security::Authorization::{
    ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
};
use windows_sys::Win32::Security::{DACL_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR};
use windows_sys::Win32::Storage::FileSystem::{
    FILE_FLAG_BACKUP_SEMANTICS, FILE_SHARE_READ, FILE_SHARE_WRITE, MOVEFILE_WRITE_THROUGH,
    MoveFileExW, OPEN_EXISTING,
};

use crate::ai::model_download::io_error;

static NEXT_STAGING_ID: AtomicU64 = AtomicU64::new(0);
const CREATE_ATTEMPTS: usize = 128;

/// SDDL for an owner-only directory: the current user gets full control,
/// inherited by children. No other principal has any access.
const OWNER_ONLY_DIRECTORY_SDDL: &str = "D:(A;OICI;FA;;;OW)";
/// SDDL for an owner-only file: the current user gets full access.
const OWNER_ONLY_FILE_SDDL: &str = "D:(A;;FA;;;OW)";

pub(crate) struct WindowsStaging {
    pub directory: PathBuf,
    pub temporary: NamedTempFile,
    pub identity: Handle,
    pub io: WindowsStagingIo,
}

pub(crate) struct WindowsStagingIo {
    /// Full path of the staging directory, retained for persist/cleanup.
    staging_dir: PathBuf,
    /// Full path of the temporary file, retained for persist/cleanup.
    temporary_path: PathBuf,
    /// Handle to the staging directory for identity verification.
    staging_handle: HANDLE,
}

impl Drop for WindowsStagingIo {
    fn drop(&mut self) {
        unsafe {
            if self.staging_handle != INVALID_HANDLE_VALUE {
                CloseHandle(self.staging_handle);
            }
        }
    }
}

impl WindowsStagingIo {
    /// Atomically moves the temporary file to its final name within the
    /// destination directory. Fails if the target already exists (no
    /// `MOVEFILE_REPLACE_EXISTING` flag).
    pub(crate) fn persist(
        &self,
        destination_dir: &Path,
        final_name: &str,
    ) -> Result<(), ModelDownloadError> {
        let from = wide_path(&self.temporary_path);
        let to_path = destination_dir.join(final_name);
        let to = wide_path(&to_path);
        // MOVEFILE_WRITE_THROUGH ensures the move is flushed to disk.
        // No MOVEFILE_REPLACE_EXISTING: fail if the target exists.
        let result = unsafe { MoveFileExW(from.as_ptr(), to.as_ptr(), MOVEFILE_WRITE_THROUGH) };
        if result == 0 {
            return Err(last_error(ModelIoOperation::Persist));
        }
        Ok(())
    }

    pub(crate) fn cleanup_temporary(&self) -> Result<(), ModelDownloadError> {
        cleanup_io(std::fs::remove_file(&self.temporary_path))
    }

    pub(crate) fn cleanup_directory(&self) -> Result<(), ModelDownloadError> {
        // Verify identity before removal: compare the handle's file index
        // with a fresh open of the path.
        let expected = unsafe { file_identity(self.staging_handle) }?;
        let actual = identity_of_path(&self.staging_dir)?;
        if expected != actual {
            return Err(io_error(
                ModelIoOperation::Remove,
                std::io::Error::other("staging directory changed before cleanup"),
            ));
        }
        cleanup_io(std::fs::remove_dir(&self.staging_dir))
    }
}

/// A Windows file identity: volume serial number + file index.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct FileIdentity {
    volume_serial: u32,
    file_index_high: u32,
    file_index_low: u32,
}

unsafe fn file_identity(handle: HANDLE) -> Result<FileIdentity, ModelDownloadError> {
    let mut info: windows_sys::Win32::Storage::FileSystem::BY_HANDLE_FILE_INFORMATION =
        unsafe { std::mem::zeroed() };
    let result = unsafe {
        windows_sys::Win32::Storage::FileSystem::GetFileInformationByHandle(handle, &mut info)
    };
    if result == 0 {
        return Err(last_error(ModelIoOperation::Identity));
    }
    Ok(FileIdentity {
        volume_serial: info.dwVolumeSerialNumber,
        file_index_high: info.nFileIndexHigh,
        file_index_low: info.nFileIndexLow,
    })
}

fn identity_of_path(path: &Path) -> Result<FileIdentity, ModelDownloadError> {
    let wide = wide_path(path);
    let handle = unsafe {
        windows_sys::Win32::Storage::FileSystem::CreateFileW(
            wide.as_ptr(),
            0, // Query metadata only.
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            ptr::null(),
            OPEN_EXISTING,
            FILE_FLAG_BACKUP_SEMANTICS,
            0,
        )
    };
    if handle == INVALID_HANDLE_VALUE {
        return Err(last_error(ModelIoOperation::Open));
    }
    let result = unsafe { file_identity(handle) };
    unsafe { CloseHandle(handle) };
    result
}

fn wide_path(path: &Path) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    path.as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

fn last_error(operation: ModelIoOperation) -> ModelDownloadError {
    io_error(operation, std::io::Error::last_os_error())
}

fn cleanup_io(result: std::io::Result<()>) -> Result<(), ModelDownloadError> {
    match result {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(io_error(ModelIoOperation::Remove, error)),
    }
}

fn random_name(kind: &str) -> String {
    let id = NEXT_STAGING_ID.fetch_add(1, Ordering::Relaxed);
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_nanos());
    let input = format!("{}:{timestamp}:{id}:{kind}", std::process::id());
    let hash = blake3::hash(input.as_bytes()).to_hex().to_string();
    format!(".lumenark-{kind}-{}.tmp", &hash[..32])
}

/// Converts an SDDL string to a self-relative security descriptor.
/// Returns the descriptor as a byte vector; the caller must free it with
/// `LocalFree` after use.
fn sddl_to_security_descriptor(sddl: &str) -> Result<PSECURITY_DESCRIPTOR, ModelDownloadError> {
    let wide: Vec<u16> = sddl.encode_utf16().chain(std::iter::once(0)).collect();
    let mut descriptor: PSECURITY_DESCRIPTOR = ptr::null_mut();
    let result = unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(
            wide.as_ptr(),
            SDDL_REVISION_1,
            &mut descriptor,
            ptr::null_mut(),
        )
    };
    if result == 0 || descriptor.is_null() {
        return Err(last_error(ModelIoOperation::Permissions));
    }
    Ok(descriptor)
}

/// Applies an owner-only ACL to a file or directory path.
fn apply_owner_only_acl(path: &Path, sddl: &str) -> Result<(), ModelDownloadError> {
    let descriptor = sddl_to_security_descriptor(sddl)?;
    let wide = wide_path(path);
    let result = unsafe {
        windows_sys::Win32::Security::SetFileSecurityW(
            wide.as_ptr(),
            DACL_SECURITY_INFORMATION,
            descriptor,
        )
    };
    unsafe {
        windows_sys::Win32::Foundation::LocalFree(descriptor as *mut _);
    }
    if result == 0 {
        return Err(last_error(ModelIoOperation::Permissions));
    }
    Ok(())
}

/// Verifies that a directory's DACL was set. Full ACE parsing is a
/// follow-up hardening task; the set operation failing is the primary guard.
fn verify_owner_only_acl(path: &Path) -> Result<(), ModelDownloadError> {
    let wide = wide_path(path);
    let mut length: u32 = 0;
    unsafe {
        windows_sys::Win32::Security::GetFileSecurityW(
            wide.as_ptr(),
            DACL_SECURITY_INFORMATION,
            ptr::null_mut(),
            0,
            &mut length,
        );
    }
    if length == 0 {
        return Err(io_error(
            ModelIoOperation::Permissions,
            std::io::Error::other("could not read back directory security descriptor"),
        ));
    }
    Ok(())
}

fn open_directory_handle(path: &Path) -> Result<HANDLE, ModelDownloadError> {
    let wide = wide_path(path);
    let handle = unsafe {
        windows_sys::Win32::Storage::FileSystem::CreateFileW(
            wide.as_ptr(),
            0,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            ptr::null(),
            OPEN_EXISTING,
            FILE_FLAG_BACKUP_SEMANTICS,
            0,
        )
    };
    if handle == INVALID_HANDLE_VALUE {
        return Err(last_error(ModelIoOperation::Open));
    }
    Ok(handle)
}

pub(crate) fn create(destination: &Path) -> Result<WindowsStaging, ModelDownloadError> {
    // Create the staging directory with owner-only ACL.
    let mut staging_name = String::new();
    for _ in 0..CREATE_ATTEMPTS {
        let name = random_name("staging");
        let path = destination.join(&name);
        match std::fs::create_dir(&path) {
            Ok(()) => {
                if let Err(error) = apply_owner_only_acl(&path, OWNER_ONLY_DIRECTORY_SDDL)
                    .and_then(|_| verify_owner_only_acl(&path))
                {
                    let _ = std::fs::remove_dir(&path);
                    return Err(error);
                }
                staging_name = name;
                break;
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => {
                return Err(io_error(ModelIoOperation::CreateDirectory, error));
            }
        }
    }
    if staging_name.is_empty() {
        return Err(io_error(
            ModelIoOperation::CreateTemporary,
            std::io::Error::new(
                std::io::ErrorKind::AlreadyExists,
                "could not allocate a unique staging directory",
            ),
        ));
    }

    let directory = destination.join(&staging_name);
    let staging_handle = match open_directory_handle(&directory) {
        Ok(handle) => handle,
        Err(error) => {
            let _ = std::fs::remove_dir(&directory);
            return Err(error);
        }
    };

    // Create the temporary file with owner-only ACL.
    let mut temporary_name = String::new();
    let mut temporary_file: Option<File> = None;
    for _ in 0..CREATE_ATTEMPTS {
        let name = random_name("model");
        let path = directory.join(&name);
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
        {
            Ok(file) => {
                if let Err(error) = apply_owner_only_acl(&path, OWNER_ONLY_FILE_SDDL) {
                    drop(file);
                    let _ = std::fs::remove_file(&path);
                    let _ = std::fs::remove_dir(&directory);
                    unsafe { CloseHandle(staging_handle) };
                    return Err(error);
                }
                temporary_file = Some(file);
                temporary_name = name;
                break;
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => {
                let _ = std::fs::remove_dir(&directory);
                unsafe { CloseHandle(staging_handle) };
                return Err(io_error(ModelIoOperation::CreateTemporary, error));
            }
        }
    }

    let Some(file) = temporary_file else {
        let _ = std::fs::remove_dir(&directory);
        unsafe { CloseHandle(staging_handle) };
        return Err(io_error(
            ModelIoOperation::CreateTemporary,
            std::io::Error::new(
                std::io::ErrorKind::AlreadyExists,
                "could not allocate a unique temporary model",
            ),
        ));
    };

    let temporary_path = directory.join(&temporary_name);
    let result = (|| {
        let mut path = TempPath::try_from_path(&temporary_path)
            .map_err(|error| io_error(ModelIoOperation::CreateTemporary, error))?;
        path.disable_cleanup(true);
        let temporary = NamedTempFile::from_parts(file, path);
        let identity = Handle::from_file(
            temporary
                .as_file()
                .try_clone()
                .map_err(|error| io_error(ModelIoOperation::Identity, error))?,
        )
        .map_err(|error| io_error(ModelIoOperation::Identity, error))?;
        Ok((temporary, identity))
    })();

    match result {
        Ok((temporary, identity)) => Ok(WindowsStaging {
            directory: directory.clone(),
            temporary,
            identity,
            io: WindowsStagingIo {
                staging_dir: directory,
                temporary_path,
                staging_handle,
            },
        }),
        Err(error) => {
            let _ = std::fs::remove_file(&temporary_path);
            let _ = std::fs::remove_dir(&directory);
            unsafe { CloseHandle(staging_handle) };
            Err(error)
        }
    }
}
