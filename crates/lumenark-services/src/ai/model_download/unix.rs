//! Descriptor-relative staging for Unix model downloads.
//!
//! Pathnames are retained for ONNX health checks and diagnostics. Staging
//! chmod, temporary creation, and persistence use open directory descriptors.
//! Temporary removal is descriptor-relative. Later staging-directory removal
//! checks descriptor and pathname identities first, but its check/remove sequence
//! remains pathname-based; creation-error directory removal is also pathname-based.

use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use lumenark_ai::{ModelDownloadError, ModelIoOperation};
use rustix::fd::OwnedFd;
use rustix::fs::{
    AtFlags, FileType, Mode, OFlags, RenameFlags, fchmod, fstat, mkdirat, open, openat,
    renameat_with, statat, unlinkat,
};
use same_file::Handle;
use tempfile::{NamedTempFile, TempPath};

use crate::ai::model_download::{io_error, preserve_cleanup, with_cleanup};

static NEXT_STAGING_ID: AtomicU64 = AtomicU64::new(0);
const CREATE_ATTEMPTS: usize = 128;

pub(crate) struct UnixStaging {
    pub directory: PathBuf,
    pub temporary: NamedTempFile,
    pub identity: Handle,
    pub io: UnixStagingIo,
}

pub(crate) struct UnixStagingIo {
    parent: OwnedFd,
    staging: OwnedFd,
    staging_name: String,
    temporary_name: String,
}

impl UnixStagingIo {
    pub(crate) fn persist(&self, final_name: &str) -> Result<(), ModelDownloadError> {
        renameat_with(
            &self.staging,
            self.temporary_name.as_str(),
            &self.parent,
            final_name,
            RenameFlags::NOREPLACE,
        )
        .map_err(|error| errno_error(ModelIoOperation::Persist, error))
    }

    pub(crate) fn cleanup_temporary(&self) -> Result<(), ModelDownloadError> {
        cleanup_errno(unlinkat(
            &self.staging,
            self.temporary_name.as_str(),
            AtFlags::empty(),
        ))
    }

    pub(crate) fn cleanup_directory(&self) -> Result<(), ModelDownloadError> {
        let expected =
            fstat(&self.staging).map_err(|error| errno_error(ModelIoOperation::Metadata, error))?;
        let actual = statat(
            &self.parent,
            self.staging_name.as_str(),
            AtFlags::SYMLINK_NOFOLLOW,
        )
        .map_err(|error| errno_error(ModelIoOperation::Metadata, error))?;
        if expected.st_dev != actual.st_dev || expected.st_ino != actual.st_ino {
            return Err(io_error(
                ModelIoOperation::Remove,
                std::io::Error::other("staging directory changed before cleanup"),
            ));
        }
        unlinkat(&self.parent, self.staging_name.as_str(), AtFlags::REMOVEDIR)
            .map_err(|error| errno_error(ModelIoOperation::Remove, error))
    }
}

fn errno_error(operation: ModelIoOperation, error: rustix::io::Errno) -> ModelDownloadError {
    io_error(
        operation,
        std::io::Error::from_raw_os_error(error.raw_os_error()),
    )
}

fn cleanup_errno(result: Result<(), rustix::io::Errno>) -> Result<(), ModelDownloadError> {
    match result {
        Ok(()) => Ok(()),
        Err(rustix::io::Errno::NOENT) => Ok(()),
        Err(error) => Err(errno_error(ModelIoOperation::Remove, error)),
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

fn open_directory(path: &Path) -> Result<OwnedFd, ModelDownloadError> {
    let directory = open(
        path,
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC,
        Mode::empty(),
    )
    .map_err(|error| errno_error(ModelIoOperation::Open, error))?;
    let stat = fstat(&directory).map_err(|error| errno_error(ModelIoOperation::Metadata, error))?;
    if FileType::from_raw_mode(stat.st_mode) != FileType::Directory {
        return Err(io_error(
            ModelIoOperation::Open,
            std::io::Error::other("model destination is not a directory"),
        ));
    }
    Ok(directory)
}

fn verify_owner_only(directory: &OwnedFd) -> Result<(), ModelDownloadError> {
    fchmod(directory, Mode::from(0o700))
        .map_err(|error| errno_error(ModelIoOperation::Permissions, error))?;
    let stat = fstat(directory).map_err(|error| errno_error(ModelIoOperation::Metadata, error))?;
    if FileType::from_raw_mode(stat.st_mode) != FileType::Directory
        || Mode::from_raw_mode(stat.st_mode).bits() & 0o777 != 0o700
    {
        return Err(io_error(
            ModelIoOperation::Permissions,
            std::io::Error::other("staging directory is not owner-only"),
        ));
    }
    Ok(())
}

fn create_directory<F>(
    parent: &OwnedFd,
    destination: &Path,
    after_open: &F,
) -> Result<(OwnedFd, String), ModelDownloadError>
where
    F: Fn(&Path) -> Result<(), ModelDownloadError>,
{
    for _ in 0..CREATE_ATTEMPTS {
        let name = random_name("staging");
        if let Err(error) = mkdirat(parent, name.as_str(), Mode::from(0o700)) {
            if error == rustix::io::Errno::EXIST {
                continue;
            }
            return Err(errno_error(ModelIoOperation::CreateTemporary, error));
        }
        let result = (|| {
            let staging = openat(
                parent,
                name.as_str(),
                OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
                Mode::empty(),
            )
            .map_err(|error| errno_error(ModelIoOperation::Open, error))?;
            after_open(&destination.join(&name))?;
            verify_owner_only(&staging)?;
            Ok(staging)
        })();
        match result {
            Ok(staging) => return Ok((staging, name)),
            Err(trigger) => {
                let cleanup = cleanup_errno(unlinkat(parent, name.as_str(), AtFlags::REMOVEDIR));
                return Err(preserve_cleanup(trigger, cleanup));
            }
        }
    }
    Err(io_error(
        ModelIoOperation::CreateTemporary,
        std::io::Error::new(
            std::io::ErrorKind::AlreadyExists,
            "could not allocate a unique staging directory",
        ),
    ))
}

fn create_temporary(staging: &OwnedFd) -> Result<(File, String), ModelDownloadError> {
    for _ in 0..CREATE_ATTEMPTS {
        let name = random_name("model");
        match openat(
            staging,
            name.as_str(),
            OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW | OFlags::CLOEXEC,
            Mode::from(0o600),
        ) {
            Ok(file) => return Ok((File::from(file), name)),
            Err(error) if error == rustix::io::Errno::EXIST => continue,
            Err(error) => return Err(errno_error(ModelIoOperation::CreateTemporary, error)),
        }
    }
    Err(io_error(
        ModelIoOperation::CreateTemporary,
        std::io::Error::new(
            std::io::ErrorKind::AlreadyExists,
            "could not allocate a unique temporary model",
        ),
    ))
}

fn cleanup_creation(
    parent: &OwnedFd,
    staging: &OwnedFd,
    staging_name: &str,
    temporary_name: Option<&str>,
) -> Result<(), ModelDownloadError> {
    let temporary_result = match temporary_name {
        Some(name) => cleanup_errno(unlinkat(staging, name, AtFlags::empty())),
        None => Ok(()),
    };
    let directory_result = cleanup_errno(unlinkat(parent, staging_name, AtFlags::REMOVEDIR));
    with_cleanup(temporary_result, directory_result)
}

pub(crate) fn create(destination: &Path) -> Result<UnixStaging, ModelDownloadError> {
    create_impl(destination, |_| Ok(()))
}

#[cfg(test)]
pub(crate) fn create_with_hook<F>(
    destination: &Path,
    after_open: F,
) -> Result<UnixStaging, ModelDownloadError>
where
    F: Fn(&Path) -> Result<(), ModelDownloadError>,
{
    create_impl(destination, after_open)
}

fn create_impl<F>(destination: &Path, after_open: F) -> Result<UnixStaging, ModelDownloadError>
where
    F: Fn(&Path) -> Result<(), ModelDownloadError>,
{
    let parent = open_directory(destination)?;
    let (staging, staging_name) = create_directory(&parent, destination, &after_open)?;
    let directory = destination.join(&staging_name);
    let mut temporary_name = None;
    let result = (|| {
        let (file, name) = create_temporary(&staging)?;
        temporary_name = Some(name.clone());
        let temporary_path = directory.join(&name);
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
        Ok((temporary, identity, name))
    })();

    match result {
        Ok((temporary, identity, temporary_name)) => Ok(UnixStaging {
            directory,
            temporary,
            identity,
            io: UnixStagingIo {
                parent,
                staging,
                staging_name,
                temporary_name,
            },
        }),
        Err(trigger) => {
            let cleanup =
                cleanup_creation(&parent, &staging, &staging_name, temporary_name.as_deref());
            Err(preserve_cleanup(trigger, cleanup))
        }
    }
}
