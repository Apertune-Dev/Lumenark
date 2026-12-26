//! Executable ONNX health checks for downloaded models.

use std::path::Path;

use async_trait::async_trait;
use lumenark_ai::{AiError, ModelCatalogEntry, ModelDownloadError};
use tokio_util::sync::CancellationToken;

use crate::ai::model_download::ModelHealthCheck;

pub(crate) struct OnnxModelHealthCheck;

#[async_trait]
impl ModelHealthCheck for OnnxModelHealthCheck {
    async fn check(
        &self,
        path: &Path,
        entry: &ModelCatalogEntry,
        cancellation: &CancellationToken,
    ) -> Result<String, ModelDownloadError> {
        let path = path.to_path_buf();
        let capability = entry.capability;
        let adapter = entry.adapter.clone();
        let native_cancellation = cancellation.clone();
        let task = tokio::task::spawn_blocking(move || {
            crate::ai::onnx::provider::check_onnx_model(
                &path,
                capability,
                &adapter,
                &native_cancellation,
            )
        });
        let outcome = tokio::select! {
            _ = cancellation.cancelled() => return Err(ModelDownloadError::Cancelled),
            outcome = task => outcome.map_err(|error| {
                ModelDownloadError::HealthCheck(format!("health check task failed: {error}"))
            })?,
        };
        outcome.map_err(|error| match error {
            AiError::Cancelled => ModelDownloadError::Cancelled,
            other => ModelDownloadError::HealthCheck(other.to_string()),
        })
    }
}
