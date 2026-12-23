//! ONNX provider — runs pre-trained ONNX models for image-to-image AI tasks.
//!
//! This provider establishes the pattern for ONNX-based inference. The actual
//! inference engine integration (tract) is planned as a follow-up change.
//! Currently, the provider supports configuration and health checks, and
//! returns a clear error when inference is requested.
//!
//! Planned engine: `tract` (pure Rust ONNX inference, MIT/Apache-2.0).
//! Alternative considered: `ort` (ONNX Runtime bindings, but 2.x is RC only).
//!
//! Users configure the model path in settings. Models are downloaded
//! separately (e.g. Real-ESRGAN from HuggingFace).

use std::path::PathBuf;
use std::time::Instant;

use async_trait::async_trait;
use lumenark_ai::{
    AiCapability, AiError, AiProvider, AiRequest, AiResponse, ProviderConfig, ProviderHealth,
};

/// Capabilities supported by this provider.
const CAPABILITIES: &[AiCapability] = &[AiCapability::Denoise, AiCapability::SuperResolution];

/// ONNX provider — loads and runs pre-trained ONNX models.
///
/// The model path is configured via [`ProviderConfig::model`].
/// Inference is not yet implemented; `run()` returns a clear error.
pub struct OnnxProvider {
    model_path: Option<PathBuf>,
}

impl OnnxProvider {
    /// Create a new ONNX provider without a configured model.
    pub fn new() -> Self {
        Self { model_path: None }
    }

    /// Create a new ONNX provider with a model path.
    pub fn with_model(path: PathBuf) -> Self {
        Self {
            model_path: Some(path),
        }
    }
}

impl Default for OnnxProvider {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl AiProvider for OnnxProvider {
    fn id(&self) -> &str {
        "onnx-local"
    }

    fn display_name(&self) -> &str {
        "ONNX (local)"
    }

    fn capabilities(&self) -> &[AiCapability] {
        CAPABILITIES
    }

    fn is_remote(&self) -> bool {
        false
    }

    fn configure(&mut self, config: &ProviderConfig) -> Result<(), AiError> {
        if let Some(model) = &config.model {
            self.model_path = Some(PathBuf::from(model));
        }
        Ok(())
    }

    async fn health_check(&self) -> Result<ProviderHealth, AiError> {
        let start = Instant::now();
        let Some(path) = &self.model_path else {
            return Ok(ProviderHealth {
                available: false,
                latency: Some(start.elapsed()),
                message: "No model configured. Set the model path in AI settings.".to_string(),
            });
        };

        if !path.exists() {
            return Ok(ProviderHealth {
                available: false,
                latency: Some(start.elapsed()),
                message: format!("Model file not found: {}", path.display()),
            });
        }

        Ok(ProviderHealth {
            available: true,
            latency: Some(start.elapsed()),
            message: format!(
                "Model found: {}. Inference engine integration pending.",
                path.display()
            ),
        })
    }

    async fn run(&self, request: AiRequest) -> Result<AiResponse, AiError> {
        if !CAPABILITIES.contains(&request.capability) {
            return Err(AiError::UnsupportedCapability(
                self.id().to_string(),
                request.capability,
            ));
        }

        if request.cancellation.is_cancelled() {
            return Err(AiError::Cancelled);
        }

        let Some(path) = &self.model_path else {
            return Err(AiError::NotConfigured(
                "No ONNX model configured. Set the model path in AI settings.".to_string(),
            ));
        };

        if !path.exists() {
            return Err(AiError::NotConfigured(format!(
                "Model file not found: {}",
                path.display()
            )));
        }

        // Inference engine integration (tract) is planned as a follow-up.
        // The provider structure, configuration, and health checks are in place.
        Err(AiError::Provider(format!(
            "ONNX inference is not yet implemented. Model '{}' was found, \
             but the inference engine (tract) integration is planned for a \
             future release. Track progress at \
             https://github.com/Apertune-Dev/Lumenark",
            path.display()
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio_util::sync::CancellationToken;

    #[test]
    fn test_provider_info() {
        let provider = OnnxProvider::new();
        assert_eq!(provider.id(), "onnx-local");
        assert_eq!(provider.display_name(), "ONNX (local)");
        assert!(!provider.is_remote());
        assert!(provider.capabilities().contains(&AiCapability::Denoise));
        assert!(
            provider
                .capabilities()
                .contains(&AiCapability::SuperResolution)
        );
        assert!(!provider.capabilities().contains(&AiCapability::AutoTagging));
    }

    #[test]
    fn test_configure() {
        let mut provider = OnnxProvider::new();
        let config = ProviderConfig {
            model: Some("/tmp/model.onnx".to_string()),
            ..ProviderConfig::default()
        };
        provider.configure(&config).unwrap();
        assert_eq!(provider.model_path, Some(PathBuf::from("/tmp/model.onnx")));
    }

    #[tokio::test]
    async fn test_health_check_no_model() {
        let provider = OnnxProvider::new();
        let health = provider.health_check().await.unwrap();
        assert!(!health.available);
        assert!(health.message.contains("No model configured"));
    }

    #[tokio::test]
    async fn test_health_check_missing_file() {
        let provider = OnnxProvider::with_model(PathBuf::from("/nonexistent/model.onnx"));
        let health = provider.health_check().await.unwrap();
        assert!(!health.available);
        assert!(health.message.contains("not found"));
    }

    #[tokio::test]
    async fn test_health_check_model_exists() {
        let dir = tempfile::tempdir().unwrap();
        let model_path = dir.path().join("model.onnx");
        std::fs::write(&model_path, b"fake onnx data").unwrap();

        let provider = OnnxProvider::with_model(model_path);
        let health = provider.health_check().await.unwrap();
        assert!(health.available);
        assert!(
            health
                .message
                .contains("Inference engine integration pending")
        );
    }

    #[tokio::test]
    async fn test_run_no_model() {
        let provider = OnnxProvider::new();
        let request = AiRequest {
            capability: AiCapability::Denoise,
            image: None,
            parameters: serde_json::Value::Null,
            cancellation: CancellationToken::new(),
        };
        let result = provider.run(request).await;
        assert!(matches!(result, Err(AiError::NotConfigured(_))));
    }

    #[tokio::test]
    async fn test_run_missing_file() {
        let provider = OnnxProvider::with_model(PathBuf::from("/nonexistent/model.onnx"));
        let request = AiRequest {
            capability: AiCapability::Denoise,
            image: None,
            parameters: serde_json::Value::Null,
            cancellation: CancellationToken::new(),
        };
        let result = provider.run(request).await;
        assert!(matches!(result, Err(AiError::NotConfigured(_))));
    }

    #[tokio::test]
    async fn test_run_not_yet_implemented() {
        let dir = tempfile::tempdir().unwrap();
        let model_path = dir.path().join("model.onnx");
        std::fs::write(&model_path, b"fake onnx data").unwrap();

        let provider = OnnxProvider::with_model(model_path);
        let request = AiRequest {
            capability: AiCapability::Denoise,
            image: None,
            parameters: serde_json::Value::Null,
            cancellation: CancellationToken::new(),
        };
        let result = provider.run(request).await;
        assert!(matches!(result, Err(AiError::Provider(_))));
        let err = result.unwrap_err();
        assert!(err.to_string().contains("not yet implemented"));
    }

    #[tokio::test]
    async fn test_run_unsupported_capability() {
        let provider = OnnxProvider::new();
        let request = AiRequest {
            capability: AiCapability::AutoTagging,
            image: None,
            parameters: serde_json::Value::Null,
            cancellation: CancellationToken::new(),
        };
        let result = provider.run(request).await;
        assert!(matches!(
            result,
            Err(AiError::UnsupportedCapability(_, AiCapability::AutoTagging))
        ));
    }

    #[tokio::test]
    async fn test_run_cancelled() {
        let provider = OnnxProvider::new();
        let token = CancellationToken::new();
        token.cancel();
        let request = AiRequest {
            capability: AiCapability::Denoise,
            image: None,
            parameters: serde_json::Value::Null,
            cancellation: token,
        };
        let result = provider.run(request).await;
        assert!(matches!(result, Err(AiError::Cancelled)));
    }
}
