//! Public application boundary for verified AI model downloads.
//!
//! This module wraps the crate-private download machinery and exposes a
//! clean API for the app layer. All workflow logic stays in services; the
//! app only provides UI widgets and passes user consent through.

use std::path::PathBuf;

use lumenark_ai::{
    CatalogEntry, ModelCatalogEntry, ModelDownloadError, ModelDownloadProgress,
    ModelDownloadRequest, ModelDownloadResult, ModelLicenseAcknowledgment, catalog_entry,
    curated_catalog,
};
use tokio_util::sync::CancellationToken;

use crate::ai::model_download::download_model;
use crate::ai::model_download::health::OnnxModelHealthCheck;
use crate::ai::model_download::transport::ReqwestModelTransport;

/// The reviewed model catalog compiled into this binary.
///
/// Only these entries may be offered for download. Disabled entries are
/// visible in the UI but cannot be downloaded until their real-model
/// dependencies pass.
pub fn available_models() -> Vec<CatalogEntry> {
    curated_catalog()
}

/// Returns a catalog entry by its stable ID.
pub fn model_by_id(id: &str) -> Option<CatalogEntry> {
    catalog_entry(id)
}

/// A handle to an in-progress model download.
///
/// Create this before starting the download, store it in the UI state, and
/// call [`Self::cancel`] to stop the download. The download observes
/// cancellation at every I/O boundary and cleans up staging files.
#[derive(Clone)]
pub struct ModelDownloadHandle {
    cancellation: CancellationToken,
}

impl ModelDownloadHandle {
    /// Creates a new handle for one download.
    pub fn new() -> Self {
        Self {
            cancellation: CancellationToken::new(),
        }
    }

    /// Requests cancellation of the download. The download stops at the
    /// next I/O boundary and cleans up any staging files.
    pub fn cancel(&self) {
        self.cancellation.cancel();
    }

    /// Whether cancellation was requested.
    pub fn is_cancelled(&self) -> bool {
        self.cancellation.is_cancelled()
    }
}

impl Default for ModelDownloadHandle {
    fn default() -> Self {
        Self::new()
    }
}

/// Runs a verified model download.
///
/// The `entry` must come from [`available_models`] and be enabled. The
/// `consent` must exactly match the entry's reviewed metadata, content
/// hash, and destination — see [`ModelLicenseAcknowledgment`] and
/// [`build_consent`].
///
/// Progress is reported through `progress` on every state change and byte
/// chunk. The callback runs on the download task's thread; the app should
/// forward events to the UI through shared state or the task system.
///
/// Cancellation is observed through the `handle`.
pub async fn download_model_with_handle(
    handle: &ModelDownloadHandle,
    entry: &ModelCatalogEntry,
    consent: ModelLicenseAcknowledgment,
    destination_dir: PathBuf,
    progress: impl Fn(ModelDownloadProgress) + Send + Sync + 'static,
) -> Result<ModelDownloadResult, ModelDownloadError> {
    entry.validate()?;

    let request = ModelDownloadRequest {
        consent,
        destination_dir,
        cancellation: handle.cancellation.clone(),
    };

    let transport = ReqwestModelTransport::new()?;
    let health_check = OnnxModelHealthCheck;

    download_model(&transport, entry, request, &progress, &health_check).await
}

/// Builds the consent acknowledgment for a catalog entry and destination.
///
/// The app calls this when the user confirms the download dialog. The
/// resulting acknowledgment covers the exact reviewed metadata fingerprint,
/// content hash, and destination directory.
pub fn build_consent(
    entry: &ModelCatalogEntry,
    destination_dir: PathBuf,
) -> Result<ModelLicenseAcknowledgment, ModelDownloadError> {
    entry.validate()?;
    let review_fingerprint = entry.review_fingerprint()?;
    Ok(ModelLicenseAcknowledgment {
        catalog_id: entry.id.clone(),
        version: entry.version.clone(),
        blake3: entry.blake3,
        review_fingerprint,
        destination_dir,
    })
}
