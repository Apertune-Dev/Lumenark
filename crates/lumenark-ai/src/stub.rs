//! A no-op AI provider for testing the routing and settings without real models.
//!
//! The stub provider declares capabilities but returns empty results.
//! It is useful for:
//! - Testing the provider registry and routing table
//! - CI tests that need a provider but cannot download models
//! - Demonstrating the provider interface to implementors

use std::time::{Duration, Instant};

use async_trait::async_trait;

use crate::{
    AiCapability, AiError, AiProvider, AiRequest, AiResponse, AiResult, ProviderConfig,
    ProviderHealth,
};

/// A no-op provider that returns empty results for all operations.
pub struct StubProvider {
    id: String,
    display_name: String,
    capabilities: Vec<AiCapability>,
    remote: bool,
}

impl StubProvider {
    /// Create a stub provider with the given ID and capabilities.
    pub fn new(id: &str, capabilities: &[AiCapability]) -> Self {
        Self {
            id: id.to_string(),
            display_name: format!("Stub ({id})"),
            capabilities: capabilities.to_vec(),
            remote: false,
        }
    }

    /// Create a stub provider that simulates a remote (hosted) provider.
    pub fn new_remote(id: &str, capabilities: &[AiCapability]) -> Self {
        Self {
            id: id.to_string(),
            display_name: format!("Stub Cloud ({id})"),
            capabilities: capabilities.to_vec(),
            remote: true,
        }
    }
}

#[async_trait]
impl AiProvider for StubProvider {
    fn id(&self) -> &str {
        &self.id
    }

    fn display_name(&self) -> &str {
        &self.display_name
    }

    fn capabilities(&self) -> &[AiCapability] {
        &self.capabilities
    }

    fn is_remote(&self) -> bool {
        self.remote
    }

    fn configure(&mut self, _config: &ProviderConfig) -> Result<(), AiError> {
        Ok(())
    }

    async fn health_check(&self) -> Result<ProviderHealth, AiError> {
        Ok(ProviderHealth {
            available: true,
            latency: Some(Duration::from_millis(1)),
            message: "Stub provider is always available".to_string(),
            display: None,
        })
    }

    async fn run(&self, request: AiRequest) -> Result<AiResponse, AiError> {
        if !self.capabilities.contains(&request.capability) {
            return Err(AiError::UnsupportedCapability(
                self.id.clone(),
                request.capability,
            ));
        }
        let start = Instant::now();

        // Return an empty result appropriate for the capability.
        let result = match request.capability {
            AiCapability::Denoise
            | AiCapability::Sharpen
            | AiCapability::SuperResolution
            | AiCapability::ContentAwareRemove => {
                // Return the input image unchanged, or empty if no input.
                match request.image {
                    Some(img) => AiResult::Image(img.bytes),
                    None => AiResult::Image(Vec::new()),
                }
            }
            AiCapability::SubjectMasking
            | AiCapability::SkyMasking
            | AiCapability::BackgroundMasking => AiResult::Mask(Vec::new()),
            AiCapability::AutoTagging => AiResult::Tags(vec!["stub".to_string()]),
            AiCapability::CullingAssist => AiResult::Scores(Vec::new()),
            AiCapability::NaturalLanguageEdit => AiResult::Text("Stub response".to_string()),
        };

        Ok(AiResponse {
            result,
            provider_id: self.id.clone(),
            duration: start.elapsed(),
            was_remote: self.remote,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio_util::sync::CancellationToken;

    #[tokio::test]
    async fn test_stub_provider_info() {
        let provider = StubProvider::new("test", &[AiCapability::Denoise]);
        assert_eq!(provider.id(), "test");
        assert!(!provider.is_remote());
        assert_eq!(provider.capabilities(), &[AiCapability::Denoise]);
    }

    #[tokio::test]
    async fn test_stub_provider_remote() {
        let provider = StubProvider::new_remote("cloud", &[AiCapability::AutoTagging]);
        assert!(provider.is_remote());
    }

    #[tokio::test]
    async fn test_stub_health_check() {
        let provider = StubProvider::new("test", &[]);
        let health = provider.health_check().await.unwrap();
        assert!(health.available);
    }

    #[tokio::test]
    async fn test_stub_run_denoise() {
        let provider = StubProvider::new("test", &[AiCapability::Denoise]);
        let request = AiRequest {
            capability: AiCapability::Denoise,
            image: Some(crate::ImagePayload {
                bytes: vec![1, 2, 3],
                media_type: "image/png",
                width: 1,
                height: 1,
            }),
            parameters: serde_json::Value::Null,
            cancellation: CancellationToken::new(),
        };
        let response = provider.run(request).await.unwrap();
        assert_eq!(response.provider_id, "test");
        assert!(!response.was_remote);
        match response.result {
            AiResult::Image(bytes) => assert_eq!(bytes, vec![1, 2, 3]),
            _ => panic!("expected Image result"),
        }
    }

    #[tokio::test]
    async fn test_stub_run_unsupported() {
        let provider = StubProvider::new("test", &[AiCapability::Denoise]);
        let request = AiRequest {
            capability: AiCapability::Sharpen,
            image: None,
            parameters: serde_json::Value::Null,
            cancellation: CancellationToken::new(),
        };
        let result = provider.run(request).await;
        assert!(matches!(
            result,
            Err(AiError::UnsupportedCapability(_, AiCapability::Sharpen))
        ));
    }

    #[tokio::test]
    async fn test_stub_run_auto_tagging() {
        let provider = StubProvider::new("test", &[AiCapability::AutoTagging]);
        let request = AiRequest {
            capability: AiCapability::AutoTagging,
            image: None,
            parameters: serde_json::Value::Null,
            cancellation: CancellationToken::new(),
        };
        let response = provider.run(request).await.unwrap();
        match response.result {
            AiResult::Tags(tags) => assert_eq!(tags, vec!["stub".to_string()]),
            _ => panic!("expected Tags result"),
        }
    }
}
