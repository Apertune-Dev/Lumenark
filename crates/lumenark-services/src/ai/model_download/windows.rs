//! Owner-only staging for model downloads on Windows.
//!
//! It gives the same guarantees as `unix.rs`. The staging directory and the temporary file are created with a
//! protected access list (DACL) that only allows the current user, so there is no moment in which they have the inherited
//! rights of the destination. The list of the directory is read back before a file is created in it. Finalization uses
//! `MoveFileExW` without `MOVEFILE_REPLACE_EXISTING`, which fails if the target exists, and without
//! `MOVEFILE_COPY_ALLOWED`, which fails instead of copying to another volume.
//!
//! Unlike on Unix, all operations use pathnames. The removal of the directory compares its identity first.
//!
//! All Windows API calls are `unsafe` and only in this module.

#![allow(unsafe_code)] // Only calls of the Windows API, see above.

use std::ffi::{OsString, c_void};
use std::fs::{File, OpenOptions};
use std::io;
use std::os::windows::ffi::{OsStrExt as _, OsStringExt as _};
use std::os::windows::fs::{MetadataExt as _, OpenOptionsExt as _};
use std::os::windows::io::{AsRawHandle as _, FromRawHandle as _, OwnedHandle};
use std::path::{Component, Path, PathBuf, Prefix};
use std::ptr;

use lumenark_ai::{ModelDownloadError, ModelIoOperation};
use same_file::Handle;
use tempfile::{NamedTempFile, TempPath};
use windows_sys::Win32::Foundation::{GENERIC_WRITE, INVALID_HANDLE_VALUE, LocalFree};
use windows_sys::Win32::Security::Authorization::{
    ConvertSecurityDescriptorToStringSecurityDescriptorW, ConvertSidToStringSidW,
    ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
};
use windows_sys::Win32::Security::{
    DACL_SECURITY_INFORMATION, GetFileSecurityW, GetTokenInformation, PSECURITY_DESCRIPTOR,
    SECURITY_ATTRIBUTES, TOKEN_QUERY, TOKEN_USER, TokenUser,
};
use windows_sys::Win32::Storage::FileSystem::{
    CREATE_NEW, CreateDirectoryW, CreateFileW, FILE_ATTRIBUTE_NORMAL, FILE_ATTRIBUTE_REPARSE_POINT,
    FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT, FILE_READ_ATTRIBUTES,
    FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE, MOVEFILE_WRITE_THROUGH, MoveFileExW,
};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

use crate::ai::model_download::{
    CREATE_ATTEMPTS, cleanup_io, io_error, preserve_cleanup, random_name, with_cleanup,
};

/// Full control for a user, also of everything in a directory. `P` keeps the rights of the destination out.
///
/// This names the user and not the owner. Files of a program that runs as administrator can belong to the group of
/// administrators, and the finished model keeps this list, so a normal start could not read it.
#[derive(Clone, Copy)]
pub(crate) enum Access {
    Directory,
    File,
}

impl Access {
    fn descriptor(self) -> Result<Descriptor, ModelDownloadError> {
        let user = current_user()?;
        Descriptor::from_sddl(&match self {
            Self::Directory => format!("D:P(A;OICI;FA;;;{user})"),
            Self::File => format!("D:P(A;;FA;;;{user})"),
        })
    }
}

pub(crate) struct WindowsStaging {
    pub directory: PathBuf,
    pub temporary: NamedTempFile,
    pub identity: Handle,
    pub io: WindowsStagingIo,
}

pub(crate) struct WindowsStagingIo {
    destination: PathBuf,
    staging: PathBuf,
    temporary: PathBuf,
    /// The open staging directory. As long as it is open, Windows does not use its identity again.
    identity: Handle,
}

impl WindowsStagingIo {
    /// Move the temporary file to its final name. Fails if there is a file already.
    pub(crate) fn persist(&self, final_name: &str) -> Result<(), ModelDownloadError> {
        let from = wide(&self.temporary)?;
        let to = wide(&self.destination.join(final_name))?;
        // SAFETY: both paths end with a zero and live during the call.
        let ok = unsafe { MoveFileExW(from.as_ptr(), to.as_ptr(), MOVEFILE_WRITE_THROUGH) };
        check(ok, ModelIoOperation::Persist)
    }

    pub(crate) fn cleanup_temporary(&self) -> Result<(), ModelDownloadError> {
        cleanup_io(std::fs::remove_file(&self.temporary))
    }

    pub(crate) fn cleanup_directory(&self) -> Result<(), ModelDownloadError> {
        if open_directory(&self.staging)? != self.identity {
            return Err(io_error(
                ModelIoOperation::Remove,
                io::Error::other("staging directory changed before cleanup"),
            ));
        }
        std::fs::remove_dir(&self.staging)
            .map_err(|error| io_error(ModelIoOperation::Remove, error))
    }
}

/// A security descriptor that Windows allocated.
struct Descriptor(PSECURITY_DESCRIPTOR);

impl Descriptor {
    fn from_sddl(sddl: &str) -> Result<Self, ModelDownloadError> {
        let sddl: Vec<u16> = sddl.encode_utf16().chain([0]).collect();
        let mut descriptor = ptr::null_mut();
        // SAFETY: `sddl` ends with a zero, `descriptor` is valid for the result, and the size is optional.
        let ok = unsafe {
            ConvertStringSecurityDescriptorToSecurityDescriptorW(
                sddl.as_ptr(),
                SDDL_REVISION_1,
                &mut descriptor,
                ptr::null_mut(),
            )
        };
        check(ok, ModelIoOperation::Permissions)?;
        Ok(Self(descriptor))
    }

    fn attributes(&self) -> SECURITY_ATTRIBUTES {
        SECURITY_ATTRIBUTES {
            nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: self.0,
            bInheritHandle: 0,
        }
    }
}

impl Drop for Descriptor {
    fn drop(&mut self) {
        // SAFETY: Windows allocated it with `LocalAlloc`, and nothing else frees it.
        unsafe { LocalFree(self.0) };
    }
}

/// A path for the Windows API, which limits other forms to 260 characters.
fn wide(path: &Path) -> Result<Vec<u16>, ModelDownloadError> {
    let path =
        std::path::absolute(path).map_err(|error| io_error(ModelIoOperation::Metadata, error))?;
    Ok(verbatim(&path).encode_wide().chain([0]).collect())
}

pub(crate) fn verbatim(path: &Path) -> OsString {
    let Some(Component::Prefix(prefix)) = path.components().next() else {
        return path.into();
    };
    let (start, skipped) = match prefix.kind() {
        Prefix::Disk(_) => (r"\\?\", 0),
        // `\\server\share`
        Prefix::UNC(..) => (r"\\?\UNC\", 2),
        _ => return path.into(),
    };
    let text: Vec<u16> = path.as_os_str().encode_wide().skip(skipped).collect();
    let mut verbatim = OsString::from(start);
    verbatim.push(OsString::from_wide(&text));
    verbatim
}

/// The security identifier of the user as text, such as `S-1-5-21-…`.
fn current_user() -> Result<String, ModelDownloadError> {
    let mut token = ptr::null_mut();
    // SAFETY: the handle of the current process is always valid, and `token` is valid for the result.
    let ok = unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) };
    check(ok, ModelIoOperation::Permissions)?;
    // SAFETY: the token is open, and only this handle owns it.
    let token = unsafe { OwnedHandle::from_raw_handle(token) };
    let mut size = 0;
    // SAFETY: without a buffer, this only writes the needed size.
    unsafe {
        GetTokenInformation(
            token.as_raw_handle(),
            TokenUser,
            ptr::null_mut(),
            0,
            &mut size,
        )
    };
    if (size as usize) < size_of::<TOKEN_USER>() {
        return Err(last_error(ModelIoOperation::Permissions));
    }
    // `TOKEN_USER` needs the alignment of a pointer.
    let mut buffer = vec![0_u64; (size as usize).div_ceil(size_of::<u64>())];
    // SAFETY: `buffer` has at least `size` bytes.
    let ok = unsafe {
        GetTokenInformation(
            token.as_raw_handle(),
            TokenUser,
            buffer.as_mut_ptr().cast::<c_void>(),
            size,
            &mut size,
        )
    };
    check(ok, ModelIoOperation::Permissions)?;
    let mut text = ptr::null_mut();
    // SAFETY: the call above wrote a `TOKEN_USER` whose identifier is in `buffer`, and `text` is valid for the result.
    // The text ends with a zero, and is only freed after it was copied.
    unsafe {
        let user = &*buffer.as_ptr().cast::<TOKEN_USER>();
        check(
            ConvertSidToStringSidW(user.User.Sid, &mut text),
            ModelIoOperation::Permissions,
        )?;
        let length = (0..).take_while(|&i| *text.add(i) != 0).count();
        let user = String::from_utf16_lossy(std::slice::from_raw_parts(text, length));
        LocalFree(text.cast::<c_void>());
        Ok(user)
    }
}

fn last_error(operation: ModelIoOperation) -> ModelDownloadError {
    io_error(operation, io::Error::last_os_error())
}

fn check(ok: i32, operation: ModelIoOperation) -> Result<(), ModelDownloadError> {
    if ok == 0 {
        return Err(last_error(operation));
    }
    Ok(())
}

/// The access list of a file or directory as text, such as `D:P(A;;FA;;;S-1-5-21-…)`.
pub(crate) fn access_list_of(path: &Path) -> Result<String, ModelDownloadError> {
    let path = wide(path)?;
    let mut size = 0;
    // SAFETY: `path` ends with a zero. Without a buffer, this only writes the needed size.
    unsafe {
        GetFileSecurityW(
            path.as_ptr(),
            DACL_SECURITY_INFORMATION,
            ptr::null_mut(),
            0,
            &mut size,
        )
    };
    if size == 0 {
        return Err(last_error(ModelIoOperation::Permissions));
    }
    // A security descriptor needs the alignment of a pointer.
    let mut buffer = vec![0_u64; (size as usize).div_ceil(size_of::<u64>())];
    let descriptor: PSECURITY_DESCRIPTOR = buffer.as_mut_ptr().cast::<c_void>();
    // SAFETY: `buffer` has at least `size` bytes, and `path` ends with a zero.
    let ok = unsafe {
        GetFileSecurityW(
            path.as_ptr(),
            DACL_SECURITY_INFORMATION,
            descriptor,
            size,
            &mut size,
        )
    };
    check(ok, ModelIoOperation::Permissions)?;
    // SAFETY: the call above filled `descriptor`, which is in `buffer`.
    unsafe { access_list(descriptor) }
}

/// # Safety
///
/// `descriptor` must be a valid security descriptor.
unsafe fn access_list(descriptor: PSECURITY_DESCRIPTOR) -> Result<String, ModelDownloadError> {
    let mut text = ptr::null_mut();
    let mut length = 0;
    // SAFETY: the caller guarantees that `descriptor` is valid, and both results are valid for writing.
    let ok = unsafe {
        ConvertSecurityDescriptorToStringSecurityDescriptorW(
            descriptor,
            SDDL_REVISION_1,
            DACL_SECURITY_INFORMATION,
            &mut text,
            &mut length,
        )
    };
    check(ok, ModelIoOperation::Permissions)?;
    // SAFETY: Windows wrote `length` characters, and the text is only freed after they were copied.
    let list = unsafe {
        let list = String::from_utf16_lossy(std::slice::from_raw_parts(text, length as usize));
        LocalFree(text.cast::<c_void>());
        list
    };
    Ok(list.trim_end_matches('\0').to_string())
}

/// Whether an access list is protected from inherited rights and has exactly the entry of `expected`.
pub(crate) fn is_owner_only(list: &str, expected: &str) -> bool {
    let entries = |list: &str| {
        let (flags, entries) = list.strip_prefix("D:")?.split_once('(')?;
        // Windows can add flags that only say how the list was made, such as `AI`.
        flags.starts_with('P').then(|| entries.to_string())
    };
    entries(list).is_some_and(|found| entries(expected) == Some(found))
}

pub(crate) fn verify_owner_only(path: &Path, access: Access) -> Result<(), ModelDownloadError> {
    let expected = access.descriptor()?;
    // Windows has short names for some users, so both lists must come from it.
    // SAFETY: Windows made this descriptor.
    let expected = unsafe { access_list(expected.0) }?;
    if is_owner_only(&access_list_of(path)?, &expected) {
        return Ok(());
    }
    // For example on FAT and exFAT, which have no access lists.
    Err(io_error(
        ModelIoOperation::Permissions,
        io::Error::other("staging is not owner-only"),
    ))
}

/// Open a directory itself, and not what a link in its place points to.
fn open_directory(path: &Path) -> Result<Handle, ModelDownloadError> {
    let directory = OpenOptions::new()
        .access_mode(FILE_READ_ATTRIBUTES)
        .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)
        .map_err(|error| io_error(ModelIoOperation::Open, error))?;
    let metadata = directory
        .metadata()
        .map_err(|error| io_error(ModelIoOperation::Metadata, error))?;
    if !metadata.is_dir() || metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
        return Err(io_error(
            ModelIoOperation::Open,
            io::Error::other("model staging is not a directory"),
        ));
    }
    Handle::from_file(directory).map_err(|error| io_error(ModelIoOperation::Identity, error))
}

fn create_directory(destination: &Path) -> Result<PathBuf, ModelDownloadError> {
    let descriptor = Access::Directory.descriptor()?;
    for _ in 0..CREATE_ATTEMPTS {
        let path = destination.join(random_name("staging"));
        let name = wide(&path)?;
        // SAFETY: `name` ends with a zero, and `descriptor` outlives the attributes that point to it.
        let ok = unsafe { CreateDirectoryW(name.as_ptr(), &descriptor.attributes()) };
        if ok != 0 {
            return Ok(path);
        }
        let error = io::Error::last_os_error();
        if error.kind() != io::ErrorKind::AlreadyExists {
            return Err(io_error(ModelIoOperation::CreateTemporary, error));
        }
    }
    Err(no_free_name(
        "could not allocate a unique staging directory",
    ))
}

fn create_temporary(staging: &Path) -> Result<(File, PathBuf), ModelDownloadError> {
    let descriptor = Access::File.descriptor()?;
    for _ in 0..CREATE_ATTEMPTS {
        let path = staging.join(random_name("model"));
        let name = wide(&path)?;
        // SAFETY: `name` ends with a zero, `descriptor` outlives the attributes that point to it, and a template is
        // optional.
        let handle = unsafe {
            CreateFileW(
                name.as_ptr(),
                GENERIC_WRITE,
                FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
                &descriptor.attributes(),
                CREATE_NEW,
                FILE_ATTRIBUTE_NORMAL,
                ptr::null_mut(),
            )
        };
        if handle != INVALID_HANDLE_VALUE {
            // SAFETY: the handle is open, and only this file owns it.
            return Ok((unsafe { File::from_raw_handle(handle) }, path));
        }
        let error = io::Error::last_os_error();
        if error.kind() != io::ErrorKind::AlreadyExists {
            return Err(io_error(ModelIoOperation::CreateTemporary, error));
        }
    }
    Err(no_free_name("could not allocate a unique temporary model"))
}

fn no_free_name(message: &str) -> ModelDownloadError {
    io_error(
        ModelIoOperation::CreateTemporary,
        io::Error::new(io::ErrorKind::AlreadyExists, message),
    )
}

pub(crate) fn create(destination: &Path) -> Result<WindowsStaging, ModelDownloadError> {
    let staging = create_directory(destination)?;
    let prepared = open_directory(&staging).and_then(|identity| {
        verify_owner_only(&staging, Access::Directory)?;
        Ok((identity, create_temporary(&staging)?))
    });
    let (directory_identity, (file, temporary)) = match prepared {
        Ok(prepared) => prepared,
        Err(trigger) => {
            let cleanup = cleanup_io(std::fs::remove_dir(&staging));
            return Err(preserve_cleanup(trigger, cleanup));
        }
    };
    let named = name_temporary(file, &temporary);
    match named {
        Ok((file, identity)) => Ok(WindowsStaging {
            directory: staging.clone(),
            temporary: file,
            identity,
            io: WindowsStagingIo {
                destination: destination.to_path_buf(),
                staging,
                temporary,
                identity: directory_identity,
            },
        }),
        Err(trigger) => {
            let file = cleanup_io(std::fs::remove_file(&temporary));
            let directory = cleanup_io(std::fs::remove_dir(&staging));
            Err(preserve_cleanup(trigger, with_cleanup(file, directory)))
        }
    }
}

fn name_temporary(file: File, path: &Path) -> Result<(NamedTempFile, Handle), ModelDownloadError> {
    verify_owner_only(path, Access::File)?;
    let mut path = TempPath::try_from_path(path)
        .map_err(|error| io_error(ModelIoOperation::CreateTemporary, error))?;
    path.disable_cleanup(true);
    let identity = file
        .try_clone()
        .and_then(Handle::from_file)
        .map_err(|error| io_error(ModelIoOperation::Identity, error))?;
    Ok((NamedTempFile::from_parts(file, path), identity))
}
