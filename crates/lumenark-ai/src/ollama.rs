//! Ollama provider — local LLM/vision server over HTTP.
//!
//! Ollama runs on the user's machine (default `localhost:11434`) and serves
//! vision-language models like LLaVA. This provider supports text-based
//! capabilities: auto-tagging, culling assist, and natural language edit.
//!
//! Image-to-image capabilities (denoise, sharpen, super-resolution) are not
//! supported — those need ONNX or candle providers.
//!
//! Requires Ollama to be running: `ollama serve`
//! Models must be pulled separately: `ollama pull llava`

use std::time::{Duration, Instant};

use async_trait::async_trait;
use base64::Engine;
use serde::{Deserialize, Serialize};

use crate::{
    AiCapability, AiError, AiProvider, AiRequest, AiResponse, AiResult, ProviderConfig,
    ProviderHealth,
};

/// Default Ollama endpoint.
const DEFAULT_ENDPOINT: &str = "http://localhost:11434";
/// Default vision model.
const DEFAULT_MODEL: &str = "llava";
/// Default timeout for vision model inference.
const DEFAULT_TIMEOUT_SECS: u64 = 120;

/// Capabilities supported by the Ollama provider.
const OLLAMA_CAPABILITIES: &[AiCapability] = &[
    AiCapability::AutoTagging,
    AiCapability::CullingAssist,
    AiCapability::NaturalLanguageEdit,
];

/// Ollama provider — communicates with a local Ollama server.
pub struct OllamaProvider {
    endpoint: String,
    model: String,
    client: reqwest::Client,
}

impl OllamaProvider {
    /// Create a new Ollama provider with default settings.
    pub fn new() -> Self {
        Self {
            endpoint: DEFAULT_ENDPOINT.to_string(),
            model: DEFAULT_MODEL.to_string(),
            client: reqwest::Client::builder()
                .timeout(Duration::from_secs(DEFAULT_TIMEOUT_SECS))
                .build()
                .unwrap_or_default(),
        }
    }

    /// Create a new Ollama provider with a custom endpoint and model.
    pub fn with_config(endpoint: &str, model: &str) -> Self {
        Self {
            endpoint: endpoint.trim_end_matches('/').to_string(),
            model: model.to_string(),
            client: reqwest::Client::builder()
                .timeout(Duration::from_secs(DEFAULT_TIMEOUT_SECS))
                .build()
                .unwrap_or_default(),
        }
    }

    /// Build the prompt for a capability.
    fn prompt_for(capability: AiCapability, parameters: &serde_json::Value) -> String {
        match capability {
            AiCapability::AutoTagging => {
                "List 3-5 descriptive keywords for this photo, comma-separated. \
                 Only output the keywords, nothing else."
                    .to_string()
            }
            AiCapability::CullingAssist => {
                "Rate this photo from 1-5 for each of: sharpness/focus, exposure, \
                 and whether eyes are open (if people are present). \
                 Format: sharpness: N, exposure: N, eyes: N"
                    .to_string()
            }
            AiCapability::NaturalLanguageEdit => {
                let instruction = parameters
                    .get("instruction")
                    .and_then(|v| v.as_str())
                    .unwrap_or("Describe how to improve this photo.");
                format!(
                    "You are a photo editing assistant. The user wants: \"{instruction}\". \
                     Describe the specific adjustments needed (exposure, contrast, \
                     white balance, cropping, etc.) with approximate values."
                )
            }
            _ => String::new(),
        }
    }

    /// Parse the response text into an AiResult for the capability.
    fn parse_response(capability: AiCapability, text: &str) -> AiResult {
        match capability {
            AiCapability::AutoTagging => {
                let tags: Vec<String> = text
                    .split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect();
                AiResult::Tags(tags)
            }
            AiCapability::CullingAssist => {
                let scores = parse_culling_scores(text);
                AiResult::Scores(scores)
            }
            AiCapability::NaturalLanguageEdit => AiResult::Text(text.to_string()),
            _ => AiResult::Text(text.to_string()),
        }
    }
}

impl Default for OllamaProvider {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl AiProvider for OllamaProvider {
    fn id(&self) -> &str {
        "ollama-local"
    }

    fn display_name(&self) -> &str {
        "Ollama (local)"
    }

    fn capabilities(&self) -> &[AiCapability] {
        OLLAMA_CAPABILITIES
    }

    fn is_remote(&self) -> bool {
        // Ollama runs on localhost — data does not leave the machine.
        false
    }

    fn configure(&mut self, config: &ProviderConfig) -> Result<(), AiError> {
        if let Some(endpoint) = &config.endpoint {
            self.endpoint = endpoint.trim_end_matches('/').to_string();
        }
        if let Some(model) = &config.model {
            self.model = model.clone();
        }
        Ok(())
    }

    async fn health_check(&self) -> Result<ProviderHealth, AiError> {
        let start = Instant::now();
        let url = format!("{}/api/tags", self.endpoint);
        let response = self.client.get(&url).send().await.map_err(|e| {
            AiError::HealthCheck(format!(
                "Cannot reach Ollama at {}: {e}. Start it with `ollama serve`.",
                self.endpoint
            ))
        })?;

        let latency = start.elapsed();

        if !response.status().is_success() {
            return Ok(ProviderHealth {
                available: false,
                latency: Some(latency),
                message: format!("Ollama returned status {}", response.status()),
            });
        }

        let tags: OllamaTags = response
            .json()
            .await
            .map_err(|e| AiError::HealthCheck(format!("Invalid response from Ollama: {e}")))?;

        let model_names: Vec<String> = tags.models.iter().map(|m| m.name.clone()).collect();
        let model_found = model_names.iter().any(|n| n == &self.model);

        let message = if model_found {
            format!(
                "Connected. Model '{}' is available. {} models installed.",
                self.model,
                model_names.len()
            )
        } else {
            format!(
                "Connected, but model '{}' not found. Pull it with: \
                 `ollama pull {}`. Available: {}",
                self.model,
                self.model,
                model_names.join(", ")
            )
        };

        Ok(ProviderHealth {
            available: model_found,
            latency: Some(latency),
            message,
        })
    }

    async fn run(&self, request: AiRequest) -> Result<AiResponse, AiError> {
        if !OLLAMA_CAPABILITIES.contains(&request.capability) {
            return Err(AiError::UnsupportedCapability(
                self.id().to_string(),
                request.capability,
            ));
        }

        if request.cancellation.is_cancelled() {
            return Err(AiError::Cancelled);
        }

        let start = Instant::now();
        let prompt = Self::prompt_for(request.capability, &request.parameters);

        let mut body = OllamaGenerateRequest {
            model: self.model.clone(),
            prompt,
            images: None,
            stream: false,
        };

        if let Some(image) = &request.image {
            let encoded = base64::engine::general_purpose::STANDARD.encode(&image.png_bytes);
            body.images = Some(vec![encoded]);
        }

        let url = format!("{}/api/generate", self.endpoint);
        let response = self
            .client
            .post(&url)
            .json(&body)
            .send()
            .await
            .map_err(|e| {
                AiError::Provider(format!(
                    "Failed to reach Ollama at {}: {e}. Is `ollama serve` running?",
                    self.endpoint
                ))
            })?;

        if request.cancellation.is_cancelled() {
            return Err(AiError::Cancelled);
        }

        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            return Err(AiError::Provider(format!("Ollama error {status}: {text}")));
        }

        let result: OllamaGenerateResponse = response
            .json()
            .await
            .map_err(|e| AiError::Provider(format!("Invalid JSON from Ollama: {e}")))?;

        let ai_result = Self::parse_response(request.capability, &result.response);

        Ok(AiResponse {
            result: ai_result,
            provider_id: self.id().to_string(),
            duration: start.elapsed(),
            was_remote: false,
        })
    }
}

/// Parse culling scores from text like "sharpness: 4, exposure: 3, eyes: 5".
fn parse_culling_scores(text: &str) -> Vec<(String, f32)> {
    let mut scores = Vec::new();
    for part in text.split([',', '\n']) {
        let part = part.trim();
        if let Some((key, value)) = part.split_once(':') {
            let key = key.trim().to_string();
            if let Ok(score) = value.trim().parse::<f32>() {
                scores.push((key, score));
            }
        }
    }
    scores
}

// --- Ollama API types ---

#[derive(Serialize)]
struct OllamaGenerateRequest {
    model: String,
    prompt: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    images: Option<Vec<String>>,
    stream: bool,
}

#[derive(Deserialize)]
struct OllamaGenerateResponse {
    response: String,
    #[allow(dead_code)]
    done: bool,
}

#[derive(Deserialize)]
struct OllamaTags {
    models: Vec<OllamaModel>,
}

#[derive(Deserialize)]
struct OllamaModel {
    name: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_provider_info() {
        let provider = OllamaProvider::new();
        assert_eq!(provider.id(), "ollama-local");
        assert!(!provider.is_remote());
        assert!(provider.capabilities().contains(&AiCapability::AutoTagging));
        assert!(
            provider
                .capabilities()
                .contains(&AiCapability::CullingAssist)
        );
        assert!(
            provider
                .capabilities()
                .contains(&AiCapability::NaturalLanguageEdit)
        );
        assert!(!provider.capabilities().contains(&AiCapability::Denoise));
    }

    #[test]
    fn test_default_config() {
        let provider = OllamaProvider::new();
        assert_eq!(provider.endpoint, "http://localhost:11434");
        assert_eq!(provider.model, "llava");
    }

    #[test]
    fn test_custom_config() {
        let provider = OllamaProvider::with_config("http://192.168.1.10:11434/", "bakllava");
        assert_eq!(provider.endpoint, "http://192.168.1.10:11434");
        assert_eq!(provider.model, "bakllava");
    }

    #[test]
    fn test_configure() {
        let mut provider = OllamaProvider::new();
        let config = ProviderConfig {
            endpoint: Some("http://localhost:9999".to_string()),
            model: Some("llava-phi3".to_string()),
            ..ProviderConfig::default()
        };
        provider.configure(&config).unwrap();
        assert_eq!(provider.endpoint, "http://localhost:9999");
        assert_eq!(provider.model, "llava-phi3");
    }

    #[test]
    fn test_prompt_for_auto_tagging() {
        let prompt =
            OllamaProvider::prompt_for(AiCapability::AutoTagging, &serde_json::Value::Null);
        assert!(prompt.contains("keywords"));
    }

    #[test]
    fn test_prompt_for_natural_language_edit() {
        let params = serde_json::json!({"instruction": "make the sky more dramatic"});
        let prompt = OllamaProvider::prompt_for(AiCapability::NaturalLanguageEdit, &params);
        assert!(prompt.contains("make the sky more dramatic"));
    }

    #[test]
    fn test_parse_auto_tagging_response() {
        let result = OllamaProvider::parse_response(
            AiCapability::AutoTagging,
            "mountain, landscape, sunset, hiking",
        );
        match result {
            AiResult::Tags(tags) => {
                assert_eq!(tags.len(), 4);
                assert_eq!(tags[0], "mountain");
                assert_eq!(tags[3], "hiking");
            }
            _ => panic!("expected Tags"),
        }
    }

    #[test]
    fn test_parse_culling_scores() {
        let scores = parse_culling_scores("sharpness: 4, exposure: 3, eyes: 5");
        assert_eq!(scores.len(), 3);
        assert_eq!(scores[0], ("sharpness".to_string(), 4.0));
        assert_eq!(scores[1], ("exposure".to_string(), 3.0));
        assert_eq!(scores[2], ("eyes".to_string(), 5.0));
    }

    #[test]
    fn test_parse_culling_response() {
        let result = OllamaProvider::parse_response(
            AiCapability::CullingAssist,
            "sharpness: 4, exposure: 3, eyes: 5",
        );
        match result {
            AiResult::Scores(scores) => assert_eq!(scores.len(), 3),
            _ => panic!("expected Scores"),
        }
    }

    #[tokio::test]
    async fn test_health_check_connection_refused() {
        let provider = OllamaProvider::with_config("http://localhost:1", "llava");
        let result = provider.health_check().await;
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.to_string().contains("Cannot reach Ollama"));
    }

    #[tokio::test]
    async fn test_run_unsupported_capability() {
        let provider = OllamaProvider::new();
        let request = AiRequest {
            capability: AiCapability::Denoise,
            image: None,
            parameters: serde_json::Value::Null,
            cancellation: tokio_util::sync::CancellationToken::new(),
        };
        let result = provider.run(request).await;
        assert!(matches!(
            result,
            Err(AiError::UnsupportedCapability(_, AiCapability::Denoise))
        ));
    }

    #[tokio::test]
    async fn test_run_cancelled() {
        let provider = OllamaProvider::new();
        let token = tokio_util::sync::CancellationToken::new();
        token.cancel();
        let request = AiRequest {
            capability: AiCapability::AutoTagging,
            image: None,
            parameters: serde_json::Value::Null,
            cancellation: token,
        };
        let result = provider.run(request).await;
        assert!(matches!(result, Err(AiError::Cancelled)));
    }
}
