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
mod model_catalog;
mod model_download;
mod ollama;
mod registry;
mod stub;

pub use api_key::ApiKeySource;
pub use hosted::{HostedKind, HostedProvider};
pub use linear::{
    ChannelOrder, ColorEncoding, ColorPrimaries, InferenceRuntime, LinearAiRequest,
    LinearAiResponse, LinearImageTile, ModelAdapter, TensorLayout,
};
pub use model_catalog::{CatalogEntry, catalog_entry, curated_catalog};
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

    /// Stable, language-neutral key for display messages at the app boundary.
    /// This is deliberately separate from [`Self::key`]: routing and serde
    /// keys retain their underscore spelling and are never translated.
    pub fn display_key(self) -> &'static str {
        match self {
            Self::Denoise => "denoise",
            Self::Sharpen => "sharpen",
            Self::SuperResolution => "super-resolution",
            Self::SubjectMasking => "subject-masking",
            Self::SkyMasking => "sky-masking",
            Self::BackgroundMasking => "background-masking",
            Self::AutoTagging => "auto-tagging",
            Self::CullingAssist => "culling-assist",
            Self::ContentAwareRemove => "content-aware-remove",
            Self::NaturalLanguageEdit => "natural-language-edit",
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

/// Presentation-neutral health text produced by a provider. `Raw` is used
/// when a provider only supplies an unstructured diagnostic; the app maps the
/// structured variants without matching their legacy English display text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProviderHealthDisplay {
    Ready {
        model: String,
    },
    ReachableButModelUnknown {
        provider: String,
        model: String,
    },
    ModelMissing {
        provider: String,
        model: String,
    },
    ModelCannotSeePhotos {
        model: String,
    },
    OllamaStatus {
        status: String,
    },
    OllamaModelMissing {
        model: String,
        /// `None` means that the server reported no installed models.
        installed: Option<String>,
    },
    Raw(String),
}

impl ProviderHealthDisplay {
    /// Stable key used by the app-owned health message.
    pub fn key(&self) -> &'static str {
        match self {
            Self::Ready { .. } => "ready",
            Self::ReachableButModelUnknown { .. } => "reachable-unknown",
            Self::ModelMissing { .. } => "model-missing",
            Self::ModelCannotSeePhotos { .. } => "model-cannot-see",
            Self::OllamaStatus { .. } => "ollama-status",
            Self::OllamaModelMissing { .. } => "ollama-missing",
            Self::Raw(_) => "raw",
        }
    }
}

impl std::fmt::Display for ProviderHealthDisplay {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Ready { model } => write!(f, "Ready to use the model {model}"),
            Self::ReachableButModelUnknown { provider, model } => write!(
                f,
                "{provider} can be reached, but does not say if it has {model}"
            ),
            Self::ModelMissing { provider, model } => {
                write!(f, "{provider} does not have the model {model}")
            }
            Self::ModelCannotSeePhotos { model } => {
                write!(f, "The model {model} cannot see photos")
            }
            Self::OllamaStatus { status } => write!(f, "Ollama returned status {status}"),
            Self::OllamaModelMissing { model, installed } => write!(
                f,
                "Ollama does not have the model {model}. Install it with: ollama pull {model}\nInstalled models: {}",
                installed.as_deref().unwrap_or("none")
            ),
            Self::Raw(details) => f.write_str(details),
        }
    }
}

/// Health status of a provider.
#[derive(Debug, Clone)]
pub struct ProviderHealth {
    /// Whether the provider is ready to serve requests.
    pub available: bool,
    /// Round-trip latency, if measured.
    pub latency: Option<Duration>,
    /// Legacy human-readable status message, retained for existing consumers.
    pub message: String,
    /// Neutral display data for app frontends. `None` means that only the
    /// legacy unstructured provider message is available.
    pub display: Option<ProviderHealthDisplay>,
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

/// App-owned configuration failures with stable identities. Raw diagnostics
/// from other providers remain in [`AiError::NotConfigured`] instead of being
/// inferred from their English text.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum AiConfigError {
    #[error("Enter the address first")]
    EnterAddress,
    #[error("This is not an address")]
    InvalidAddress,
    #[error("{0} is not an address")]
    InvalidEndpoint(String),
    #[error("Enter the name of a model that can see photos")]
    EnterModel,
    #[error("This is not the name of a model")]
    InvalidModel,
    #[error("Enter your API key first")]
    EnterApiKey,
    #[error(
        "The address must start with https://, because others could read the API key otherwise"
    )]
    InsecureApiKeyAddress,
    #[error("The API key contains invalid characters")]
    InvalidApiKeyCharacters,
    #[error("The provider {0} is not set up")]
    ProviderNotSetUp(String),
}

/// Keychain failures with stable identities and sanitized legacy display text.
/// `Other` is for a raw diagnostic whose origin is known but whose kind is not.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum AiKeychainError {
    #[error("The API key is not on this computer. Enter it again in the settings")]
    Missing,
    #[error("The keychain of this computer is locked or not available")]
    LockedOrUnavailable,
    #[error("The keychain of this computer does not work")]
    NotWorking,
    #[error("{0}")]
    Other(String),
}

/// Stable hosted/Ollama operation failures. App-owned wrappers are variants;
/// provider and operating-system payloads remain separate raw fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AiOperationError {
    Timeout {
        server: String,
    },
    Unreachable {
        server: String,
    },
    TooMuchData {
        server: String,
    },
    NoUsableAnswer {
        provider: String,
    },
    Declined {
        provider: String,
    },
    KeyRequired {
        provider: String,
    },
    KeyRejected {
        provider: String,
    },
    NoCredit {
        provider: String,
        detail: Option<String>,
    },
    NotAllowed {
        provider: String,
        detail: Option<String>,
    },
    ModelOrAddressWrong {
        provider: String,
        model: String,
        detail: Option<String>,
    },
    TooManyRequests {
        provider: String,
        detail: Option<String>,
    },
    Moved {
        provider: String,
    },
    ServerProblem {
        provider: String,
        status: String,
        detail: Option<String>,
    },
    RejectedPhoto {
        provider: String,
        status: String,
        detail: Option<String>,
    },
    OllamaHealthUnreachable {
        endpoint: String,
    },
    OllamaHealthInvalidResponse {
        details: String,
    },
    OllamaGenerateUnreachable {
        endpoint: String,
        details: String,
    },
    OllamaModelMissing {
        status: String,
        details: String,
    },
    OllamaProviderStatus {
        status: String,
        details: String,
    },
    OllamaInvalidJson {
        details: String,
    },
}

impl AiOperationError {
    /// Whether the same failure would affect other photos, preserved from the
    /// legacy Provider versus Unusable/HealthCheck variant split.
    pub fn affects_all(&self) -> bool {
        !matches!(
            self,
            Self::TooMuchData { .. }
                | Self::NoUsableAnswer { .. }
                | Self::Declined { .. }
                | Self::RejectedPhoto { .. }
                | Self::OllamaProviderStatus { .. }
                | Self::OllamaInvalidJson { .. }
        )
    }

    /// Stable key used by the app-owned operation-error message.
    pub fn key(&self) -> &'static str {
        match self {
            Self::Timeout { .. } => "timeout",
            Self::Unreachable { .. } => "unreachable",
            Self::TooMuchData { .. } => "too-much-data",
            Self::NoUsableAnswer { .. } => "no-usable-answer",
            Self::Declined { .. } => "declined",
            Self::KeyRequired { .. } => "key-required",
            Self::KeyRejected { .. } => "key-rejected",
            Self::NoCredit { .. } => "no-credit",
            Self::NotAllowed { .. } => "not-allowed",
            Self::ModelOrAddressWrong { .. } => "model-or-address-wrong",
            Self::TooManyRequests { .. } => "too-many-requests",
            Self::Moved { .. } => "moved",
            Self::ServerProblem { .. } => "server-problem",
            Self::RejectedPhoto { .. } => "rejected-photo",
            Self::OllamaHealthUnreachable { .. } => "ollama-health-unreachable",
            Self::OllamaHealthInvalidResponse { .. } => "ollama-health-invalid-response",
            Self::OllamaGenerateUnreachable { .. } => "ollama-generate-unreachable",
            Self::OllamaModelMissing { .. } => "ollama-model-missing",
            Self::OllamaProviderStatus { .. } => "ollama-provider-status",
            Self::OllamaInvalidJson { .. } => "ollama-invalid-json",
        }
    }
}

fn write_optional_detail(
    f: &mut std::fmt::Formatter<'_>,
    detail: &Option<String>,
) -> std::fmt::Result {
    if let Some(detail) = detail.as_deref().filter(|detail| !detail.is_empty()) {
        write!(f, ": {detail}")?;
    }
    Ok(())
}

impl std::fmt::Display for AiOperationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Timeout { server } => write!(f, "{server} did not answer in time"),
            Self::Unreachable { server } => write!(
                f,
                "{server} cannot be reached. Check the address and the internet connection"
            ),
            Self::TooMuchData { server } => write!(f, "{server} sent too much data"),
            Self::NoUsableAnswer { provider } => write!(f, "{provider} sent no usable answer"),
            Self::Declined { provider } => write!(f, "{provider} declined this photo"),
            Self::KeyRequired { provider } => {
                write!(f, "{provider} needs an API key. Enter it in the settings")
            }
            Self::KeyRejected { provider } => write!(
                f,
                "{provider} does not accept the API key. Check it in the settings"
            ),
            Self::NoCredit { provider, detail } => {
                write!(f, "Your account at {provider} has no credit")?;
                write_optional_detail(f, detail)
            }
            Self::NotAllowed { provider, detail } => {
                write!(f, "{provider} does not allow this with your API key")?;
                write_optional_detail(f, detail)
            }
            Self::ModelOrAddressWrong {
                provider,
                model,
                detail,
            } => {
                write!(
                    f,
                    "{provider} does not have the model {model}, or the address is wrong"
                )?;
                write_optional_detail(f, detail)
            }
            Self::TooManyRequests { provider, detail } => {
                write!(
                    f,
                    "{provider} got too many requests, or your credit is used up"
                )?;
                write_optional_detail(f, detail)
            }
            Self::Moved { provider } => {
                write!(
                    f,
                    "{provider} has moved. Enter its new address in the settings"
                )
            }
            Self::ServerProblem {
                provider,
                status,
                detail,
            } => {
                write!(f, "{provider} has a problem at the moment ({status})")?;
                write_optional_detail(f, detail)
            }
            Self::RejectedPhoto {
                provider,
                status,
                detail,
            } => {
                write!(f, "{provider} rejected the photo ({status})")?;
                write_optional_detail(f, detail)
            }
            Self::OllamaHealthUnreachable { endpoint } => write!(
                f,
                "Cannot reach Ollama at {endpoint}. Install it from ollama.com and start it"
            ),
            Self::OllamaHealthInvalidResponse { details } => {
                write!(f, "Invalid response from Ollama: {details}")
            }
            Self::OllamaGenerateUnreachable { endpoint, details } => write!(
                f,
                "Failed to reach Ollama at {endpoint}: {details}. Is `ollama serve` running?"
            ),
            Self::OllamaModelMissing { status, details }
            | Self::OllamaProviderStatus { status, details } => {
                write!(f, "Ollama error {status}: {details}")
            }
            Self::OllamaInvalidJson { details } => {
                write!(f, "Invalid JSON from Ollama: {details}")
            }
        }
    }
}

/// Errors from AI operations. The variants are neutral domain data; app
/// frontends map app-owned variants to display messages and retain string
/// payloads as raw provider or operating-system diagnostics.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum AiError {
    #[error("{0}")]
    NotConfigured(String),
    /// A stable app-owned configuration validation failure.
    #[error("{0}")]
    Configuration(AiConfigError),
    /// A stable keychain failure, kept separate from provider diagnostics.
    #[error("{0}")]
    Keychain(AiKeychainError),
    /// A stable hosted/Ollama operation failure with separate raw payloads.
    #[error("{0}")]
    Operation(AiOperationError),
    #[error("provider '{0}' does not support capability {1}")]
    UnsupportedCapability(String, AiCapability),
    /// The provider could not process this image.
    #[error("{0}")]
    Provider(String),
    /// A response contract required by the app was not present in the answer.
    /// This is a stable app-owned failure, not an English string to match.
    #[error("The answer has no keywords")]
    NoKeywords,
    /// The app supplied no image for an operation that requires one.
    #[error("There is no photo")]
    NoPhoto,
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
        match self {
            Self::Provider(_) | Self::NoKeywords | Self::NoPhoto => false,
            Self::Operation(error) => error.affects_all(),
            _ => true,
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capability_display_keys_preserve_routing_serde_and_display_contracts() {
        for (capability, routing, display, name) in [
            (AiCapability::Denoise, "denoise", "denoise", "Denoise"),
            (AiCapability::Sharpen, "sharpen", "sharpen", "Sharpen"),
            (
                AiCapability::SuperResolution,
                "super_resolution",
                "super-resolution",
                "Super Resolution",
            ),
            (
                AiCapability::SubjectMasking,
                "subject_masking",
                "subject-masking",
                "Subject Masking",
            ),
            (
                AiCapability::SkyMasking,
                "sky_masking",
                "sky-masking",
                "Sky Masking",
            ),
            (
                AiCapability::BackgroundMasking,
                "background_masking",
                "background-masking",
                "Background Masking",
            ),
            (
                AiCapability::AutoTagging,
                "auto_tagging",
                "auto-tagging",
                "Auto-Tagging",
            ),
            (
                AiCapability::CullingAssist,
                "culling_assist",
                "culling-assist",
                "Culling Assist",
            ),
            (
                AiCapability::ContentAwareRemove,
                "content_aware_remove",
                "content-aware-remove",
                "Content-Aware Remove",
            ),
            (
                AiCapability::NaturalLanguageEdit,
                "natural_language_edit",
                "natural-language-edit",
                "Natural Language Edit",
            ),
        ] {
            assert_eq!(capability.key(), routing);
            assert_eq!(capability.display_key(), display);
            assert_eq!(capability.name(), name);
            assert_eq!(capability.to_string(), name);
            assert_eq!(
                serde_json::to_value(capability).unwrap().as_str(),
                Some(routing)
            );
        }
    }

    #[test]
    fn stable_error_variants_keep_their_legacy_display_and_cancellation_kind() {
        assert_eq!(
            AiError::NoKeywords.to_string(),
            "The answer has no keywords"
        );
        assert_eq!(AiError::NoPhoto.to_string(), "There is no photo");
        assert_eq!(
            AiError::Configuration(AiConfigError::InvalidEndpoint("bad".into())).to_string(),
            "bad is not an address"
        );
        assert_eq!(
            AiError::Keychain(AiKeychainError::LockedOrUnavailable).to_string(),
            "The keychain of this computer is locked or not available"
        );
        assert!(!AiError::NoKeywords.affects_all());
        assert!(!AiError::NoPhoto.affects_all());
        assert!(AiError::Configuration(AiConfigError::EnterApiKey).affects_all());
        assert!(AiError::Keychain(AiKeychainError::Missing).affects_all());
    }
}
