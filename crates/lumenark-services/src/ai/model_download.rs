//! Verified, explicit model downloads with identity-checked storage.

use std::fs::File;
use std::future::{Future, poll_fn};
use std::io::{Read as _, Write as _};
use std::panic::AssertUnwindSafe;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::task::Poll;
#[cfg(any(unix, windows))]
use std::time::{SystemTime, UNIX_EPOCH};

use async_trait::async_trait;
use blake3::Hasher;
use lumenark_ai::{
    ModelCatalogEntry, ModelDownloadError, ModelDownloadProgress, ModelDownloadRequest,
    ModelDownloadResult, ModelDownloadState, ModelIoOperation, model_url_origin,
    validate_https_model_url, validate_initial_model_url, validate_redirect_model_url,
};
use reqwest::Url;
use same_file::Handle;
#[cfg(not(any(unix, windows)))]
use tempfile::NamedTempFile;
use tempfile::TempPath;
use tokio_util::sync::CancellationToken;

pub(crate) mod health;
#[cfg(test)]
mod tests;
pub(crate) mod transport;
#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;
#[cfg(all(test, windows))]
mod windows_tests;

const HASH_BUFFER_BYTES: usize = 64 * 1024;
const WRITE_BUFFER_BYTES: usize = 1024 * 1024;
/// How many names to try for a staging directory or a temporary file.
#[cfg(any(unix, windows))]
const CREATE_ATTEMPTS: usize = 128;

/// HTTP transport used by the download pipeline. Tests can script responses.
#[async_trait]
pub(crate) trait ModelDownloadTransport: Send + Sync {
    type Response: Send;

    async fn request(
        &self,
        url: &Url,
        cancellation: &CancellationToken,
    ) -> Result<TransportResponse<Self::Response>, ModelDownloadError>;

    async fn next_chunk(
        &self,
        response: &mut Self::Response,
        cancellation: &CancellationToken,
    ) -> Result<Option<Vec<u8>>, ModelDownloadError>;
}

pub(crate) struct TransportResponse<T> {
    pub status: u16,
    pub content_length: Option<u64>,
    pub location: Option<String>,
    pub response: T,
}

/// Executable validation required before a model becomes selectable.
#[async_trait]
pub(crate) trait ModelHealthCheck: Send + Sync {
    async fn check(
        &self,
        path: &Path,
        entry: &ModelCatalogEntry,
        cancellation: &CancellationToken,
    ) -> Result<String, ModelDownloadError>;
}

#[async_trait]
pub(crate) trait FinalPathCleaner: Send + Sync {
    async fn verify(
        &self,
        path: &Path,
        identity: &Handle,
        entry: &ModelCatalogEntry,
        cancellation: &CancellationToken,
    ) -> Result<(), ModelDownloadError>;

    async fn cleanup(
        &self,
        path: &Path,
        identity: &Handle,
        entry: &ModelCatalogEntry,
    ) -> Result<(), ModelDownloadError>;
}

struct StdFinalPathCleaner;

#[async_trait]
impl FinalPathCleaner for StdFinalPathCleaner {
    async fn verify(
        &self,
        path: &Path,
        identity: &Handle,
        entry: &ModelCatalogEntry,
        cancellation: &CancellationToken,
    ) -> Result<(), ModelDownloadError> {
        verify_path(path, identity, entry, cancellation).await
    }

    async fn cleanup(
        &self,
        path: &Path,
        identity: &Handle,
        entry: &ModelCatalogEntry,
    ) -> Result<(), ModelDownloadError> {
        cleanup_verified_final(path, identity, entry).await
    }
}

pub(crate) async fn download_model<T: ModelDownloadTransport>(
    transport: &T,
    entry: &ModelCatalogEntry,
    request: ModelDownloadRequest,
    progress: &(dyn Fn(ModelDownloadProgress) + Send + Sync),
    health_check: &dyn ModelHealthCheck,
) -> Result<ModelDownloadResult, ModelDownloadError> {
    let downloaded = Arc::new(AtomicU64::new(0));
    let progress_downloaded = Arc::clone(&downloaded);
    let progress_adapter = move |update: ModelDownloadProgress| {
        progress_downloaded.store(update.downloaded_bytes, Ordering::Relaxed);
        progress(update);
    };
    let result =
        download_model_inner(transport, entry, request, &progress_adapter, health_check).await;
    match result {
        Ok(result) => {
            report_terminal(
                progress,
                ModelDownloadState::Complete,
                result.bytes,
                entry.expected_bytes,
                None,
            );
            Ok(result)
        }
        Err(error) => {
            let state = if error.is_cancelled() {
                ModelDownloadState::Cancelled
            } else {
                ModelDownloadState::Failed
            };
            report_terminal(
                progress,
                state,
                downloaded.load(Ordering::Relaxed),
                entry.expected_bytes,
                Some(error.public_message()),
            );
            Err(error)
        }
    }
}

async fn download_model_inner<T: ModelDownloadTransport>(
    transport: &T,
    entry: &ModelCatalogEntry,
    request: ModelDownloadRequest,
    progress: &(dyn Fn(ModelDownloadProgress) + Send + Sync),
    health_check: &dyn ModelHealthCheck,
) -> Result<ModelDownloadResult, ModelDownloadError> {
    report(
        progress,
        ModelDownloadState::Validating,
        0,
        entry.expected_bytes,
    );
    let final_path = validate_request(entry, &request)?;
    if let Some(result) = existing_result(
        &final_path,
        entry,
        &request.cancellation,
        progress,
        health_check,
    )
    .await?
    {
        return Ok(result);
    }
    create_destination_dir(&request.destination_dir, &request.cancellation).await?;
    download_new(transport, entry, &request, progress, health_check).await
}

fn validate_request(
    entry: &ModelCatalogEntry,
    request: &ModelDownloadRequest,
) -> Result<PathBuf, ModelDownloadError> {
    entry.validate()?;
    let consent = &request.consent;
    if consent.catalog_id != entry.id
        || consent.version != entry.version
        || consent.blake3 != entry.blake3
        || consent.review_fingerprint != entry.review_fingerprint()?
    {
        return Err(ModelDownloadError::ConsentRequired(
            "the acknowledged catalog metadata, version, and hash must match the entry".to_string(),
        ));
    }
    if consent.destination_dir != request.destination_dir {
        return Err(ModelDownloadError::ConsentRequired(
            "the requested destination must match the acknowledged destination".to_string(),
        ));
    }
    if !request.destination_dir.is_absolute() {
        return Err(ModelDownloadError::InvalidRequest(
            "destination_dir must be an absolute path".to_string(),
        ));
    }
    ensure_active(&request.cancellation)?;
    Ok(request.destination_dir.join(&entry.file_name))
}

fn ensure_active(cancellation: &CancellationToken) -> Result<(), ModelDownloadError> {
    if cancellation.is_cancelled() {
        return Err(ModelDownloadError::Cancelled);
    }
    Ok(())
}

pub(crate) type PanicPayload = Box<dyn std::any::Any + Send + 'static>;

pub(crate) async fn catch_unwind<F>(future: F) -> Result<F::Output, PanicPayload>
where
    F: Future,
{
    let mut future = Box::pin(future);
    poll_fn(move |context| {
        match std::panic::catch_unwind(AssertUnwindSafe(|| future.as_mut().poll(context))) {
            Ok(Poll::Ready(output)) => Poll::Ready(Ok(output)),
            Ok(Poll::Pending) => Poll::Pending,
            Err(payload) => Poll::Ready(Err(payload)),
        }
    })
    .await
}

/// A new name for a staging directory or a temporary file.
#[cfg(any(unix, windows))]
fn random_name(kind: &str) -> String {
    static NEXT_ID: AtomicU64 = AtomicU64::new(0);
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_nanos());
    let input = format!("{}:{timestamp}:{id}:{kind}", std::process::id());
    let hash = blake3::hash(input.as_bytes()).to_hex().to_string();
    format!(".lumenark-{kind}-{}.tmp", &hash[..32])
}

pub(crate) fn io_error(operation: ModelIoOperation, error: std::io::Error) -> ModelDownloadError {
    ModelDownloadError::io(operation, error)
}

pub(crate) fn preserve_cleanup(
    trigger: ModelDownloadError,
    cleanup: Result<(), ModelDownloadError>,
) -> ModelDownloadError {
    match cleanup {
        Ok(()) => trigger,
        Err(cleanup) => ModelDownloadError::CleanupFailed {
            trigger: Box::new(trigger),
            cleanup: Box::new(cleanup),
        },
    }
}

pub(crate) fn with_cleanup<T>(
    result: Result<T, ModelDownloadError>,
    cleanup: Result<(), ModelDownloadError>,
) -> Result<T, ModelDownloadError> {
    match result {
        Ok(value) => match cleanup {
            Ok(()) => Ok(value),
            Err(error) => Err(error),
        },
        Err(trigger) => Err(preserve_cleanup(trigger, cleanup)),
    }
}

#[cfg(not(unix))]
fn cleanup_io(result: std::io::Result<()>) -> Result<(), ModelDownloadError> {
    match result {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(io_error(ModelIoOperation::Remove, error)),
    }
}

fn join_fs<T>(
    result: Result<Result<T, ModelDownloadError>, tokio::task::JoinError>,
    operation: ModelIoOperation,
) -> Result<T, ModelDownloadError> {
    match result {
        Ok(result) => result,
        Err(error) => Err(io_error(operation, std::io::Error::other(error))),
    }
}

/// Runs one owned blocking filesystem operation. If cancellation wins the
/// select, the task is still awaited before the caller can clean up any path.
pub(crate) async fn run_fs<T, F>(
    cancellation: &CancellationToken,
    operation: ModelIoOperation,
    work: F,
) -> Result<T, ModelDownloadError>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T, ModelDownloadError> + Send + 'static,
{
    ensure_active(cancellation)?;
    let mut task = tokio::task::spawn_blocking(work);
    tokio::select! {
        result = &mut task => join_fs(result, operation),
        _ = cancellation.cancelled() => {
            let result = task.await;
            match join_fs(result, operation) {
                Ok(_) => Err(ModelDownloadError::Cancelled),
                Err(error) => Err(error),
            }
        }
    }
}

/// Persistence must finish to establish whether final cleanup is required.
/// The caller handles cancellation after this known outcome is available.
async fn run_fs_to_completion<T, F>(
    cancellation: &CancellationToken,
    operation: ModelIoOperation,
    work: F,
) -> Result<T, ModelDownloadError>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T, ModelDownloadError> + Send + 'static,
{
    ensure_active(cancellation)?;
    join_fs(tokio::task::spawn_blocking(work).await, operation)
}

async fn run_health_check(
    health_check: &dyn ModelHealthCheck,
    path: &Path,
    entry: &ModelCatalogEntry,
    cancellation: &CancellationToken,
) -> Result<String, ModelDownloadError> {
    ensure_active(cancellation)?;
    let result = tokio::select! {
        _ = cancellation.cancelled() => return Err(ModelDownloadError::Cancelled),
        result = health_check.check(path, entry, cancellation) => result,
    };
    ensure_active(cancellation)?;
    result
}

fn report(
    progress: &(dyn Fn(ModelDownloadProgress) + Send + Sync),
    state: ModelDownloadState,
    downloaded_bytes: u64,
    expected_bytes: u64,
) {
    report_terminal(progress, state, downloaded_bytes, expected_bytes, None);
}

fn report_terminal(
    progress: &(dyn Fn(ModelDownloadProgress) + Send + Sync),
    state: ModelDownloadState,
    downloaded_bytes: u64,
    expected_bytes: u64,
    message: Option<String>,
) {
    progress(ModelDownloadProgress {
        state,
        downloaded_bytes,
        expected_bytes,
        message,
    });
}

fn is_io_error(
    error: &ModelDownloadError,
    operation: ModelIoOperation,
    kind: std::io::ErrorKind,
) -> bool {
    matches!(
        error,
        ModelDownloadError::Io {
            operation: actual,
            source,
        } if *actual == operation && source.kind() == kind
    )
}

async fn create_destination_dir(
    path: &Path,
    cancellation: &CancellationToken,
) -> Result<(), ModelDownloadError> {
    let path = path.to_path_buf();
    run_fs(cancellation, ModelIoOperation::CreateDirectory, move || {
        std::fs::create_dir_all(&path)
            .map_err(|error| io_error(ModelIoOperation::CreateDirectory, error))
    })
    .await
}

async fn read_metadata(
    path: &Path,
    cancellation: &CancellationToken,
) -> Result<std::fs::Metadata, ModelDownloadError> {
    let path = path.to_path_buf();
    run_fs(cancellation, ModelIoOperation::Metadata, move || {
        std::fs::symlink_metadata(&path)
            .map_err(|error| io_error(ModelIoOperation::Metadata, error))
    })
    .await
}

fn path_identity_blocking(path: &Path) -> Result<Handle, ModelDownloadError> {
    let metadata = match std::fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Err(ModelDownloadError::IdentityChanged(path.to_path_buf()));
        }
        Err(error) => return Err(io_error(ModelIoOperation::Metadata, error)),
    };
    if !metadata.file_type().is_file() {
        return Err(ModelDownloadError::IdentityChanged(path.to_path_buf()));
    }
    Handle::from_path(path).map_err(|error| io_error(ModelIoOperation::Identity, error))
}

async fn path_identity(
    path: &Path,
    cancellation: &CancellationToken,
) -> Result<Handle, ModelDownloadError> {
    let path = path.to_path_buf();
    run_fs(cancellation, ModelIoOperation::Identity, move || {
        path_identity_blocking(&path)
    })
    .await
}

async fn open_file_identity(
    path: &Path,
    cancellation: &CancellationToken,
) -> Result<(File, Handle), ModelDownloadError> {
    let path = path.to_path_buf();
    run_fs(cancellation, ModelIoOperation::Open, move || {
        let file = File::open(&path).map_err(|error| io_error(ModelIoOperation::Open, error))?;
        let identity = Handle::from_file(
            file.try_clone()
                .map_err(|error| io_error(ModelIoOperation::Identity, error))?,
        )
        .map_err(|error| io_error(ModelIoOperation::Identity, error))?;
        Ok((file, identity))
    })
    .await
}

async fn existing_result(
    final_path: &Path,
    entry: &ModelCatalogEntry,
    cancellation: &CancellationToken,
    progress: &(dyn Fn(ModelDownloadProgress) + Send + Sync),
    health_check: &dyn ModelHealthCheck,
) -> Result<Option<ModelDownloadResult>, ModelDownloadError> {
    let metadata = match read_metadata(final_path, cancellation).await {
        Ok(metadata) => metadata,
        Err(error)
            if is_io_error(
                &error,
                ModelIoOperation::Metadata,
                std::io::ErrorKind::NotFound,
            ) =>
        {
            return Ok(None);
        }
        Err(error) => return Err(error),
    };
    if !metadata.file_type().is_file() {
        return Err(ModelDownloadError::DestinationExists(
            final_path.to_path_buf(),
        ));
    }
    let (file, identity) = open_file_identity(final_path, cancellation).await?;
    if path_identity(final_path, cancellation).await? != identity {
        return Err(ModelDownloadError::IdentityChanged(
            final_path.to_path_buf(),
        ));
    }
    let (bytes, hash) = match hash_open_file(file, cancellation, entry.expected_bytes).await {
        Ok(verified) => verified,
        Err(ModelDownloadError::SizeMismatch { .. }) => {
            return Err(ModelDownloadError::DestinationExists(
                final_path.to_path_buf(),
            ));
        }
        Err(error) => return Err(error),
    };
    if bytes != entry.expected_bytes || hash != entry.blake3 {
        return Err(ModelDownloadError::DestinationExists(
            final_path.to_path_buf(),
        ));
    }
    report(
        progress,
        ModelDownloadState::CheckingHealth,
        bytes,
        entry.expected_bytes,
    );
    let health_message = run_health_check(health_check, final_path, entry, cancellation).await?;
    verify_path(final_path, &identity, entry, cancellation).await?;
    Ok(Some(ModelDownloadResult {
        path: final_path.to_path_buf(),
        bytes,
        blake3: hash,
        reused: true,
        health_message,
    }))
}

fn hash_open_file_blocking(
    mut file: File,
    cancellation: &CancellationToken,
    maximum_bytes: u64,
) -> Result<(u64, [u8; 32]), ModelDownloadError> {
    let mut hasher = Hasher::new();
    let mut bytes = 0_u64;
    let mut buffer = vec![0; HASH_BUFFER_BYTES];
    loop {
        ensure_active(cancellation)?;
        let read = file
            .read(&mut buffer)
            .map_err(|error| io_error(ModelIoOperation::Read, error))?;
        if read == 0 {
            break;
        }
        bytes = bytes.checked_add(read as u64).ok_or_else(|| {
            io_error(
                ModelIoOperation::Read,
                std::io::Error::new(std::io::ErrorKind::InvalidData, "file size overflow"),
            )
        })?;
        if bytes > maximum_bytes {
            return Err(ModelDownloadError::SizeMismatch {
                expected: maximum_bytes,
                actual: bytes,
            });
        }
        hasher.update(&buffer[..read]);
    }
    ensure_active(cancellation)?;
    Ok((bytes, hasher.finalize().into()))
}

async fn hash_open_file(
    file: File,
    cancellation: &CancellationToken,
    maximum_bytes: u64,
) -> Result<(u64, [u8; 32]), ModelDownloadError> {
    let worker_cancellation = cancellation.clone();
    run_fs(cancellation, ModelIoOperation::Read, move || {
        hash_open_file_blocking(file, &worker_cancellation, maximum_bytes)
    })
    .await
}

async fn verify_path(
    path: &Path,
    expected_identity: &Handle,
    entry: &ModelCatalogEntry,
    cancellation: &CancellationToken,
) -> Result<(), ModelDownloadError> {
    ensure_active(cancellation)?;
    if path_identity(path, cancellation).await? != *expected_identity {
        return Err(ModelDownloadError::IdentityChanged(path.to_path_buf()));
    }
    let (file, identity) = open_file_identity(path, cancellation).await?;
    if identity != *expected_identity {
        return Err(ModelDownloadError::IdentityChanged(path.to_path_buf()));
    }
    let verified = hash_open_file(file, cancellation, entry.expected_bytes).await;
    let (bytes, hash) = match verified {
        Ok(verified) => verified,
        Err(ModelDownloadError::SizeMismatch { .. }) => {
            return Err(ModelDownloadError::IdentityChanged(path.to_path_buf()));
        }
        Err(error) => return Err(error),
    };
    if bytes != entry.expected_bytes || hash != entry.blake3 {
        return Err(ModelDownloadError::IdentityChanged(path.to_path_buf()));
    }
    ensure_active(cancellation)?;
    if path_identity(path, cancellation).await? != *expected_identity {
        return Err(ModelDownloadError::IdentityChanged(path.to_path_buf()));
    }
    Ok(())
}

async fn open_response<T: ModelDownloadTransport>(
    transport: &T,
    entry: &ModelCatalogEntry,
    cancellation: &CancellationToken,
) -> Result<TransportResponse<T::Response>, ModelDownloadError> {
    let mut url = Url::parse(&entry.source_url)
        .map_err(|_| ModelDownloadError::InvalidCatalog("invalid source_url".to_string()))?;
    validate_initial_model_url(&url)?;
    let mut redirects = 0;
    loop {
        ensure_active(cancellation)?;
        let response = transport.request(&url, cancellation).await?;
        if matches!(response.status, 301 | 302 | 303 | 307 | 308) {
            if redirects >= entry.max_redirects {
                return Err(ModelDownloadError::Transport(format!(
                    "too many redirects from {}",
                    model_url_origin(&url)
                )));
            }
            let location = response.location.ok_or_else(|| {
                ModelDownloadError::Transport("redirect has no location header".to_string())
            })?;
            url = url.join(&location).map_err(|_| {
                ModelDownloadError::Transport("invalid redirect location".to_string())
            })?;
            validate_redirect_model_url(&url)?;
            redirects += 1;
            continue;
        }
        validate_https_model_url(&url)?;
        if response.status != 200 {
            return Err(ModelDownloadError::Transport(format!(
                "HTTP {} from {}",
                response.status,
                model_url_origin(&url)
            )));
        }
        if let Some(actual) = response.content_length
            && actual != entry.expected_bytes
        {
            return Err(ModelDownloadError::SizeMismatch {
                expected: entry.expected_bytes,
                actual,
            });
        }
        return Ok(response);
    }
}

#[cfg(unix)]
pub(crate) use crate::ai::model_download::unix::UnixStaging as StagingCreation;

#[cfg(windows)]
pub(crate) use crate::ai::model_download::windows::WindowsStaging as StagingCreation;

#[cfg(not(any(unix, windows)))]
pub(crate) struct StagingCreation {
    pub directory: PathBuf,
    pub temporary: NamedTempFile,
    pub identity: Handle,
}

#[cfg(unix)]
fn create_staging_blocking(destination: &Path) -> Result<StagingCreation, ModelDownloadError> {
    crate::ai::model_download::unix::create(destination)
}

#[cfg(windows)]
fn create_staging_blocking(destination: &Path) -> Result<StagingCreation, ModelDownloadError> {
    crate::ai::model_download::windows::create(destination)
}

#[cfg(not(any(unix, windows)))]
fn create_staging_blocking(_destination: &Path) -> Result<StagingCreation, ModelDownloadError> {
    Err(ModelDownloadError::UnsupportedPlatform(
        "owner-only staging is not supported on this platform".to_string(),
    ))
}

pub(crate) async fn create_staging(
    destination: &Path,
    cancellation: &CancellationToken,
) -> Result<StagingCreation, ModelDownloadError> {
    let destination = destination.to_path_buf();
    run_fs_to_completion(cancellation, ModelIoOperation::CreateTemporary, move || {
        create_staging_blocking(&destination)
    })
    .await
}

#[cfg(all(test, unix))]
pub(crate) async fn create_staging_with_hook<F>(
    destination: &Path,
    cancellation: &CancellationToken,
    after_open: F,
) -> Result<StagingCreation, ModelDownloadError>
where
    F: Fn(&Path) -> Result<(), ModelDownloadError> + Send + 'static,
{
    let destination = destination.to_path_buf();
    run_fs_to_completion(cancellation, ModelIoOperation::CreateTemporary, move || {
        crate::ai::model_download::unix::create_with_hook(&destination, after_open)
    })
    .await
}

/// Cleanup-disabled staging paths. The download wrapper must await `cleanup`;
/// aborting the task would bypass explicit removal and its error reporting.
struct StagingGuard {
    directory: PathBuf,
    temporary: Option<TempPath>,
    #[cfg(unix)]
    unix: Arc<crate::ai::model_download::unix::UnixStagingIo>,
    #[cfg(windows)]
    windows: Arc<crate::ai::model_download::windows::WindowsStagingIo>,
}

impl StagingGuard {
    #[cfg(unix)]
    fn new(creation: StagingCreation) -> (Self, File, Handle) {
        let crate::ai::model_download::unix::UnixStaging {
            directory,
            temporary,
            identity,
            io,
        } = creation;
        let (file, mut temporary_path) = temporary.into_parts();
        temporary_path.disable_cleanup(true);
        (
            Self {
                directory,
                temporary: Some(temporary_path),
                unix: Arc::new(io),
            },
            file,
            identity,
        )
    }

    #[cfg(windows)]
    fn new(creation: StagingCreation) -> (Self, File, Handle) {
        let crate::ai::model_download::windows::WindowsStaging {
            directory,
            temporary,
            identity,
            io,
        } = creation;
        let (file, mut temporary_path) = temporary.into_parts();
        temporary_path.disable_cleanup(true);
        (
            Self {
                directory,
                temporary: Some(temporary_path),
                windows: Arc::new(io),
            },
            file,
            identity,
        )
    }

    #[cfg(not(any(unix, windows)))]
    fn new(creation: StagingCreation) -> (Self, File, Handle) {
        let StagingCreation {
            directory,
            temporary,
            identity,
        } = creation;
        let (file, mut temporary_path) = temporary.into_parts();
        temporary_path.disable_cleanup(true);
        (
            Self {
                directory,
                temporary: Some(temporary_path),
            },
            file,
            identity,
        )
    }

    fn temporary_path(&self) -> Result<&Path, ModelDownloadError> {
        match &self.temporary {
            Some(path) => Ok(path.as_ref()),
            None => Err(missing_temporary()),
        }
    }

    #[cfg(unix)]
    async fn persist(
        &mut self,
        final_name: &str,
        cancellation: &CancellationToken,
    ) -> Result<(), ModelDownloadError> {
        self.temporary_path()?;
        let io = Arc::clone(&self.unix);
        let final_name = final_name.to_string();
        let result = persist_using(cancellation, move |worker_cancellation| {
            ensure_active(worker_cancellation)?;
            io.persist(&final_name)
        })
        .await;
        if result.is_ok() {
            self.temporary = None;
        }
        result
    }

    #[cfg(windows)]
    async fn persist(
        &mut self,
        final_name: &str,
        cancellation: &CancellationToken,
    ) -> Result<(), ModelDownloadError> {
        self.temporary_path()?;
        let io = Arc::clone(&self.windows);
        let final_name = final_name.to_string();
        let result = persist_using(cancellation, move |worker_cancellation| {
            ensure_active(worker_cancellation)?;
            io.persist(&final_name)
        })
        .await;
        if result.is_ok() {
            self.temporary = None;
        }
        result
    }

    #[cfg(not(any(unix, windows)))]
    async fn persist(
        &mut self,
        _final_name: &str,
        _cancellation: &CancellationToken,
    ) -> Result<(), ModelDownloadError> {
        Err(ModelDownloadError::UnsupportedPlatform(
            "owner-only staging is not supported on this platform".to_string(),
        ))
    }

    #[cfg(unix)]
    async fn cleanup(self) -> Result<(), ModelDownloadError> {
        let unix = Arc::clone(&self.unix);
        let remove = Arc::clone(&self.unix);
        let Self {
            directory,
            temporary,
            ..
        } = self;
        cleanup_staging_with(
            temporary,
            directory,
            move |_| unix.cleanup_temporary(),
            move |_| remove.cleanup_directory(),
        )
        .await
    }

    #[cfg(windows)]
    async fn cleanup(self) -> Result<(), ModelDownloadError> {
        let windows = Arc::clone(&self.windows);
        let remove = Arc::clone(&self.windows);
        let Self {
            directory,
            temporary,
            ..
        } = self;
        cleanup_staging_with(
            temporary,
            directory,
            move |_| windows.cleanup_temporary(),
            move |_| remove.cleanup_directory(),
        )
        .await
    }

    #[cfg(not(any(unix, windows)))]
    async fn cleanup(self) -> Result<(), ModelDownloadError> {
        let Self {
            directory,
            temporary,
        } = self;
        cleanup_staging_with(
            temporary,
            directory,
            |path| cleanup_io(path.close()),
            |path| cleanup_io(std::fs::remove_dir_all(path)),
        )
        .await
    }
}

fn missing_temporary() -> ModelDownloadError {
    ModelDownloadError::InvalidRequest("the temporary model path is unavailable".to_string())
}

pub(crate) async fn cleanup_staging_with<F, D>(
    temporary: Option<TempPath>,
    directory: PathBuf,
    close: F,
    remove_directory: D,
) -> Result<(), ModelDownloadError>
where
    F: FnOnce(TempPath) -> Result<(), ModelDownloadError> + Send + 'static,
    D: FnOnce(PathBuf) -> Result<(), ModelDownloadError> + Send + 'static,
{
    let cancellation = CancellationToken::new();
    let temporary_result = match temporary {
        Some(path) => run_fs(&cancellation, ModelIoOperation::Remove, move || close(path)).await,
        None => Ok(()),
    };
    let directory_result = run_fs(&cancellation, ModelIoOperation::Remove, move || {
        remove_directory(directory)
    })
    .await;
    with_cleanup(temporary_result, directory_result)
}

async fn write_pending(
    file: File,
    pending: Vec<u8>,
    cancellation: &CancellationToken,
) -> Result<(File, Vec<u8>), ModelDownloadError> {
    run_fs(cancellation, ModelIoOperation::Write, move || {
        let mut file = file;
        let mut pending = pending;
        file.write_all(&pending)
            .map_err(|error| io_error(ModelIoOperation::Write, error))?;
        pending.clear();
        Ok((file, pending))
    })
    .await
}

async fn sync_and_close(
    file: File,
    pending: Vec<u8>,
    cancellation: &CancellationToken,
) -> Result<(), ModelDownloadError> {
    run_fs(cancellation, ModelIoOperation::Sync, move || {
        let mut file = file;
        file.write_all(&pending)
            .map_err(|error| io_error(ModelIoOperation::Write, error))?;
        file.sync_all()
            .map_err(|error| io_error(ModelIoOperation::Sync, error))?;
        Ok(())
    })
    .await
}

pub(crate) async fn persist_using<F>(
    cancellation: &CancellationToken,
    work: F,
) -> Result<(), ModelDownloadError>
where
    F: FnOnce(&CancellationToken) -> Result<(), ModelDownloadError> + Send + 'static,
{
    let worker_cancellation = cancellation.clone();
    run_fs_to_completion(cancellation, ModelIoOperation::Persist, move || {
        ensure_active(&worker_cancellation)?;
        work(&worker_cancellation)
    })
    .await
}

struct StagedIo<T> {
    response: T,
    writer: File,
    identity: Handle,
}

async fn download_new<T: ModelDownloadTransport>(
    transport: &T,
    entry: &ModelCatalogEntry,
    request: &ModelDownloadRequest,
    progress: &(dyn Fn(ModelDownloadProgress) + Send + Sync),
    health_check: &dyn ModelHealthCheck,
) -> Result<ModelDownloadResult, ModelDownloadError> {
    let response = open_response(transport, entry, &request.cancellation).await?;
    report(
        progress,
        ModelDownloadState::Downloading,
        0,
        entry.expected_bytes,
    );
    let creation = create_staging(&request.destination_dir, &request.cancellation).await?;
    let (mut staging, file, identity) = StagingGuard::new(creation);
    let TransportResponse { response: body, .. } = response;
    let staged = StagedIo {
        response: body,
        writer: file,
        identity,
    };
    let result = catch_unwind(download_new_staged(
        transport,
        entry,
        request,
        progress,
        health_check,
        &mut staging,
        staged,
    ))
    .await;
    let cleanup = staging.cleanup().await;
    match result {
        Ok(result) => with_cleanup(result, cleanup),
        Err(payload) => {
            if let Err(error) = cleanup {
                tracing::error!(
                    error = %error,
                    "model staging cleanup failed while handling a panic"
                );
            }
            std::panic::resume_unwind(payload);
        }
    }
}

async fn download_new_staged<T: ModelDownloadTransport>(
    transport: &T,
    entry: &ModelCatalogEntry,
    request: &ModelDownloadRequest,
    progress: &(dyn Fn(ModelDownloadProgress) + Send + Sync),
    health_check: &dyn ModelHealthCheck,
    staging: &mut StagingGuard,
    staged: StagedIo<T::Response>,
) -> Result<ModelDownloadResult, ModelDownloadError> {
    ensure_active(&request.cancellation)?;
    let final_path = request.destination_dir.join(&entry.file_name);
    let temporary_path = staging.temporary_path()?.to_path_buf();
    let StagedIo {
        response,
        writer,
        identity,
    } = staged;
    let mut body = response;
    let mut writer = writer;
    let mut pending = Vec::with_capacity(WRITE_BUFFER_BYTES);
    let mut hasher = Hasher::new();
    let mut downloaded = 0_u64;
    loop {
        ensure_active(&request.cancellation)?;
        let Some(chunk) = transport
            .next_chunk(&mut body, &request.cancellation)
            .await?
        else {
            break;
        };
        if chunk.is_empty() {
            continue;
        }
        downloaded =
            downloaded
                .checked_add(chunk.len() as u64)
                .ok_or(ModelDownloadError::SizeMismatch {
                    expected: entry.expected_bytes,
                    actual: u64::MAX,
                })?;
        if downloaded > entry.expected_bytes {
            return Err(ModelDownloadError::SizeMismatch {
                expected: entry.expected_bytes,
                actual: downloaded,
            });
        }
        hasher.update(&chunk);
        pending.extend_from_slice(&chunk);
        if pending.len() >= WRITE_BUFFER_BYTES {
            (writer, pending) = write_pending(writer, pending, &request.cancellation).await?;
        }
        report(
            progress,
            ModelDownloadState::Downloading,
            downloaded,
            entry.expected_bytes,
        );
    }
    sync_and_close(writer, pending, &request.cancellation).await?;
    ensure_active(&request.cancellation)?;
    verify_downloaded(entry, downloaded, hasher, progress)?;
    verify_path(&temporary_path, &identity, entry, &request.cancellation).await?;
    report(
        progress,
        ModelDownloadState::CheckingHealth,
        downloaded,
        entry.expected_bytes,
    );
    run_health_check(health_check, &temporary_path, entry, &request.cancellation).await?;
    verify_path(&temporary_path, &identity, entry, &request.cancellation).await?;
    report(
        progress,
        ModelDownloadState::Finalizing,
        downloaded,
        entry.expected_bytes,
    );
    ensure_active(&request.cancellation)?;
    if path_identity(&temporary_path, &request.cancellation).await? != identity {
        return Err(ModelDownloadError::IdentityChanged(temporary_path));
    }
    staging
        .persist(&entry.file_name, &request.cancellation)
        .await?;
    let health_message = check_final_path(
        &final_path,
        &identity,
        entry,
        &request.cancellation,
        progress,
        health_check,
    )
    .await?;
    Ok(ModelDownloadResult {
        path: final_path,
        bytes: downloaded,
        blake3: entry.blake3,
        reused: false,
        health_message,
    })
}

fn verify_downloaded(
    entry: &ModelCatalogEntry,
    downloaded: u64,
    hasher: Hasher,
    progress: &(dyn Fn(ModelDownloadProgress) + Send + Sync),
) -> Result<(), ModelDownloadError> {
    report(
        progress,
        ModelDownloadState::Verifying,
        downloaded,
        entry.expected_bytes,
    );
    if downloaded != entry.expected_bytes {
        return Err(ModelDownloadError::SizeMismatch {
            expected: entry.expected_bytes,
            actual: downloaded,
        });
    }
    let actual: [u8; 32] = hasher.finalize().into();
    if actual != entry.blake3 {
        return Err(ModelDownloadError::HashMismatch {
            expected: hash_text(&entry.blake3),
            actual: hash_text(&actual),
        });
    }
    Ok(())
}

fn hash_text(hash: &[u8; 32]) -> String {
    blake3::Hash::from(*hash).to_hex().to_string()
}

pub(crate) async fn check_final_path(
    final_path: &Path,
    identity: &Handle,
    entry: &ModelCatalogEntry,
    cancellation: &CancellationToken,
    progress: &(dyn Fn(ModelDownloadProgress) + Send + Sync),
    health_check: &dyn ModelHealthCheck,
) -> Result<String, ModelDownloadError> {
    check_final_path_with_cleaner(
        final_path,
        identity,
        entry,
        cancellation,
        progress,
        health_check,
        &StdFinalPathCleaner,
    )
    .await
}

pub(crate) async fn check_final_path_with_cleaner(
    final_path: &Path,
    identity: &Handle,
    entry: &ModelCatalogEntry,
    cancellation: &CancellationToken,
    progress: &(dyn Fn(ModelDownloadProgress) + Send + Sync),
    health_check: &dyn ModelHealthCheck,
    cleaner: &dyn FinalPathCleaner,
) -> Result<String, ModelDownloadError> {
    enum Failure {
        Error(ModelDownloadError),
        Panic(PanicPayload),
    }

    // Returned failures and unwinds converge on this single cleanup call.
    let failure = match catch_unwind(check_final_path_inner(
        final_path,
        identity,
        entry,
        cancellation,
        progress,
        health_check,
        cleaner,
    ))
    .await
    {
        Ok(Ok(message)) => return Ok(message),
        Ok(Err(ModelDownloadError::IdentityChanged(path))) => {
            return Err(ModelDownloadError::IdentityChanged(path));
        }
        Ok(Err(error)) => Failure::Error(error),
        Err(payload) => Failure::Panic(payload),
    };
    let cleanup = catch_unwind(cleaner.cleanup(final_path, identity, entry)).await;
    match failure {
        Failure::Error(trigger) => match cleanup {
            Ok(cleanup) => Err(preserve_cleanup(trigger, cleanup)),
            Err(payload) => std::panic::resume_unwind(payload),
        },
        Failure::Panic(payload) => {
            match cleanup {
                Ok(Ok(())) => {}
                Ok(Err(error)) => {
                    tracing::error!(
                        error = %error,
                        "model final-path cleanup failed while handling a panic"
                    );
                }
                Err(_) => {
                    tracing::error!("model final-path cleanup panicked while handling a panic");
                }
            }
            std::panic::resume_unwind(payload);
        }
    }
}

async fn check_final_path_inner(
    final_path: &Path,
    identity: &Handle,
    entry: &ModelCatalogEntry,
    cancellation: &CancellationToken,
    progress: &(dyn Fn(ModelDownloadProgress) + Send + Sync),
    health_check: &dyn ModelHealthCheck,
    cleaner: &dyn FinalPathCleaner,
) -> Result<String, ModelDownloadError> {
    if !cancellation.is_cancelled() {
        report(
            progress,
            ModelDownloadState::CheckingHealth,
            entry.expected_bytes,
            entry.expected_bytes,
        );
    }
    ensure_active(cancellation)?;
    cleaner
        .verify(final_path, identity, entry, cancellation)
        .await?;
    let health_message = run_health_check(health_check, final_path, entry, cancellation).await?;
    cleaner
        .verify(final_path, identity, entry, cancellation)
        .await?;
    report(
        progress,
        ModelDownloadState::Verifying,
        entry.expected_bytes,
        entry.expected_bytes,
    );
    Ok(health_message)
}

async fn cleanup_verified_final(
    final_path: &Path,
    identity: &Handle,
    entry: &ModelCatalogEntry,
) -> Result<(), ModelDownloadError> {
    let cancellation = CancellationToken::new();
    verify_path(final_path, identity, entry, &cancellation).await?;
    let path = final_path.to_path_buf();
    run_fs(&cancellation, ModelIoOperation::Remove, move || {
        std::fs::remove_file(&path).map_err(|error| io_error(ModelIoOperation::Remove, error))
    })
    .await
}
