#![cfg(unix)]

use std::collections::VecDeque;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use lumenark_ai::{
    AiCapability, ModelAdapter, ModelCatalogEntry, ModelDownloadError, ModelDownloadProgress,
    ModelDownloadRequest, ModelDownloadResult, ModelDownloadState, ModelIoOperation,
    ModelLicenseAcknowledgment,
};
use reqwest::Url;
use same_file::Handle;
use tokio::sync::Notify;
use tokio_util::sync::CancellationToken;

use crate::ai::model_download::health::OnnxModelHealthCheck;
use crate::ai::model_download::{
    FinalPathCleaner, ModelDownloadTransport, ModelHealthCheck, TransportResponse, catch_unwind,
    check_final_path, check_final_path_with_cleaner, cleanup_staging_with, create_staging,
    create_staging_with_hook, download_model, persist_using, run_fs, with_cleanup,
};
use crate::ai::onnx::fixtures::write_identity;

struct FakeBody {
    chunks: VecDeque<Result<Vec<u8>, String>>,
    cancel_after: Option<(usize, CancellationToken)>,
    reads: usize,
}

struct FakeResponse {
    status: u16,
    content_length: Option<u64>,
    location: Option<String>,
    body: FakeBody,
}

enum FakeStep {
    Response(FakeResponse),
    Error(String),
}

struct FakeTransport {
    steps: Mutex<VecDeque<FakeStep>>,
    requests: Arc<Mutex<Vec<Url>>>,
}

impl FakeTransport {
    fn new(steps: Vec<FakeStep>) -> Self {
        Self {
            steps: Mutex::new(steps.into()),
            requests: Arc::new(Mutex::new(Vec::new())),
        }
    }

    fn requests(&self) -> Vec<Url> {
        self.requests.lock().unwrap().clone()
    }
}

#[async_trait]
impl ModelDownloadTransport for FakeTransport {
    type Response = FakeBody;

    async fn request(
        &self,
        url: &Url,
        _cancellation: &CancellationToken,
    ) -> Result<TransportResponse<Self::Response>, ModelDownloadError> {
        self.requests.lock().unwrap().push(url.clone());
        match self.steps.lock().unwrap().pop_front() {
            Some(FakeStep::Response(response)) => Ok(TransportResponse {
                status: response.status,
                content_length: response.content_length,
                location: response.location,
                response: response.body,
            }),
            Some(FakeStep::Error(message)) => Err(ModelDownloadError::Transport(message)),
            None => Err(ModelDownloadError::Transport(
                "unexpected request".to_string(),
            )),
        }
    }

    async fn next_chunk(
        &self,
        response: &mut Self::Response,
        _cancellation: &CancellationToken,
    ) -> Result<Option<Vec<u8>>, ModelDownloadError> {
        response.reads += 1;
        if let Some((after, cancellation)) = &response.cancel_after
            && response.reads == *after
        {
            cancellation.cancel();
        }
        response
            .chunks
            .pop_front()
            .transpose()
            .map_err(ModelDownloadError::Transport)
    }
}

struct FakeHealth {
    calls: Arc<Mutex<Vec<PathBuf>>>,
    fail_on: Vec<usize>,
}

impl FakeHealth {
    fn new(fail_on: Vec<usize>) -> (Self, Arc<Mutex<Vec<PathBuf>>>) {
        let calls = Arc::new(Mutex::new(Vec::new()));
        (
            Self {
                calls: Arc::clone(&calls),
                fail_on,
            },
            calls,
        )
    }
}

#[async_trait]
impl ModelHealthCheck for FakeHealth {
    async fn check(
        &self,
        path: &Path,
        _entry: &ModelCatalogEntry,
        _cancellation: &CancellationToken,
    ) -> Result<String, ModelDownloadError> {
        let mut calls = self.calls.lock().unwrap();
        calls.push(path.to_path_buf());
        if self.fail_on.contains(&calls.len()) {
            return Err(ModelDownloadError::HealthCheck(
                "intentional health failure".to_string(),
            ));
        }
        Ok("healthy".to_string())
    }
}

struct CancelHealth {
    cancellation: CancellationToken,
    cancel_on: usize,
    calls: Mutex<usize>,
}

#[async_trait]
impl ModelHealthCheck for CancelHealth {
    async fn check(
        &self,
        _path: &Path,
        _entry: &ModelCatalogEntry,
        _cancellation: &CancellationToken,
    ) -> Result<String, ModelDownloadError> {
        let mut calls = self.calls.lock().unwrap();
        *calls += 1;
        if *calls == self.cancel_on {
            self.cancellation.cancel();
        }
        Ok("healthy".to_string())
    }
}

struct RaceHealth {
    final_path: PathBuf,
}

#[async_trait]
impl ModelHealthCheck for RaceHealth {
    async fn check(
        &self,
        _path: &Path,
        _entry: &ModelCatalogEntry,
        _cancellation: &CancellationToken,
    ) -> Result<String, ModelDownloadError> {
        std::fs::write(&self.final_path, b"racing").unwrap();
        Ok("healthy".to_string())
    }
}

enum ReplacementTarget {
    CheckedPath,
    FinalPath(PathBuf),
}

struct ReplaceHealth {
    target: ReplacementTarget,
    replace_on: usize,
    fail_on: Option<usize>,
    replacement: Vec<u8>,
    calls: Mutex<usize>,
}

#[async_trait]
impl ModelHealthCheck for ReplaceHealth {
    async fn check(
        &self,
        path: &Path,
        _entry: &ModelCatalogEntry,
        _cancellation: &CancellationToken,
    ) -> Result<String, ModelDownloadError> {
        let call = {
            let mut calls = self.calls.lock().unwrap();
            *calls += 1;
            *calls
        };
        if call == self.replace_on {
            let path = match &self.target {
                ReplacementTarget::CheckedPath => path.to_path_buf(),
                ReplacementTarget::FinalPath(path) => path.clone(),
            };
            std::fs::remove_file(&path).unwrap();
            std::fs::write(&path, &self.replacement).unwrap();
        }
        if self.fail_on == Some(call) {
            return Err(ModelDownloadError::HealthCheck(
                "intentional health failure".to_string(),
            ));
        }
        Ok("healthy".to_string())
    }
}

struct StalledHealth {
    started: Arc<Notify>,
}

#[async_trait]
impl ModelHealthCheck for StalledHealth {
    async fn check(
        &self,
        _path: &Path,
        _entry: &ModelCatalogEntry,
        _cancellation: &CancellationToken,
    ) -> Result<String, ModelDownloadError> {
        self.started.notify_one();
        std::future::pending().await
    }
}

struct WorkerGate {
    released: Mutex<bool>,
    changed: Condvar,
}

impl WorkerGate {
    fn new() -> Self {
        Self {
            released: Mutex::new(false),
            changed: Condvar::new(),
        }
    }

    fn wait(&self) {
        let mut released = self.released.lock().unwrap();
        while !*released {
            released = self.changed.wait(released).unwrap();
        }
    }

    fn release(&self) {
        *self.released.lock().unwrap() = true;
        self.changed.notify_all();
    }
}

struct FakeFinalPathCleaner {
    verify_failure: Option<ModelIoOperation>,
    cleanup_failure: Option<ModelIoOperation>,
}

impl FakeFinalPathCleaner {
    fn fault(operation: ModelIoOperation) -> ModelDownloadError {
        ModelDownloadError::io(operation, std::io::Error::other("injected fault"))
    }
}

#[async_trait]
impl FinalPathCleaner for FakeFinalPathCleaner {
    async fn verify(
        &self,
        _path: &Path,
        _identity: &Handle,
        _entry: &ModelCatalogEntry,
        _cancellation: &CancellationToken,
    ) -> Result<(), ModelDownloadError> {
        match self.verify_failure {
            Some(operation) => Err(Self::fault(operation)),
            None => Ok(()),
        }
    }

    async fn cleanup(
        &self,
        _path: &Path,
        _identity: &Handle,
        _entry: &ModelCatalogEntry,
    ) -> Result<(), ModelDownloadError> {
        match self.cleanup_failure {
            Some(operation) => Err(Self::fault(operation)),
            None => Ok(()),
        }
    }
}

struct PanicFinalPathCleaner {
    cleanup_calls: Mutex<usize>,
}

#[async_trait]
impl FinalPathCleaner for PanicFinalPathCleaner {
    async fn verify(
        &self,
        _path: &Path,
        _identity: &Handle,
        _entry: &ModelCatalogEntry,
        _cancellation: &CancellationToken,
    ) -> Result<(), ModelDownloadError> {
        std::panic::panic_any("original final-path panic");
    }

    async fn cleanup(
        &self,
        _path: &Path,
        _identity: &Handle,
        _entry: &ModelCatalogEntry,
    ) -> Result<(), ModelDownloadError> {
        *self.cleanup_calls.lock().unwrap() += 1;
        std::panic::panic_any("final-path cleanup panic");
    }
}

fn response(bytes: &[u8]) -> FakeStep {
    FakeStep::Response(FakeResponse {
        status: 200,
        content_length: Some(bytes.len() as u64),
        location: None,
        body: FakeBody {
            chunks: vec![Ok(bytes.to_vec())].into(),
            cancel_after: None,
            reads: 0,
        },
    })
}

fn stream_response(chunks: Vec<Result<Vec<u8>, String>>, content_length: Option<u64>) -> FakeStep {
    FakeStep::Response(FakeResponse {
        status: 200,
        content_length,
        location: None,
        body: FakeBody {
            chunks: chunks.into(),
            cancel_after: None,
            reads: 0,
        },
    })
}

fn identity_bytes() -> Vec<u8> {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("identity.onnx");
    write_identity(&path).unwrap();
    std::fs::read(path).unwrap()
}

fn entry(bytes: &[u8]) -> ModelCatalogEntry {
    ModelCatalogEntry {
        id: "test-model".to_string(),
        name: "Test model".to_string(),
        version: "1".to_string(),
        capability: AiCapability::Denoise,
        file_name: "model.onnx".to_string(),
        source_url: "https://example.com/model.onnx".to_string(),
        expected_bytes: bytes.len() as u64,
        blake3: blake3::hash(bytes).into(),
        max_redirects: 2,
        license_name: "MIT".to_string(),
        license_url: "https://example.com/license".to_string(),
        commercial_output_review: "reviewed".to_string(),
        commercial_output_approved: true,
        adapter: ModelAdapter::default(),
    }
}

fn request(entry: &ModelCatalogEntry, directory: &Path) -> ModelDownloadRequest {
    ModelDownloadRequest {
        consent: ModelLicenseAcknowledgment {
            catalog_id: entry.id.clone(),
            version: entry.version.clone(),
            blake3: entry.blake3,
            review_fingerprint: entry.review_fingerprint().unwrap(),
            destination_dir: directory.to_path_buf(),
        },
        destination_dir: directory.to_path_buf(),
        cancellation: CancellationToken::new(),
    }
}

fn progress_recorder() -> (
    Arc<Mutex<Vec<ModelDownloadProgress>>>,
    impl Fn(ModelDownloadProgress) + Send + Sync,
) {
    let records = Arc::new(Mutex::new(Vec::new()));
    let callback_records = Arc::clone(&records);
    let callback = move |progress| callback_records.lock().unwrap().push(progress);
    (records, callback)
}

async fn run(
    transport: &FakeTransport,
    entry: &ModelCatalogEntry,
    request: ModelDownloadRequest,
    health: &dyn ModelHealthCheck,
    progress: &(dyn Fn(ModelDownloadProgress) + Send + Sync),
) -> Result<ModelDownloadResult, ModelDownloadError> {
    download_model(transport, entry, request, progress, health).await
}

fn assert_empty(directory: &Path) {
    assert_eq!(std::fs::read_dir(directory).unwrap().count(), 0);
}

#[tokio::test]
async fn downloads_and_executes_health_checks() {
    let bytes = identity_bytes();
    let entry = entry(&bytes);
    let directory = tempfile::tempdir().unwrap();
    let transport = FakeTransport::new(vec![response(&bytes)]);
    let health = OnnxModelHealthCheck;
    let (records, progress) = progress_recorder();
    let result = run(
        &transport,
        &entry,
        request(&entry, directory.path()),
        &health,
        &progress,
    )
    .await
    .unwrap();
    assert!(!result.reused);
    assert_eq!(result.bytes, bytes.len() as u64);
    assert_eq!(std::fs::read(&result.path).unwrap(), bytes);
    assert!(result.health_message.contains("Denoise"));
    let states: Vec<_> = records
        .lock()
        .unwrap()
        .iter()
        .map(|record| record.state)
        .collect();
    assert_eq!(states.first(), Some(&ModelDownloadState::Validating));
    assert_eq!(states.last(), Some(&ModelDownloadState::Complete));
    assert_eq!(
        states
            .iter()
            .filter(|state| **state == ModelDownloadState::CheckingHealth)
            .count(),
        2
    );
    assert!(states.contains(&ModelDownloadState::Finalizing));
    assert_eq!(
        states
            .iter()
            .filter(|state| {
                **state == ModelDownloadState::Complete
                    || **state == ModelDownloadState::Failed
                    || **state == ModelDownloadState::Cancelled
            })
            .count(),
        1
    );
    assert!(
        records
            .lock()
            .unwrap()
            .iter()
            .all(|record| record.message.is_none())
    );
}

#[tokio::test]
async fn reuses_a_matching_existing_file_without_network() {
    let bytes = identity_bytes();
    let entry = entry(&bytes);
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join(&entry.file_name);
    std::fs::write(&path, &bytes).unwrap();
    let transport = FakeTransport::new(vec![]);
    let (health, calls) = FakeHealth::new(vec![]);
    let (_, progress) = progress_recorder();
    let result = run(
        &transport,
        &entry,
        request(&entry, directory.path()),
        &health,
        &progress,
    )
    .await
    .unwrap();
    assert!(result.reused);
    assert!(transport.requests().is_empty());
    assert_eq!(calls.lock().unwrap().as_slice(), &[path]);
}

#[tokio::test]
async fn preserves_a_different_existing_file() {
    let bytes = identity_bytes();
    let entry = entry(&bytes);
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join(&entry.file_name);
    std::fs::write(&path, b"different").unwrap();
    let transport = FakeTransport::new(vec![]);
    let (health, calls) = FakeHealth::new(vec![]);
    let (_, progress) = progress_recorder();
    let error = run(
        &transport,
        &entry,
        request(&entry, directory.path()),
        &health,
        &progress,
    )
    .await
    .unwrap_err();
    assert!(matches!(error, ModelDownloadError::DestinationExists(_)));
    assert_eq!(std::fs::read(path).unwrap(), b"different");
    assert!(calls.lock().unwrap().is_empty());
}

#[tokio::test]
async fn oversized_existing_files_are_rejected_without_reuse_or_network() {
    let bytes = identity_bytes();
    let entry = entry(&bytes);
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join(&entry.file_name);
    let mut oversized = bytes.clone();
    oversized.resize(128 * 1024, 0);
    std::fs::write(&path, &oversized).unwrap();
    let transport = FakeTransport::new(vec![]);
    let (health, calls) = FakeHealth::new(vec![]);
    let (_, progress) = progress_recorder();

    assert!(matches!(
        run(
            &transport,
            &entry,
            request(&entry, directory.path()),
            &health,
            &progress,
        )
        .await,
        Err(ModelDownloadError::DestinationExists(_))
    ));
    assert_eq!(std::fs::read(path).unwrap(), oversized);
    assert!(transport.requests().is_empty());
    assert!(calls.lock().unwrap().is_empty());
}

#[tokio::test]
async fn validates_consent_destination_and_precancellation() {
    let bytes = identity_bytes();
    let entry = entry(&bytes);
    let directory = tempfile::tempdir().unwrap();
    let transport = FakeTransport::new(vec![]);
    let (health, _) = FakeHealth::new(vec![]);
    let (_, progress) = progress_recorder();
    let mut wrong_consent = request(&entry, directory.path());
    wrong_consent.consent.version = "other".to_string();
    assert!(matches!(
        run(&transport, &entry, wrong_consent, &health, &progress).await,
        Err(ModelDownloadError::ConsentRequired(_))
    ));
    let mut relative = request(&entry, directory.path());
    relative.consent.destination_dir = PathBuf::from("relative");
    relative.destination_dir = PathBuf::from("relative");
    assert!(matches!(
        run(&transport, &entry, relative, &health, &progress).await,
        Err(ModelDownloadError::InvalidRequest(_))
    ));
    let cancelled = request(&entry, directory.path());
    cancelled.cancellation.cancel();
    assert!(matches!(
        run(&transport, &entry, cancelled, &health, &progress).await,
        Err(ModelDownloadError::Cancelled)
    ));
    assert!(transport.requests().is_empty());
}

#[tokio::test]
async fn consent_covers_reviewed_metadata_and_the_requested_destination() {
    let bytes = identity_bytes();
    let entry = entry(&bytes);
    let directory = tempfile::tempdir().unwrap();
    let other_directory = tempfile::tempdir().unwrap();
    let transport = FakeTransport::new(vec![]);
    let (health, calls) = FakeHealth::new(vec![]);
    let (_, progress) = progress_recorder();

    let mut changed_license = entry.clone();
    changed_license.license_url = "https://example.com/other-license".to_string();
    let mut changed_source = entry.clone();
    changed_source.source_url = "https://example.com/other-model.onnx".to_string();
    let mut changed_adapter = entry.clone();
    changed_adapter.adapter.halo = 1;
    changed_adapter.adapter.tile_size = Some(64);
    for changed in [changed_license, changed_source, changed_adapter] {
        assert!(matches!(
            run(
                &transport,
                &changed,
                request(&entry, directory.path()),
                &health,
                &progress,
            )
            .await,
            Err(ModelDownloadError::ConsentRequired(_))
        ));
    }

    let mut changed_destination = request(&entry, directory.path());
    changed_destination.destination_dir = other_directory.path().to_path_buf();
    assert!(matches!(
        run(&transport, &entry, changed_destination, &health, &progress,).await,
        Err(ModelDownloadError::ConsentRequired(_))
    ));
    assert!(transport.requests().is_empty());
    assert!(calls.lock().unwrap().is_empty());
    assert_empty(directory.path());
    assert_empty(other_directory.path());
}

#[tokio::test]
async fn follows_only_https_redirects() {
    let bytes = identity_bytes();
    let entry = entry(&bytes);
    let directory = tempfile::tempdir().unwrap();
    let redirect = FakeStep::Response(FakeResponse {
        status: 302,
        content_length: None,
        location: Some("/cdn/model.onnx".to_string()),
        body: FakeBody {
            chunks: VecDeque::new(),
            cancel_after: None,
            reads: 0,
        },
    });
    let transport = FakeTransport::new(vec![redirect, response(&bytes)]);
    let (health, _) = FakeHealth::new(vec![]);
    let (_, progress) = progress_recorder();
    run(
        &transport,
        &entry,
        request(&entry, directory.path()),
        &health,
        &progress,
    )
    .await
    .unwrap();
    assert_eq!(
        transport.requests(),
        vec![
            Url::parse("https://example.com/model.onnx").unwrap(),
            Url::parse("https://example.com/cdn/model.onnx").unwrap()
        ]
    );
}

#[tokio::test]
async fn redirect_queries_are_rejected_before_the_next_request() {
    let bytes = identity_bytes();
    let entry = entry(&bytes);
    let directory = tempfile::tempdir().unwrap();
    let redirect = FakeStep::Response(FakeResponse {
        status: 302,
        content_length: None,
        location: Some("https://cdn.example.com/model.onnx?signature=secret".to_string()),
        body: FakeBody {
            chunks: VecDeque::new(),
            cancel_after: None,
            reads: 0,
        },
    });
    let (health, _) = FakeHealth::new(vec![]);
    let (_, progress) = progress_recorder();

    let transport = FakeTransport::new(vec![redirect]);
    assert!(matches!(
        run(
            &transport,
            &entry,
            request(&entry, directory.path()),
            &health,
            &progress,
        )
        .await,
        Err(ModelDownloadError::InsecureUrl(_))
    ));
    assert_eq!(transport.requests().len(), 1);
    assert_empty(directory.path());
}

#[tokio::test]
async fn rejects_redirect_downgrade_and_excess_redirects() {
    let bytes = identity_bytes();
    let entry = entry(&bytes);
    let directory = tempfile::tempdir().unwrap();
    let downgrade = FakeStep::Response(FakeResponse {
        status: 302,
        content_length: None,
        location: Some("http://example.com/model.onnx".to_string()),
        body: FakeBody {
            chunks: VecDeque::new(),
            cancel_after: None,
            reads: 0,
        },
    });
    let transport = FakeTransport::new(vec![downgrade]);
    let (health, _) = FakeHealth::new(vec![]);
    let (_, progress) = progress_recorder();
    assert!(matches!(
        run(
            &transport,
            &entry,
            request(&entry, directory.path()),
            &health,
            &progress
        )
        .await,
        Err(ModelDownloadError::InsecureUrl(_))
    ));
    assert_empty(directory.path());

    let redirect = FakeStep::Response(FakeResponse {
        status: 302,
        content_length: None,
        location: Some("/again".to_string()),
        body: FakeBody {
            chunks: VecDeque::new(),
            cancel_after: None,
            reads: 0,
        },
    });
    let transport = FakeTransport::new(vec![redirect]);
    let mut limited = entry.clone();
    limited.max_redirects = 0;
    assert!(matches!(
        run(
            &transport,
            &limited,
            request(&limited, directory.path()),
            &health,
            &progress
        )
        .await,
        Err(ModelDownloadError::Transport(_))
    ));
    assert_empty(directory.path());
}

#[tokio::test]
async fn rejects_http_errors_and_transport_failures() {
    let bytes = identity_bytes();
    let entry = entry(&bytes);
    let directory = tempfile::tempdir().unwrap();
    let (health, _) = FakeHealth::new(vec![]);
    let (_, progress) = progress_recorder();
    let missing = FakeStep::Response(FakeResponse {
        status: 404,
        content_length: None,
        location: None,
        body: FakeBody {
            chunks: VecDeque::new(),
            cancel_after: None,
            reads: 0,
        },
    });
    let transport = FakeTransport::new(vec![missing]);
    assert!(matches!(
        run(
            &transport,
            &entry,
            request(&entry, directory.path()),
            &health,
            &progress
        )
        .await,
        Err(ModelDownloadError::Transport(_))
    ));
    let transport = FakeTransport::new(vec![FakeStep::Error("offline".to_string())]);
    assert!(matches!(
        run(
            &transport,
            &entry,
            request(&entry, directory.path()),
            &health,
            &progress
        )
        .await,
        Err(ModelDownloadError::Transport(_))
    ));
    assert_empty(directory.path());
}

#[tokio::test]
async fn rejects_size_and_hash_mismatches_and_cleans_up() {
    let bytes = identity_bytes();
    let entry = entry(&bytes);
    let directory = tempfile::tempdir().unwrap();
    let (health, calls) = FakeHealth::new(vec![]);
    let (_, progress) = progress_recorder();
    let wrong_length = FakeStep::Response(FakeResponse {
        status: 200,
        content_length: Some(1),
        location: None,
        body: FakeBody {
            chunks: VecDeque::new(),
            cancel_after: None,
            reads: 0,
        },
    });
    let transport = FakeTransport::new(vec![wrong_length]);
    assert!(matches!(
        run(
            &transport,
            &entry,
            request(&entry, directory.path()),
            &health,
            &progress
        )
        .await,
        Err(ModelDownloadError::SizeMismatch { .. })
    ));

    let transport = FakeTransport::new(vec![response(b"tiny")]);
    assert!(matches!(
        run(
            &transport,
            &entry,
            request(&entry, directory.path()),
            &health,
            &progress
        )
        .await,
        Err(ModelDownloadError::SizeMismatch { .. })
    ));

    let mut wrong_hash = entry.clone();
    wrong_hash.expected_bytes = 4;
    let transport = FakeTransport::new(vec![response(b"tiny")]);
    assert!(matches!(
        run(
            &transport,
            &wrong_hash,
            request(&wrong_hash, directory.path()),
            &health,
            &progress
        )
        .await,
        Err(ModelDownloadError::HashMismatch { .. })
    ));
    assert!(calls.lock().unwrap().is_empty());
    assert_empty(directory.path());
}

#[tokio::test]
async fn cancellation_removes_temporary_data() {
    let bytes = identity_bytes();
    let entry = entry(&bytes);
    let directory = tempfile::tempdir().unwrap();
    let cancellation = CancellationToken::new();
    let step = FakeStep::Response(FakeResponse {
        status: 200,
        content_length: None,
        location: None,
        body: FakeBody {
            chunks: vec![Ok(bytes.clone()), Ok(bytes.clone())].into(),
            cancel_after: Some((1, cancellation.clone())),
            reads: 0,
        },
    });
    let transport = FakeTransport::new(vec![step]);
    let (health, _) = FakeHealth::new(vec![]);
    let (_, progress) = progress_recorder();
    let mut request = request(&entry, directory.path());
    request.cancellation = cancellation;
    assert!(matches!(
        run(&transport, &entry, request, &health, &progress).await,
        Err(ModelDownloadError::Cancelled)
    ));
    assert_empty(directory.path());
}

#[tokio::test]
async fn health_failures_remove_temporary_and_final_files() {
    let bytes = identity_bytes();
    let entry = entry(&bytes);
    let directory = tempfile::tempdir().unwrap();
    let (_, progress) = progress_recorder();
    let transport = FakeTransport::new(vec![response(&bytes)]);
    let (health, calls) = FakeHealth::new(vec![1]);
    assert!(matches!(
        run(
            &transport,
            &entry,
            request(&entry, directory.path()),
            &health,
            &progress
        )
        .await,
        Err(ModelDownloadError::HealthCheck(_))
    ));
    assert_eq!(calls.lock().unwrap().len(), 1);
    assert_empty(directory.path());

    let transport = FakeTransport::new(vec![response(&bytes)]);
    let (health, calls) = FakeHealth::new(vec![2]);
    assert!(matches!(
        run(
            &transport,
            &entry,
            request(&entry, directory.path()),
            &health,
            &progress
        )
        .await,
        Err(ModelDownloadError::HealthCheck(_))
    ));
    assert_eq!(calls.lock().unwrap().len(), 2);
    assert_empty(directory.path());
}

#[tokio::test]
async fn replacement_during_temporary_health_check_is_rejected() {
    let bytes = identity_bytes();
    let entry = entry(&bytes);
    let directory = tempfile::tempdir().unwrap();
    let transport = FakeTransport::new(vec![response(&bytes)]);
    let health = ReplaceHealth {
        target: ReplacementTarget::CheckedPath,
        replace_on: 1,
        fail_on: None,
        replacement: b"racing".to_vec(),
        calls: Mutex::new(0),
    };
    let (_, progress) = progress_recorder();

    assert!(matches!(
        run(
            &transport,
            &entry,
            request(&entry, directory.path()),
            &health,
            &progress,
        )
        .await,
        Err(ModelDownloadError::IdentityChanged(_))
    ));
    assert_empty(directory.path());
}

#[tokio::test]
async fn replacement_during_existing_file_health_check_is_preserved() {
    let bytes = identity_bytes();
    let entry = entry(&bytes);
    let directory = tempfile::tempdir().unwrap();
    let final_path = directory.path().join(&entry.file_name);
    std::fs::write(&final_path, &bytes).unwrap();
    let transport = FakeTransport::new(vec![]);
    let health = ReplaceHealth {
        target: ReplacementTarget::FinalPath(final_path.clone()),
        replace_on: 1,
        fail_on: None,
        replacement: b"racing".to_vec(),
        calls: Mutex::new(0),
    };
    let (_, progress) = progress_recorder();

    assert!(matches!(
        run(
            &transport,
            &entry,
            request(&entry, directory.path()),
            &health,
            &progress,
        )
        .await,
        Err(ModelDownloadError::IdentityChanged(_))
    ));
    assert_eq!(std::fs::read(final_path).unwrap(), b"racing");
    assert!(transport.requests().is_empty());
}

#[tokio::test]
async fn replacement_during_final_health_check_survives_cleanup() {
    let bytes = identity_bytes();
    let entry = entry(&bytes);
    for fail_on in [None, Some(2)] {
        let directory = tempfile::tempdir().unwrap();
        let final_path = directory.path().join(&entry.file_name);
        let transport = FakeTransport::new(vec![response(&bytes)]);
        let health = ReplaceHealth {
            target: ReplacementTarget::FinalPath(final_path.clone()),
            replace_on: 2,
            fail_on,
            replacement: b"racing".to_vec(),
            calls: Mutex::new(0),
        };
        let (_, progress) = progress_recorder();

        let error = run(
            &transport,
            &entry,
            request(&entry, directory.path()),
            &health,
            &progress,
        )
        .await
        .unwrap_err();
        if fail_on.is_some() {
            assert!(matches!(
                &error,
                ModelDownloadError::CleanupFailed { trigger, cleanup }
                    if matches!(trigger.as_ref(), ModelDownloadError::HealthCheck(_))
                        && matches!(cleanup.as_ref(), ModelDownloadError::IdentityChanged(_))
            ));
        } else {
            assert!(matches!(&error, ModelDownloadError::IdentityChanged(_)));
        }
        assert_eq!(std::fs::read(&final_path).unwrap(), b"racing");
        assert_eq!(std::fs::read_dir(directory.path()).unwrap().count(), 1);
        assert_eq!(*health.calls.lock().unwrap(), 2);
    }
}

#[tokio::test]
async fn invalid_onnx_fails_the_real_health_check() {
    let bytes = b"not an ONNX model".to_vec();
    let entry = entry(&bytes);
    let directory = tempfile::tempdir().unwrap();
    let transport = FakeTransport::new(vec![response(&bytes)]);
    let health = OnnxModelHealthCheck;
    let (_, progress) = progress_recorder();
    assert!(matches!(
        run(
            &transport,
            &entry,
            request(&entry, directory.path()),
            &health,
            &progress
        )
        .await,
        Err(ModelDownloadError::HealthCheck(_))
    ));
    assert_empty(directory.path());
}

#[tokio::test]
async fn truncated_and_oversized_streams_are_rejected() {
    let bytes = identity_bytes();
    let entry = entry(&bytes);
    let directory = tempfile::tempdir().unwrap();
    let (health, calls) = FakeHealth::new(vec![]);
    let (_, progress) = progress_recorder();
    let truncated = stream_response(vec![Ok(bytes[..16].to_vec())], None);
    let transport = FakeTransport::new(vec![truncated]);
    assert!(matches!(
        run(
            &transport,
            &entry,
            request(&entry, directory.path()),
            &health,
            &progress
        )
        .await,
        Err(ModelDownloadError::SizeMismatch { .. })
    ));
    assert_empty(directory.path());

    let mut small = entry.clone();
    small.expected_bytes = 4;
    small.blake3 = blake3::hash(b"tiny").into();
    let oversized = stream_response(vec![Ok(b"tiny".to_vec()), Ok(b"extra".to_vec())], None);
    let transport = FakeTransport::new(vec![oversized]);
    assert!(matches!(
        run(
            &transport,
            &small,
            request(&small, directory.path()),
            &health,
            &progress
        )
        .await,
        Err(ModelDownloadError::SizeMismatch { .. })
    ));
    assert!(calls.lock().unwrap().is_empty());
    assert_empty(directory.path());
}

#[tokio::test]
async fn body_errors_clean_up_temporary_data() {
    let bytes = identity_bytes();
    let entry = entry(&bytes);
    let directory = tempfile::tempdir().unwrap();
    let transport = FakeTransport::new(vec![stream_response(
        vec![Err("body failed".to_string())],
        None,
    )]);
    let (health, _) = FakeHealth::new(vec![]);
    let (_, progress) = progress_recorder();
    assert!(matches!(
        run(
            &transport,
            &entry,
            request(&entry, directory.path()),
            &health,
            &progress
        )
        .await,
        Err(ModelDownloadError::Transport(_))
    ));
    assert_empty(directory.path());
}

#[tokio::test]
async fn cancellation_during_either_health_check_cleans_up() {
    let bytes = identity_bytes();
    let entry = entry(&bytes);
    for cancel_on in [1, 2] {
        let directory = tempfile::tempdir().unwrap();
        let transport = FakeTransport::new(vec![response(&bytes)]);
        let health = CancelHealth {
            cancellation: CancellationToken::new(),
            cancel_on,
            calls: Mutex::new(0),
        };
        let cancellation = health.cancellation.clone();
        let (_, progress) = progress_recorder();
        let mut request = request(&entry, directory.path());
        request.cancellation = cancellation;
        assert!(matches!(
            run(&transport, &entry, request, &health, &progress).await,
            Err(ModelDownloadError::Cancelled)
        ));
        assert_empty(directory.path());
    }
}

#[tokio::test]
async fn stalled_health_check_observes_cancellation_and_reports_terminal_progress() {
    let bytes = identity_bytes();
    let entry = entry(&bytes);
    let directory = tempfile::tempdir().unwrap();
    let transport = FakeTransport::new(vec![response(&bytes)]);
    let started = Arc::new(Notify::new());
    let health = StalledHealth {
        started: Arc::clone(&started),
    };
    let cancellation = CancellationToken::new();
    let mut request = request(&entry, directory.path());
    request.cancellation = cancellation.clone();
    let (records, progress) = progress_recorder();

    let download = run(&transport, &entry, request, &health, &progress);
    let cancel = async move {
        started.notified().await;
        cancellation.cancel();
    };
    let (result, ()) = tokio::join!(download, cancel);

    let error = result.unwrap_err();
    assert!(matches!(&error, ModelDownloadError::Cancelled));
    assert_empty(directory.path());
    let records = records.lock().unwrap();
    let terminal: Vec<_> = records
        .iter()
        .filter(|record| {
            record.state == ModelDownloadState::Complete
                || record.state == ModelDownloadState::Failed
                || record.state == ModelDownloadState::Cancelled
        })
        .collect();
    assert_eq!(terminal.len(), 1);
    assert_eq!(terminal[0].state, ModelDownloadState::Cancelled);
    assert_eq!(terminal[0].message, Some(error.public_message()));
}

#[tokio::test]
async fn filesystem_cancellation_waits_for_stalled_workers() {
    for operation in [
        ModelIoOperation::CreateDirectory,
        ModelIoOperation::CreateTemporary,
        ModelIoOperation::Permissions,
        ModelIoOperation::Open,
        ModelIoOperation::Metadata,
        ModelIoOperation::Read,
        ModelIoOperation::Write,
        ModelIoOperation::Sync,
        ModelIoOperation::Remove,
        ModelIoOperation::Identity,
    ] {
        let gate = Arc::new(WorkerGate::new());
        let started = Arc::new(Notify::new());
        let cancellation = CancellationToken::new();
        let task_gate = Arc::clone(&gate);
        let task_started = Arc::clone(&started);
        let task_cancellation = cancellation.clone();
        let task = tokio::spawn(async move {
            run_fs(&task_cancellation, operation, move || {
                task_started.notify_one();
                task_gate.wait();
                Ok(())
            })
            .await
        });

        started.notified().await;
        cancellation.cancel();
        tokio::time::sleep(Duration::from_millis(10)).await;
        assert!(
            !task.is_finished(),
            "{operation} returned before its worker finished"
        );
        gate.release();
        assert!(
            matches!(
                task.await.expect("filesystem worker should not panic"),
                Err(ModelDownloadError::Cancelled)
            ),
            "{operation}"
        );
    }
}

#[cfg(unix)]
#[tokio::test]
async fn staging_directory_permissions_are_exactly_owner_only() {
    use std::os::unix::fs::PermissionsExt;

    let destination = tempfile::tempdir().unwrap();
    let creation = create_staging(destination.path(), &CancellationToken::new())
        .await
        .unwrap();
    let mode = std::fs::metadata(&creation.directory)
        .unwrap()
        .permissions()
        .mode()
        & 0o777;
    assert_eq!(mode, 0o700);

    let (file, temporary_path) = creation.temporary.into_parts();
    drop(file);
    std::fs::remove_file(&temporary_path).unwrap();
    std::fs::remove_dir_all(&creation.directory).unwrap();
    assert_empty(destination.path());
}

#[cfg(unix)]
#[tokio::test]
async fn permission_stage_failure_cleans_up_before_model_file_creation() {
    let destination = tempfile::tempdir().unwrap();
    let result = create_staging_with_hook(
        destination.path(),
        &CancellationToken::new(),
        |staging_path| {
            assert_eq!(std::fs::read_dir(staging_path).unwrap().count(), 0);
            Err(ModelDownloadError::io(
                ModelIoOperation::Permissions,
                std::io::Error::other("injected permission failure"),
            ))
        },
    )
    .await;

    assert!(matches!(
        result,
        Err(ModelDownloadError::Io {
            operation: ModelIoOperation::Permissions,
            ..
        })
    ));
    assert_empty(destination.path());
}

#[cfg(unix)]
#[tokio::test]
async fn staging_symlink_swap_cannot_change_or_populate_the_target() {
    use std::os::unix::fs::{PermissionsExt, symlink};

    let destination = tempfile::tempdir().unwrap();
    let victim = tempfile::tempdir().unwrap();
    let keep = victim.path().join("keep.txt");
    std::fs::write(&keep, b"keep").unwrap();
    std::fs::set_permissions(victim.path(), std::fs::Permissions::from_mode(0o755)).unwrap();
    let moved = destination.path().join("moved-staging");
    let moved_hook = moved.clone();
    let victim_hook = victim.path().to_path_buf();

    let creation = create_staging_with_hook(
        destination.path(),
        &CancellationToken::new(),
        move |staging_path| {
            std::fs::rename(staging_path, &moved_hook).unwrap();
            symlink(&victim_hook, staging_path).unwrap();
            Ok(())
        },
    )
    .await
    .unwrap();

    let temporary_name = creation
        .temporary
        .path()
        .file_name()
        .unwrap()
        .to_os_string();
    let actual_temporary = moved.join(&temporary_name);
    assert!(actual_temporary.exists());
    assert_eq!(
        std::fs::metadata(victim.path())
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        0o755
    );
    assert_eq!(std::fs::read(&keep).unwrap(), b"keep");
    assert_eq!(std::fs::read_dir(victim.path()).unwrap().count(), 1);
    assert_eq!(
        std::fs::metadata(&moved).unwrap().permissions().mode() & 0o777,
        0o700
    );
    assert_eq!(std::fs::read_dir(&moved).unwrap().count(), 1);

    let (file, temporary_path) = creation.temporary.into_parts();
    drop(file);
    drop(temporary_path);
    std::fs::remove_file(&actual_temporary).unwrap();
    std::fs::remove_dir_all(&moved).unwrap();
    std::fs::remove_file(&creation.directory).unwrap();
    assert_empty(destination.path());
}

#[cfg(unix)]
#[tokio::test]
async fn staging_directory_cleanup_rejects_replaced_or_missing_pathname() {
    let destination = tempfile::tempdir().unwrap();
    let creation = create_staging(destination.path(), &CancellationToken::new())
        .await
        .unwrap();
    let crate::ai::model_download::unix::UnixStaging {
        directory,
        temporary,
        identity: _,
        io,
    } = creation;
    let (file, temporary_path) = temporary.into_parts();
    drop(file);
    drop(temporary_path);
    io.cleanup_temporary().unwrap();

    let moved = destination.path().join("moved-staging");
    std::fs::rename(&directory, &moved).unwrap();
    std::fs::create_dir(&directory).unwrap();
    let error = io.cleanup_directory().unwrap_err();
    assert!(matches!(
        error,
        ModelDownloadError::Io {
            operation: ModelIoOperation::Remove,
            ..
        }
    ));
    assert!(directory.is_dir());
    assert!(moved.is_dir());

    std::fs::remove_dir(&directory).unwrap();
    let error = io.cleanup_directory().unwrap_err();
    assert!(matches!(
        error,
        ModelDownloadError::Io {
            operation: ModelIoOperation::Metadata,
            ..
        }
    ));
    assert!(moved.is_dir());
    std::fs::remove_dir(&moved).unwrap();
    assert_empty(destination.path());
}

#[tokio::test]
async fn staging_cleanup_reports_injected_file_and_directory_failures() {
    let destination = tempfile::tempdir().unwrap();
    let staging = destination.path().join("staging");
    std::fs::create_dir(&staging).unwrap();
    let mut builder = tempfile::Builder::new();
    builder.disable_cleanup(true);
    let temporary = builder.tempfile_in(&staging).unwrap();
    let temporary_file_path = temporary.path().to_path_buf();
    let (file, temporary_path) = temporary.into_parts();
    drop(file);

    let error = cleanup_staging_with(
        Some(temporary_path),
        staging.clone(),
        |_| Err(FakeFinalPathCleaner::fault(ModelIoOperation::Remove)),
        |_| Err(FakeFinalPathCleaner::fault(ModelIoOperation::Remove)),
    )
    .await
    .unwrap_err();
    assert!(matches!(
        &error,
        ModelDownloadError::CleanupFailed { trigger, cleanup }
            if matches!(trigger.as_ref(), ModelDownloadError::Io {
                operation: ModelIoOperation::Remove,
                ..
            }) && matches!(cleanup.as_ref(), ModelDownloadError::Io {
                operation: ModelIoOperation::Remove,
                ..
            })
    ));
    assert!(temporary_file_path.exists());
    assert!(staging.exists());

    std::fs::remove_file(&temporary_file_path).unwrap();
    std::fs::remove_dir_all(&staging).unwrap();
    assert_empty(destination.path());
}

#[tokio::test]
async fn cleanup_failures_propagate_on_success_and_error_paths() {
    let success = with_cleanup::<()>(
        Ok(()),
        Err(FakeFinalPathCleaner::fault(ModelIoOperation::Remove)),
    );
    assert!(matches!(
        success,
        Err(ModelDownloadError::Io {
            operation: ModelIoOperation::Remove,
            ..
        })
    ));

    let failure = with_cleanup::<()>(
        Err(ModelDownloadError::HealthCheck("health".to_string())),
        Err(FakeFinalPathCleaner::fault(ModelIoOperation::Remove)),
    );
    assert!(matches!(
        failure,
        Err(ModelDownloadError::CleanupFailed { trigger, cleanup })
            if matches!(trigger.as_ref(), ModelDownloadError::HealthCheck(_))
                && matches!(cleanup.as_ref(), ModelDownloadError::Io {
                    operation: ModelIoOperation::Remove,
                    ..
                })
    ));
}

#[tokio::test]
async fn panic_after_staging_creation_still_cleans_up_before_resuming() {
    let bytes = identity_bytes();
    let entry = entry(&bytes);
    let directory = tempfile::tempdir().unwrap();
    let transport = FakeTransport::new(vec![response(&bytes)]);
    let (health, _) = FakeHealth::new(vec![]);
    let progress = |update: ModelDownloadProgress| {
        if update.state == ModelDownloadState::Downloading && update.downloaded_bytes > 0 {
            panic!("intentional progress callback panic");
        }
    };

    let outcome = catch_unwind(run(
        &transport,
        &entry,
        request(&entry, directory.path()),
        &health,
        &progress,
    ))
    .await;
    assert!(outcome.is_err());
    assert_empty(directory.path());
}

#[tokio::test]
async fn post_persistence_panic_cleans_final_and_staging_before_resuming() {
    let bytes = identity_bytes();
    let entry = entry(&bytes);
    let directory = tempfile::tempdir().unwrap();
    let final_path = directory.path().join(&entry.file_name);
    let transport = FakeTransport::new(vec![response(&bytes)]);
    let (health, _) = FakeHealth::new(vec![]);
    let checking_health = Arc::new(Mutex::new(0));
    let callback_checking = Arc::clone(&checking_health);
    let callback_final = final_path.clone();
    let progress = move |update: ModelDownloadProgress| {
        if update.state == ModelDownloadState::CheckingHealth {
            let mut calls = callback_checking.lock().unwrap();
            *calls += 1;
            if *calls == 2 {
                assert!(callback_final.exists(), "panic must follow persistence");
                std::panic::panic_any("intentional post-persistence panic");
            }
        }
    };

    let outcome = catch_unwind(run(
        &transport,
        &entry,
        request(&entry, directory.path()),
        &health,
        &progress,
    ))
    .await;
    let Err(payload) = outcome else {
        panic!("post-persistence callback should panic");
    };
    assert_eq!(
        payload.downcast_ref::<&str>().copied(),
        Some("intentional post-persistence panic")
    );
    assert!(!final_path.exists());
    assert_empty(directory.path());
}

#[tokio::test]
async fn final_cleanup_panic_preserves_original_payload_and_runs_once() {
    let bytes = identity_bytes();
    let entry = entry(&bytes);
    let directory = tempfile::tempdir().unwrap();
    let final_path = directory.path().join(&entry.file_name);
    std::fs::write(&final_path, &bytes).unwrap();
    let identity = Handle::from_path(&final_path).unwrap();
    let cleaner = PanicFinalPathCleaner {
        cleanup_calls: Mutex::new(0),
    };
    let (health, _) = FakeHealth::new(vec![]);
    let (_, progress) = progress_recorder();

    let outcome = catch_unwind(check_final_path_with_cleaner(
        &final_path,
        &identity,
        &entry,
        &CancellationToken::new(),
        &progress,
        &health,
        &cleaner,
    ))
    .await;
    let Err(payload) = outcome else {
        panic!("final-path verification should panic");
    };
    assert_eq!(
        payload.downcast_ref::<&str>().copied(),
        Some("original final-path panic")
    );
    assert_eq!(*cleaner.cleanup_calls.lock().unwrap(), 1);
    assert_eq!(std::fs::read(final_path).unwrap(), bytes);
}

#[tokio::test]
async fn cancelled_stalled_persistence_is_cleaned_after_the_worker_finishes() {
    let bytes = identity_bytes();
    let entry = entry(&bytes);
    let destination = tempfile::tempdir().unwrap();
    let creation = create_staging(destination.path(), &CancellationToken::new())
        .await
        .unwrap();
    let crate::ai::model_download::unix::UnixStaging {
        directory,
        mut temporary,
        identity,
        io,
    } = creation;
    temporary.as_file_mut().write_all(&bytes).unwrap();
    temporary.as_file().sync_all().unwrap();
    let (file, temporary_path) = temporary.into_parts();
    drop(file);
    drop(temporary_path);
    let final_path = destination.path().join(&entry.file_name);

    let gate = Arc::new(WorkerGate::new());
    let started = Arc::new(Notify::new());
    let cancellation = CancellationToken::new();
    let task_gate = Arc::clone(&gate);
    let task_started = Arc::clone(&started);
    let task_cancellation = cancellation.clone();
    let task_final_name = entry.file_name.clone();
    let task = tokio::spawn(async move {
        persist_using(&task_cancellation, move |_| {
            task_started.notify_one();
            task_gate.wait();
            io.persist(&task_final_name)
        })
        .await
    });

    started.notified().await;
    cancellation.cancel();
    tokio::time::sleep(Duration::from_millis(10)).await;
    assert!(!task.is_finished());
    gate.release();
    let persist_result = task.await.expect("persist worker should not panic");
    assert!(persist_result.is_ok(), "{persist_result:?}");
    assert!(final_path.exists());

    let (health, calls) = FakeHealth::new(vec![]);
    let (_, progress) = progress_recorder();
    let error = check_final_path(
        &final_path,
        &identity,
        &entry,
        &cancellation,
        &progress,
        &health,
    )
    .await
    .unwrap_err();
    assert!(matches!(&error, ModelDownloadError::Cancelled));
    assert!(!final_path.exists());
    assert!(calls.lock().unwrap().is_empty());
    assert_eq!(std::fs::read_dir(&directory).unwrap().count(), 0);
    std::fs::remove_dir_all(&directory).unwrap();
    assert_empty(destination.path());
}

#[tokio::test]
async fn post_persistence_io_and_cleanup_failures_preserve_both_errors() {
    let bytes = identity_bytes();
    let entry = entry(&bytes);
    let directory = tempfile::tempdir().unwrap();
    let final_path = directory.path().join(&entry.file_name);
    std::fs::write(&final_path, &bytes).unwrap();
    let identity = Handle::from_path(&final_path).unwrap();
    let (_, progress) = progress_recorder();

    let cleaner = FakeFinalPathCleaner {
        verify_failure: Some(ModelIoOperation::Metadata),
        cleanup_failure: Some(ModelIoOperation::Metadata),
    };
    let (health, calls) = FakeHealth::new(vec![]);
    let error = check_final_path_with_cleaner(
        &final_path,
        &identity,
        &entry,
        &CancellationToken::new(),
        &progress,
        &health,
        &cleaner,
    )
    .await
    .unwrap_err();
    assert!(matches!(
        &error,
        ModelDownloadError::CleanupFailed { trigger, cleanup }
            if matches!(trigger.as_ref(), ModelDownloadError::Io {
                operation: ModelIoOperation::Metadata,
                ..
            }) && matches!(cleanup.as_ref(), ModelDownloadError::Io {
                operation: ModelIoOperation::Metadata,
                ..
            })
    ));
    assert!(calls.lock().unwrap().is_empty());
    assert_eq!(std::fs::read(&final_path).unwrap(), bytes);

    let cleaner = FakeFinalPathCleaner {
        verify_failure: None,
        cleanup_failure: Some(ModelIoOperation::Remove),
    };
    let (health, _) = FakeHealth::new(vec![1]);
    let error = check_final_path_with_cleaner(
        &final_path,
        &identity,
        &entry,
        &CancellationToken::new(),
        &progress,
        &health,
        &cleaner,
    )
    .await
    .unwrap_err();
    assert!(matches!(
        &error,
        ModelDownloadError::CleanupFailed { trigger, cleanup }
            if matches!(trigger.as_ref(), ModelDownloadError::HealthCheck(_))
                && matches!(cleanup.as_ref(), ModelDownloadError::Io {
                    operation: ModelIoOperation::Remove,
                    ..
                })
    ));
    let message = error.public_message();
    assert!(message.contains("health check"));
    assert!(message.contains("cleanup"));
    assert_eq!(std::fs::read(&final_path).unwrap(), bytes);
}

#[tokio::test]
async fn failed_progress_is_single_terminal_and_sanitized() {
    let bytes = identity_bytes();
    let entry = entry(&bytes);
    let directory = tempfile::tempdir().unwrap();
    let secret = "https://user:pass@example.com/model.onnx?token=secret";
    let transport = FakeTransport::new(vec![FakeStep::Error(secret.to_string())]);
    let (health, _) = FakeHealth::new(vec![]);
    let (records, progress) = progress_recorder();

    let error = run(
        &transport,
        &entry,
        request(&entry, directory.path()),
        &health,
        &progress,
    )
    .await
    .unwrap_err();

    let records = records.lock().unwrap();
    let terminal: Vec<_> = records
        .iter()
        .filter(|record| {
            record.state == ModelDownloadState::Complete
                || record.state == ModelDownloadState::Failed
                || record.state == ModelDownloadState::Cancelled
        })
        .collect();
    assert_eq!(terminal.len(), 1);
    assert_eq!(terminal[0].state, ModelDownloadState::Failed);
    let message = terminal[0].message.as_ref().unwrap();
    assert_eq!(message, &error.public_message());
    assert!(!message.contains("secret"));
    assert!(!message.contains("user:pass"));
    assert_empty(directory.path());
}

#[tokio::test]
async fn atomic_persistence_preserves_a_racing_destination() {
    let bytes = identity_bytes();
    let entry = entry(&bytes);
    let directory = tempfile::tempdir().unwrap();
    let final_path = directory.path().join(&entry.file_name);
    let transport = FakeTransport::new(vec![response(&bytes)]);
    let health = RaceHealth {
        final_path: final_path.clone(),
    };
    let (_, progress) = progress_recorder();
    assert!(matches!(
        run(
            &transport,
            &entry,
            request(&entry, directory.path()),
            &health,
            &progress
        )
        .await,
        Err(ModelDownloadError::Io { .. })
    ));
    assert_eq!(std::fs::read(final_path).unwrap(), b"racing");
    assert_eq!(std::fs::read_dir(directory.path()).unwrap().count(), 1);
}

#[cfg(unix)]
#[tokio::test]
async fn symbolic_link_destinations_are_not_followed() {
    use std::os::unix::fs::symlink;

    let bytes = identity_bytes();
    let entry = entry(&bytes);
    let outside = tempfile::tempdir().unwrap();
    let target = outside.path().join("target.onnx");
    std::fs::write(&target, &bytes).unwrap();
    let directory = tempfile::tempdir().unwrap();
    let destination = directory.path().join(&entry.file_name);
    symlink(&target, &destination).unwrap();
    let transport = FakeTransport::new(vec![]);
    let (health, calls) = FakeHealth::new(vec![]);
    let (_, progress) = progress_recorder();
    assert!(matches!(
        run(
            &transport,
            &entry,
            request(&entry, directory.path()),
            &health,
            &progress
        )
        .await,
        Err(ModelDownloadError::DestinationExists(_))
    ));
    assert_eq!(std::fs::read(target).unwrap(), bytes);
    assert!(transport.requests().is_empty());
    assert!(calls.lock().unwrap().is_empty());
}

// ==========================================================================
// renameat_with(NOREPLACE) validation
//
// These tests validate the atomicity guarantees that the download
// finalization depends on. They must pass on every supported
// kernel/filesystem before a real catalog entry is enabled. The tests
// record which filesystem they ran on so the results can be documented.
// ==========================================================================

/// Returns the filesystem type of a path on Linux (e.g. "ext4", "tmpfs").
#[cfg(target_os = "linux")]
fn filesystem_type(path: &Path) -> String {
    use std::os::unix::fs::MetadataExt;
    let metadata = std::fs::metadata(path).unwrap();
    let dev = metadata.dev();
    if let Ok(mountinfo) = std::fs::read_to_string("/proc/self/mountinfo") {
        for line in mountinfo.lines() {
            let fields: Vec<_> = line.split_whitespace().collect();
            if fields.len() >= 3
                && let Some((major, _minor)) = fields[2].split_once(':')
            {
                let major: u64 = major.parse().unwrap_or(0);
                if major == (dev >> 8)
                    && let Some(pos) = fields.iter().position(|f| *f == "-")
                    && pos + 1 < fields.len()
                {
                    return fields[pos + 1].to_string();
                }
            }
        }
    }
    format!("dev:{dev}")
}

#[cfg(not(target_os = "linux"))]
fn filesystem_type(_path: &Path) -> String {
    "unknown".to_string()
}

/// Validates that `renameat_with(NOREPLACE)` succeeds when the target does
/// not exist, and that the source is atomically moved.
#[test]
fn renameat_noreplace_succeeds_when_target_absent() {
    let dir = tempfile::tempdir().unwrap();
    let fs_type = filesystem_type(dir.path());
    let source = dir.path().join("source.tmp");
    let target = dir.path().join("target.onnx");
    std::fs::write(&source, b"model-bytes").unwrap();

    let dir_fd = rustix::fs::open(
        dir.path(),
        rustix::fs::OFlags::RDONLY | rustix::fs::OFlags::DIRECTORY,
        rustix::fs::Mode::empty(),
    )
    .unwrap();

    rustix::fs::renameat_with(
        &dir_fd,
        "source.tmp",
        &dir_fd,
        "target.onnx",
        rustix::fs::RenameFlags::NOREPLACE,
    )
    .unwrap();

    assert!(!source.exists(), "source should be gone after rename");
    assert_eq!(std::fs::read(&target).unwrap(), b"model-bytes");
    eprintln!("renameat NOREPLACE success case passed on filesystem: {fs_type}");
}

/// Validates that `renameat_with(NOREPLACE)` fails with EEXIST when the
/// target exists, and that neither file is modified.
#[test]
fn renameat_noreplace_fails_when_target_exists() {
    let dir = tempfile::tempdir().unwrap();
    let fs_type = filesystem_type(dir.path());
    let source = dir.path().join("source.tmp");
    let target = dir.path().join("target.onnx");
    std::fs::write(&source, b"new-bytes").unwrap();
    std::fs::write(&target, b"existing-bytes").unwrap();

    let dir_fd = rustix::fs::open(
        dir.path(),
        rustix::fs::OFlags::RDONLY | rustix::fs::OFlags::DIRECTORY,
        rustix::fs::Mode::empty(),
    )
    .unwrap();

    let result = rustix::fs::renameat_with(
        &dir_fd,
        "source.tmp",
        &dir_fd,
        "target.onnx",
        rustix::fs::RenameFlags::NOREPLACE,
    );

    assert!(
        matches!(result, Err(rustix::io::Errno::EXIST)),
        "expected EEXIST, got {result:?}"
    );
    assert_eq!(std::fs::read(&source).unwrap(), b"new-bytes");
    assert_eq!(std::fs::read(&target).unwrap(), b"existing-bytes");
    eprintln!("renameat NOREPLACE EEXIST case passed on filesystem: {fs_type}");
}

/// Validates that `renameat_with(NOREPLACE)` works across directories on
/// the same filesystem (the staging → destination move).
#[test]
fn renameat_noreplace_across_directories_same_filesystem() {
    let dir = tempfile::tempdir().unwrap();
    let fs_type = filesystem_type(dir.path());
    let staging = dir.path().join("staging");
    let destination = dir.path().join("destination");
    std::fs::create_dir(&staging).unwrap();
    std::fs::create_dir(&destination).unwrap();

    let source = staging.join("model.tmp");
    std::fs::write(&source, b"model-bytes").unwrap();

    let staging_fd = rustix::fs::open(
        &staging,
        rustix::fs::OFlags::RDONLY | rustix::fs::OFlags::DIRECTORY,
        rustix::fs::Mode::empty(),
    )
    .unwrap();
    let dest_fd = rustix::fs::open(
        &destination,
        rustix::fs::OFlags::RDONLY | rustix::fs::OFlags::DIRECTORY,
        rustix::fs::Mode::empty(),
    )
    .unwrap();

    rustix::fs::renameat_with(
        &staging_fd,
        "model.tmp",
        &dest_fd,
        "model.onnx",
        rustix::fs::RenameFlags::NOREPLACE,
    )
    .unwrap();

    assert!(!source.exists());
    assert_eq!(
        std::fs::read(destination.join("model.onnx")).unwrap(),
        b"model-bytes"
    );
    eprintln!("renameat NOREPLACE cross-directory case passed on filesystem: {fs_type}");
}

/// Validates that `renameat_with(NOREPLACE)` across directories also
/// fails cleanly with EEXIST when the target exists.
#[test]
fn renameat_noreplace_across_directories_target_exists() {
    let dir = tempfile::tempdir().unwrap();
    let fs_type = filesystem_type(dir.path());
    let staging = dir.path().join("staging");
    let destination = dir.path().join("destination");
    std::fs::create_dir(&staging).unwrap();
    std::fs::create_dir(&destination).unwrap();

    std::fs::write(staging.join("model.tmp"), b"new-bytes").unwrap();
    std::fs::write(destination.join("model.onnx"), b"existing-bytes").unwrap();

    let staging_fd = rustix::fs::open(
        &staging,
        rustix::fs::OFlags::RDONLY | rustix::fs::OFlags::DIRECTORY,
        rustix::fs::Mode::empty(),
    )
    .unwrap();
    let dest_fd = rustix::fs::open(
        &destination,
        rustix::fs::OFlags::RDONLY | rustix::fs::OFlags::DIRECTORY,
        rustix::fs::Mode::empty(),
    )
    .unwrap();

    let result = rustix::fs::renameat_with(
        &staging_fd,
        "model.tmp",
        &dest_fd,
        "model.onnx",
        rustix::fs::RenameFlags::NOREPLACE,
    );

    assert!(
        matches!(result, Err(rustix::io::Errno::EXIST)),
        "expected EEXIST, got {result:?}"
    );
    assert_eq!(
        std::fs::read(staging.join("model.tmp")).unwrap(),
        b"new-bytes"
    );
    assert_eq!(
        std::fs::read(destination.join("model.onnx")).unwrap(),
        b"existing-bytes"
    );
    eprintln!("renameat NOREPLACE cross-directory EEXIST case passed on filesystem: {fs_type}");
}

/// Documents the filesystems on which the NOREPLACE tests were run.
/// Run with `--nocapture` to see the output.
#[test]
fn document_renameat_noreplace_filesystem_coverage() {
    let dir = tempfile::tempdir().unwrap();
    let fs_type = filesystem_type(dir.path());
    eprintln!("renameat_with(NOREPLACE) tests ran on filesystem: {fs_type}");
    if let Ok(version) = std::fs::read_to_string("/proc/version") {
        eprintln!("Kernel: {}", version.trim());
    }
}
