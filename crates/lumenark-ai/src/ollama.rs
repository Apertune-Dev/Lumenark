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

use std::sync::OnceLock;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use base64::Engine;
use serde::{Deserialize, Serialize};

use crate::address::{is_on_this_computer, origin};
use crate::{
    AiCapability, AiConfigError, AiError, AiOperationError, AiProvider, AiRequest, AiResponse,
    AiResult, ProviderConfig, ProviderHealth, ProviderHealthDisplay, keywords,
};

/// Default Ollama endpoint.
pub const DEFAULT_ENDPOINT: &str = "http://localhost:11434";
/// Default vision model.
pub const DEFAULT_MODEL: &str = "llava";
/// Default timeout for vision model inference.
const DEFAULT_TIMEOUT_SECS: u64 = 120;
/// Longest time for checking the connection.
const CHECK_TIMEOUT: Duration = Duration::from_secs(5);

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
    client: OnceLock<reqwest::Client>,
}

impl OllamaProvider {
    /// Create a new Ollama provider with default settings.
    pub fn new() -> Self {
        Self::with_config(DEFAULT_ENDPOINT, DEFAULT_MODEL)
    }

    /// Create a new Ollama provider with a custom endpoint and model. The endpoint can be without
    /// `http://`. The defaults replace empty ones.
    pub fn with_config(endpoint: &str, model: &str) -> Self {
        let or_default = |text: &str, default: &str| match text.trim() {
            "" => default.to_string(),
            text => text.to_string(),
        };
        let mut endpoint = or_default(endpoint, DEFAULT_ENDPOINT);
        if !endpoint.contains("://") {
            endpoint.insert_str(0, "http://");
        }
        Self {
            endpoint: endpoint.trim_end_matches('/').to_string(),
            model: or_default(model, DEFAULT_MODEL),
            client: OnceLock::new(),
        }
    }

    /// Host and port of the server, for messages.
    pub fn address(&self) -> &str {
        let address = self.endpoint.split_once("://");
        address.map_or(self.endpoint.as_str(), |(_, address)| address)
    }

    /// Created when it is needed, because the settings create a provider for each change.
    fn client(&self) -> &reqwest::Client {
        self.client.get_or_init(|| {
            // The user allowed this server, but not another one that it could redirect to.
            let mut client = reqwest::Client::builder()
                .timeout(Duration::from_secs(DEFAULT_TIMEOUT_SECS))
                // Only the certificates that come with the app, so reading those of the system is not needed.
                .tls_built_in_native_certs(false)
                .redirect(reqwest::redirect::Policy::none());
            if !self.is_remote() {
                // Photos must not leave this computer.
                client = client.no_proxy();
            }
            client.build().unwrap_or_default()
        })
    }

    /// Whether this is the installed model with this name. Ollama uses the tag `latest` for names
    /// without one.
    fn is_model(&self, installed: &str) -> bool {
        let has_tag = self
            .model
            .rsplit('/')
            .next()
            .is_some_and(|name| name.contains(':'));
        if has_tag {
            installed == self.model
        } else {
            installed.strip_suffix(":latest").unwrap_or(installed) == self.model
        }
    }

    /// Build the prompt for a capability.
    fn prompt_for(capability: AiCapability, parameters: &serde_json::Value) -> String {
        match capability {
            AiCapability::AutoTagging => keywords::PROMPT.to_string(),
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
            AiCapability::AutoTagging => AiResult::Tags(keywords::parse(text)),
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
        "Ollama"
    }

    fn capabilities(&self) -> &[AiCapability] {
        OLLAMA_CAPABILITIES
    }

    fn is_remote(&self) -> bool {
        !is_on_this_computer(&self.endpoint)
    }

    fn server(&self) -> Option<String> {
        origin(&self.endpoint)
    }

    fn configure(&mut self, config: &ProviderConfig) -> Result<(), AiError> {
        let endpoint = config.endpoint.as_deref().unwrap_or_default();
        let model = config.model.as_deref().unwrap_or_default();
        *self = Self::with_config(endpoint, model);
        match reqwest::Url::parse(&self.endpoint) {
            Ok(url) if matches!(url.scheme(), "http" | "https") => Ok(()),
            _ => Err(AiError::Configuration(AiConfigError::InvalidEndpoint(
                self.endpoint.clone(),
            ))),
        }
    }

    async fn health_check(&self) -> Result<ProviderHealth, AiError> {
        let start = Instant::now();
        let url = format!("{}/api/tags", self.endpoint);
        let request = self.client().get(&url).timeout(CHECK_TIMEOUT);
        let response = request.send().await.map_err(|_| {
            AiError::Operation(AiOperationError::OllamaHealthUnreachable {
                endpoint: self.endpoint.clone(),
            })
        })?;

        let latency = start.elapsed();

        if !response.status().is_success() {
            let display = ProviderHealthDisplay::OllamaStatus {
                status: response.status().to_string(),
            };
            let message = display.to_string();
            return Ok(ProviderHealth {
                available: false,
                latency: Some(latency),
                message,
                display: Some(display),
            });
        }

        let tags: OllamaTags = response.json().await.map_err(|e| {
            AiError::Operation(AiOperationError::OllamaHealthInvalidResponse {
                details: e.to_string(),
            })
        })?;

        let model_names: Vec<String> = tags.models.iter().map(|m| m.name.clone()).collect();
        let model_found = model_names.iter().any(|name| self.is_model(name));

        let display = if model_found {
            ProviderHealthDisplay::Ready {
                model: self.model.clone(),
            }
        } else {
            let installed = if model_names.is_empty() {
                None
            } else {
                Some(model_names.join(", "))
            };
            ProviderHealthDisplay::OllamaModelMissing {
                model: self.model.clone(),
                installed,
            }
        };
        let message = display.to_string();

        Ok(ProviderHealth {
            available: model_found,
            latency: Some(latency),
            message,
            display: Some(display),
        })
    }

    async fn run(&self, request: AiRequest) -> Result<AiResponse, AiError> {
        let cancellation = request.cancellation.clone();
        // Closes the connection, which also stops the model.
        let run = cancellation.run_until_cancelled(self.generate(request));
        run.await.unwrap_or(Err(AiError::Cancelled))
    }
}

impl OllamaProvider {
    async fn generate(&self, request: AiRequest) -> Result<AiResponse, AiError> {
        if !OLLAMA_CAPABILITIES.contains(&request.capability) {
            return Err(AiError::UnsupportedCapability(
                self.id().to_string(),
                request.capability,
            ));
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
            let encoded = base64::engine::general_purpose::STANDARD.encode(&image.bytes);
            body.images = Some(vec![encoded]);
        }

        let url = format!("{}/api/generate", self.endpoint);
        let response = self
            .client()
            .post(&url)
            .json(&body)
            .send()
            .await
            .map_err(|e| {
                AiError::Operation(AiOperationError::OllamaGenerateUnreachable {
                    endpoint: self.endpoint.clone(),
                    details: e.to_string(),
                })
            })?;

        if !response.status().is_success() {
            let status_code = response.status();
            let text = response.text().await.unwrap_or_default();
            let status = status_code.to_string();
            // It does not have the model.
            return Err(AiError::Operation(
                if status_code == reqwest::StatusCode::NOT_FOUND {
                    AiOperationError::OllamaModelMissing {
                        status,
                        details: text,
                    }
                } else {
                    AiOperationError::OllamaProviderStatus {
                        status,
                        details: text,
                    }
                },
            ));
        }

        let result: OllamaGenerateResponse = response.json().await.map_err(|e| {
            AiError::Operation(AiOperationError::OllamaInvalidJson {
                details: e.to_string(),
            })
        })?;

        let ai_result = Self::parse_response(request.capability, &result.response);

        Ok(AiResponse {
            result: ai_result,
            provider_id: self.id().to_string(),
            duration: start.elapsed(),
            was_remote: self.is_remote(),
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
    fn test_addresses() {
        for (endpoint, expected, is_remote) in [
            ("", "http://localhost:11434", false),
            (" localhost:11434/ ", "http://localhost:11434", false),
            ("127.0.0.1:80", "http://127.0.0.1:80", false),
            ("http://[::1]:11434", "http://[::1]:11434", false),
            ("studio:11434", "http://studio:11434", true),
            (
                "https://localhost.example.com",
                "https://localhost.example.com",
                true,
            ),
            (
                "http://localhost@example.com",
                "http://localhost@example.com",
                true,
            ),
        ] {
            let provider = OllamaProvider::with_config(endpoint, "");
            assert_eq!(provider.endpoint, expected);
            assert_eq!(provider.is_remote(), is_remote, "{endpoint}");
            assert_eq!(provider.model, "llava");
        }
        for endpoint in ["ftp://localhost", "http://", "a b"] {
            let config = ProviderConfig {
                endpoint: Some(endpoint.into()),
                ..ProviderConfig::default()
            };
            assert!(OllamaProvider::new().configure(&config).is_err());
        }
    }

    /// A server that answers one request with this JSON.
    fn serve(json: &'static str) -> String {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap().to_string();
        std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let _ = stream.read(&mut [0; 4096]).unwrap();
            let length = json.len();
            write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n{json}"
            )
            .unwrap();
        });
        address
    }

    #[tokio::test]
    async fn test_health_check_finds_models() {
        const MODELS: &str = r#"{"models":[{"name":"llava:latest"},{"name":"gemma3:4b"}]}"#;
        for (model, is_available) in [
            ("llava", true),
            ("llava:latest", true),
            ("gemma3:4b", true),
            ("gemma3", false),
            ("llava:7b", false),
        ] {
            let provider = OllamaProvider::with_config(&serve(MODELS), model);
            let health = provider.health_check().await.unwrap();
            assert_eq!(health.available, is_available, "{model}");
            assert!(is_available || health.message.contains("llava:latest, gemma3:4b"));
        }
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
