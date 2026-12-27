//! Pluggable AI provider system for Lumenark.
//!
//! All AI features route through the [`AiProvider`] trait. Providers can be
//! local (candle, ONNX, Ollama) or hosted (Mistral, Claude, OpenAI-compatible).
//! The user assigns a provider to each capability independently.
//!
//! See `docs/ai-integration.md` for the full design document and
//! `openspec/specs/ai-integration/spec.md` for the requirements.

mod address;
mod api_key;
mod hosted;
mod keywords;
mod linear;
mod model_download;
mod ollama;
mod registry;
mod stub;

pub use api_key::{ApiKey, ApiKeySource};
pub use hosted::{HostedKind, HostedProvider};
pub use linear::{
    ChannelOrder, ColorEncoding, ColorPrimaries, InferenceRuntime, LinearAiRequest,
    LinearAiResponse, LinearImageTile, ModelAdapter, TensorLayout,
};
pub use model_download::{
    MAX_MODEL_BYTES, MAX_MODEL_REDIRECTS, ModelCatalogEntry, ModelDownloadError,
    ModelDownloadProgress, ModelDownloadRequest, ModelDownloadResult, ModelDownloadState,
    ModelIoOperation, ModelLicenseAcknowledgment, model_url_origin, validate_https_model_url,
    validate_initial_model_url, validate_redirect_model_url,
};
pub use ollama::{DEFAULT_ENDPOINT, DEFAULT_MODEL, OllamaProvider};
pub use registry::ProviderRegistry;
pub use stub::StubProvider;

use std::collections::HashMap;
use std::time::Duration;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use tokio_util::sync::CancellationToken;

/// What an AI provider can do. Each capability can be routed to a different
/// provider in settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AiCapability {
    /// AI-based noise reduction.
    Denoise,
    /// AI-based detail enhancement / deblurring.
    Sharpen,
    /// AI upscaling.
    SuperResolution,
    /// AI subject detection for masks.
    SubjectMasking,
    /// AI sky detection for masks.
    SkyMasking,
    /// AI background detection for masks.
    BackgroundMasking,
    /// AI keyword suggestions from image content.
    AutoTagging,
    /// AI detection of closed eyes, soft focus, missed flash.
    CullingAssist,
    /// Generative object removal / heal.
    ContentAwareRemove,
    /// Text-instruction-driven edit graph modifications.
    NaturalLanguageEdit,
}

impl AiCapability {
    /// All capabilities, for iteration in settings UI.
    pub const ALL: [Self; 10] = [
        Self::Denoise,
        Self::Sharpen,
        Self::SuperResolution,
        Self::SubjectMasking,
        Self::SkyMasking,
        Self::BackgroundMasking,
        Self::AutoTagging,
        Self::CullingAssist,
        Self::ContentAwareRemove,
        Self::NaturalLanguageEdit,
    ];

    /// Human-readable name shown in settings.
    pub fn name(self) -> &'static str {
        match self {
            Self::Denoise => "Denoise",
            Self::Sharpen => "Sharpen",
            Self::SuperResolution => "Super Resolution",
            Self::SubjectMasking => "Subject Masking",
            Self::SkyMasking => "Sky Masking",
            Self::BackgroundMasking => "Background Masking",
            Self::AutoTagging => "Auto-Tagging",
            Self::CullingAssist => "Culling Assist",
            Self::ContentAwareRemove => "Content-Aware Remove",
            Self::NaturalLanguageEdit => "Natural Language Edit",
        }
    }

    /// Name in the routing table of the settings. The same as when serialized.
    pub fn key(self) -> &'static str {
        match self {
            Self::Denoise => "denoise",
            Self::Sharpen => "sharpen",
            Self::SuperResolution => "super_resolution",
            Self::SubjectMasking => "subject_masking",
            Self::SkyMasking => "sky_masking",
            Self::BackgroundMasking => "background_masking",
            Self::AutoTagging => "auto_tagging",
            Self::CullingAssist => "culling_assist",
            Self::ContentAwareRemove => "content_aware_remove",
            Self::NaturalLanguageEdit => "natural_language_edit",
        }
    }

    /// Whether this capability sends image data to the provider.
    pub fn sends_image(self) -> bool {
        !matches!(self, Self::NaturalLanguageEdit)
    }
}

impl std::fmt::Display for AiCapability {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name())
    }
}

/// Image data sent to a provider, at preview or full resolution.
#[derive(Debug, Clone)]
pub struct ImagePayload {
    /// An image file without metadata.
    pub bytes: Vec<u8>,
    /// Kind of the file, like `image/jpeg`.
    pub media_type: &'static str,
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
}

/// The result of an AI operation.
#[derive(Debug, Clone)]
pub enum AiResult {
    /// A processed image, PNG-encoded.
    Image(Vec<u8>),
    /// A grayscale mask, PNG-encoded.
    Mask(Vec<u8>),
    /// Keyword suggestions.
    Tags(Vec<String>),
    /// Culling scores: (image_id, score) pairs.
    Scores(Vec<(String, f32)>),
    /// Natural language text response.
    Text(String),
    /// Edit graph modifications as JSON.
    EditOps(serde_json::Value),
}

/// A request to an AI provider.
pub struct AiRequest {
    /// What to do.
    pub capability: AiCapability,
    /// Image data, if the capability needs it.
    pub image: Option<ImagePayload>,
    /// Capability-specific parameters as JSON.
    pub parameters: serde_json::Value,
    /// Token to cancel the operation.
    pub cancellation: CancellationToken,
}

/// The response from an AI provider.
#[derive(Debug)]
pub struct AiResponse {
    /// The result of the operation.
    pub result: AiResult,
    /// Which provider produced this result.
    pub provider_id: String,
    /// How long the operation took.
    pub duration: Duration,
    /// Whether image data left the machine.
    pub was_remote: bool,
}

/// Health status of a provider.
#[derive(Debug, Clone)]
pub struct ProviderHealth {
    /// Whether the provider is ready to serve requests.
    pub available: bool,
    /// Round-trip latency, if measured.
    pub latency: Option<Duration>,
    /// Human-readable status message.
    pub message: String,
}

/// Configuration for a provider. API keys are NOT stored here — they go in
/// the OS keychain (ADR-054).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProviderConfig {
    /// Base URL for hosted providers, e.g. "https://api.mistral.ai/v1".
    pub endpoint: Option<String>,
    /// Model name or path, e.g. "pixtral-12b" or "~/.models/denoise.onnx".
    pub model: Option<String>,
    /// Where the API key is, e.g. "keychain:mistral-cloud https://api.mistral.ai". Never the key.
    pub api_key_ref: Option<String>,
    /// Additional provider-specific settings.
    pub extra: HashMap<String, serde_json::Value>,
}

/// Errors from AI operations.
#[derive(Debug, thiserror::Error)]
pub enum AiError {
    #[error("{0}")]
    NotConfigured(String),
    #[error("provider '{0}' does not support capability {1}")]
    UnsupportedCapability(String, AiCapability),
    /// The provider could not process this image.
    #[error("{0}")]
    Provider(String),
    /// The provider cannot process any image now, for example because the key is wrong.
    #[error("{0}")]
    Unusable(String),
    #[error("operation cancelled")]
    Cancelled,
    #[error("{0}")]
    HealthCheck(String),
    #[error("no provider assigned for capability {0}")]
    NoProvider(AiCapability),
}

impl AiError {
    /// Whether the same would happen with other images.
    pub fn affects_all(&self) -> bool {
        !matches!(self, Self::Provider(_))
    }
}

/// A pluggable AI provider. All AI features route through this trait.
///
/// Implementations can be local (candle, ONNX, Ollama) or hosted
/// (Mistral, Claude, OpenAI-compatible). The user assigns providers to
/// capabilities independently in settings.
#[async_trait]
pub trait AiProvider: Send + Sync {
    /// Unique identifier, e.g. "candle-local", "mistral-cloud", "ollama-llava".
    fn id(&self) -> &str;

    /// Human-readable name shown in settings UI.
    fn display_name(&self) -> &str;

    /// What this provider can do.
    fn capabilities(&self) -> &[AiCapability];

    /// Whether this provider sends data off-machine.
    fn is_remote(&self) -> bool;

    /// The server that images are sent to, like `https://api.mistral.ai`. `None` without one.
    fn server(&self) -> Option<String> {
        None
    }

    /// Configure from user settings (endpoints, model paths, etc.).
    /// API keys are retrieved from the OS keychain separately.
    fn configure(&mut self, config: &ProviderConfig) -> Result<(), AiError>;

    /// Check if the provider is ready to serve requests.
    async fn health_check(&self) -> Result<ProviderHealth, AiError>;

    /// Execute an AI operation.
    async fn run(&self, request: AiRequest) -> Result<AiResponse, AiError>;

    /// Execute an image operation on canonical linear samples.
    ///
    /// Providers that only support encoded payloads can keep the default
    /// error. Image-inference providers override this without changing the
    /// existing PNG-based request used by vision-language models.
    async fn run_linear(&self, request: LinearAiRequest) -> Result<LinearAiResponse, AiError> {
        let _ = request;
        Err(AiError::Provider(format!(
            "provider '{}' does not support linear image requests",
            self.id()
        )))
    }
}
