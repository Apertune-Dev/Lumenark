//! Downloads of AI models for frontends.
//!
//! Frontends name a model of the compiled catalog and never pass an address or a hash themselves, so that nothing
//! else can be downloaded.

use std::path::PathBuf;

use lumenark_ai::{
    CatalogEntry, ModelCatalogEntry, ModelDownloadError, ModelDownloadProgress,
    ModelDownloadRequest, ModelLicenseAcknowledgment, curated_catalog,
};
use tokio_util::sync::CancellationToken;

use crate::ai::DownloadedModel;
use crate::ai::model_download::health::OnnxModelHealthCheck;
use crate::ai::model_download::transport::ReqwestModelTransport;
use crate::ai::model_download::{ModelDownloadTransport, ModelHealthCheck, download_model};

/// The reviewed catalog, also with models that are not offered yet.
pub fn available_models() -> Vec<CatalogEntry> {
    curated_catalog()
}

/// Stops a download. Create it before the download, and keep a copy for the button.
#[derive(Clone, Default)]
pub struct ModelDownloadHandle {
    cancellation: CancellationToken,
}

impl ModelDownloadHandle {
    /// The download stops at its next step, and removes its temporary files.
    pub fn cancel(&self) {
        self.cancellation.cancel();
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancellation.is_cancelled()
    }
}

/// What the user agrees to when they confirm the download of a model to a folder.
///
/// Only call this when they do. It fails for models that are not offered.
pub fn build_consent(
    catalog_id: &str,
    destination_dir: PathBuf,
) -> Result<ModelLicenseAcknowledgment, ModelDownloadError> {
    consent_for(
        &offered(&curated_catalog(), catalog_id)?.clone(),
        destination_dir,
    )
}

/// Download the model of `consent` to its folder, and check that it works.
///
/// `progress` is called on the thread of the download.
pub async fn download_offered_model(
    handle: &ModelDownloadHandle,
    consent: ModelLicenseAcknowledgment,
    progress: impl Fn(ModelDownloadProgress) + Send + Sync + 'static,
) -> Result<DownloadedModel, ModelDownloadError> {
    let transport = ReqwestModelTransport::new()?;
    download_from(
        &curated_catalog(),
        &transport,
        &OnnxModelHealthCheck,
        handle,
        consent,
        &progress,
    )
    .await
}

pub(crate) fn consent_for(
    entry: &ModelCatalogEntry,
    destination_dir: PathBuf,
) -> Result<ModelLicenseAcknowledgment, ModelDownloadError> {
    entry.validate()?;
    Ok(ModelLicenseAcknowledgment {
        catalog_id: entry.id.clone(),
        version: entry.version.clone(),
        blake3: entry.blake3,
        review_fingerprint: entry.review_fingerprint()?,
        destination_dir,
    })
}

pub(crate) async fn download_from<T: ModelDownloadTransport>(
    catalog: &[CatalogEntry],
    transport: &T,
    health_check: &dyn ModelHealthCheck,
    handle: &ModelDownloadHandle,
    consent: ModelLicenseAcknowledgment,
    progress: &(dyn Fn(ModelDownloadProgress) + Send + Sync),
) -> Result<DownloadedModel, ModelDownloadError> {
    let entry = offered(catalog, &consent.catalog_id)?;
    let review_fingerprint = consent.review_fingerprint;
    let request = ModelDownloadRequest {
        destination_dir: consent.destination_dir.clone(),
        consent,
        cancellation: handle.cancellation.clone(),
    };
    let result = download_model(transport, entry, request, progress, health_check).await?;
    Ok(DownloadedModel {
        catalog_id: entry.id.clone(),
        version: entry.version.clone(),
        path: result.path,
        blake3: result.blake3,
        review_fingerprint,
    })
}

fn offered<'a>(
    catalog: &'a [CatalogEntry],
    id: &str,
) -> Result<&'a ModelCatalogEntry, ModelDownloadError> {
    let found = catalog.iter().find(|model| model.entry.id == id);
    match found {
        Some(model) if model.enabled => Ok(&model.entry),
        _ => Err(ModelDownloadError::InvalidRequest(
            "this model is not offered for download".to_string(),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn models_that_are_not_offered_get_no_consent() {
        let folder = std::env::temp_dir();
        for id in ["real-plksr-x2", "unknown"] {
            let result = build_consent(id, folder.clone());
            assert!(
                matches!(result, Err(ModelDownloadError::InvalidRequest(_))),
                "{id}"
            );
        }
    }
}
