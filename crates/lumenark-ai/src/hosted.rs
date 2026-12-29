//! AI providers on the internet that users have an account for: Mistral AI, Anthropic Claude, and
//! every server with the interface of OpenAI.
//!
//! They see reduced photos, and only if the user chose them, entered a key, and allowed sending
//! photos there (ADR-054). The key is only sent to the address that it was entered for.

use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use async_trait::async_trait;
use base64::Engine;
use lumenark_core::ApiKey;
use reqwest::StatusCode;
use reqwest::header::{HeaderValue, RETRY_AFTER};
use serde_json::{Value, json};
use tokio_util::sync::CancellationToken;

use crate::address::{is_on_this_computer, origin};
use crate::{
    AiCapability, AiConfigError, AiError, AiOperationError, AiProvider, AiRequest, AiResponse,
    AiResult, ApiKeySource, ImagePayload, ProviderConfig, ProviderHealth, ProviderHealthDisplay,
    keywords,
};

const TIMEOUT: Duration = Duration::from_secs(120);
/// Longest time for checking the connection.
const CHECK_TIMEOUT: Duration = Duration::from_secs(15);
/// How often a request is sent if the provider is busy.
const ATTEMPTS: u32 = 4;
/// Before the second attempt. Doubles for each one after it.
const FIRST_DELAY: Duration = Duration::from_secs(2);
/// If a provider asks to wait longer, the user should know.
const LONGEST_DELAY: Duration = Duration::from_secs(60);
/// Answers and lists of models are much smaller.
const MAX_ANSWER_BYTES: usize = 8 * 1024 * 1024;

/// The version of the interface of Anthropic that this file was written for.
const ANTHROPIC_VERSION: &str = "2026-10-21";
/// Lets another model of Anthropic answer if one declines a harmless photo by mistake.
const ANTHROPIC_FALLBACK: &str = "server-side-fallback-2026-07-01";
/// Models that can do so.
const WITH_FALLBACK: [&str; 7] = [
    "claude-fable-5-1",
    "claude-fable-5-2",
    "claude-opus-5",
    "claude-opus-5-5",
    "claude-opus-5-6",
    "claude-sonnet-5-5",
    "claude-sonnet-5-6",
];

/// The kinds of hosted providers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostedKind {
    Mistral,
    Anthropic,
    /// OpenAI, and others that use the same interface.
    OpenAiCompatible,
}

impl HostedKind {
    pub const ALL: [Self; 3] = [Self::Mistral, Self::Anthropic, Self::OpenAiCompatible];

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.id() == id)
    }

    /// Name in the settings file.
    pub fn id(self) -> &'static str {
        match self {
            Self::Mistral => "mistral-cloud",
            Self::Anthropic => "claude-cloud",
            Self::OpenAiCompatible => "openai-compatible",
        }
    }

    /// Name for users.
    pub fn name(self) -> &'static str {
        match self {
            Self::Mistral => "Mistral AI",
            Self::Anthropic => "Anthropic Claude",
            Self::OpenAiCompatible => "another server (OpenAI-compatible)",
        }
    }

    /// Used if the user did not enter an address.
    pub fn default_endpoint(self) -> Option<&'static str> {
        match self {
            Self::Mistral => Some("https://api.mistral.ai/v1"),
            Self::Anthropic => Some("https://api.anthropic.com/v1"),
            Self::OpenAiCompatible => None,
        }
    }

    /// Used if the user did not enter a model.
    pub fn default_model(self) -> Option<&'static str> {
        match self {
            Self::Mistral => Some("mistral-small-latest"),
            Self::Anthropic => Some("claude-opus-5-6"),
            Self::OpenAiCompatible => None,
        }
    }

    /// Whether it never works without a key. Servers in the own network often do.
    pub fn needs_key(self) -> bool {
        self != Self::OpenAiCompatible
    }
}

/// A hosted provider with the settings of the user.
pub struct HostedProvider {
    kind: HostedKind,
    /// For users: the host, if the kind does not say who it is.
    name: String,
    endpoint: String,
    model: String,
    /// See [`ProviderConfig::api_key_ref`].
    key_reference: Option<String>,
    keys: Arc<dyn ApiKeySource>,
    first_delay: Duration,
    client: OnceLock<reqwest::Client>,
}

impl HostedProvider {
    /// Fails if something is missing or wrong in the settings. The key is not read yet.
    pub fn new(
        kind: HostedKind,
        config: &ProviderConfig,
        keys: Arc<dyn ApiKeySource>,
    ) -> Result<Self, AiError> {
        let mut provider = Self {
            kind,
            name: kind.name().to_string(),
            endpoint: String::new(),
            model: String::new(),
            key_reference: None,
            keys,
            first_delay: FIRST_DELAY,
            client: OnceLock::new(),
        };
        provider.configure(config)?;
        Ok(provider)
    }

    /// The server that photos are sent to, like `https://api.mistral.ai`. `None` if `config` has
    /// no usable address.
    pub fn server(kind: HostedKind, config: &ProviderConfig) -> Option<String> {
        endpoint(kind, config).ok().as_deref().and_then(origin)
    }

    /// Name for the key in the keychain. It contains the server, so that a changed address never
    /// gets a key that the user entered for another one.
    pub fn key_name(kind: HostedKind, config: &ProviderConfig) -> Option<String> {
        Self::server(kind, config).map(|server| format!("{} {server}", kind.id()))
    }

    /// The reference in `config`, if the key was entered for the server that `config` contains.
    pub fn key_reference(kind: HostedKind, config: &ProviderConfig) -> Option<&str> {
        let reference = config.api_key_ref.as_deref()?;
        let (_, name) = reference.split_once(':')?;
        (Some(name) == Self::key_name(kind, config).as_deref()).then_some(reference)
    }

    fn client(&self) -> &reqwest::Client {
        self.client.get_or_init(|| {
            // The user allowed this server, and the key is for it. Others must get neither.
            let mut client = reqwest::Client::builder()
                .timeout(TIMEOUT)
                // Only the certificates that come with the app, so reading those of the system is not needed.
                .tls_built_in_native_certs(false)
                .redirect(reqwest::redirect::Policy::none());
            if !self.is_remote() {
                client = client.no_proxy();
            }
            client.build().unwrap_or_default()
        })
    }

    /// The key, if there is one.
    async fn key(&self) -> Result<Option<ApiKey>, AiError> {
        let Some(reference) = self.key_reference.clone() else {
            return Ok(None);
        };
        let keys = Arc::clone(&self.keys);
        // The system can ask the user for a password.
        tokio::task::spawn_blocking(move || keys.api_key_detailed(&reference))
            .await
            .map_err(|e| AiError::Unusable(e.to_string()))?
            .map(Some)
    }

    fn with_key(
        &self,
        request: reqwest::RequestBuilder,
        key: Option<&ApiKey>,
    ) -> Result<reqwest::RequestBuilder, AiError> {
        let is_anthropic = self.kind == HostedKind::Anthropic;
        let request = if is_anthropic {
            request.header("anthropic-version", ANTHROPIC_VERSION)
        } else {
            request
        };
        let Some(key) = key else {
            return Ok(request);
        };
        let (name, value) = if is_anthropic {
            ("x-api-key", key.expose().to_string())
        } else {
            ("authorization", format!("Bearer {}", key.expose()))
        };
        let mut value = HeaderValue::from_str(&value)
            .map_err(|_| AiError::Configuration(AiConfigError::InvalidApiKeyCharacters))?;
        // Not shown when a request is logged.
        value.set_sensitive(true);
        Ok(request.header(name, value))
    }

    /// The path and content of a request for keywords.
    fn question(&self, image: &ImagePayload) -> (&'static str, Value) {
        let data = base64::engine::general_purpose::STANDARD.encode(&image.bytes);
        let media_type = image.media_type;
        let text = json!({"type": "text", "text": keywords::PROMPT});
        if self.kind != HostedKind::Anthropic {
            let url = format!("data:{media_type};base64,{data}");
            let image = json!({"type": "image_url", "image_url": {"url": url}});
            let message = json!({"role": "user", "content": [text, image]});
            let body = json!({"model": self.model, "messages": [message]});
            return ("chat/completions", body);
        }
        let source = json!({"type": "base64", "media_type": media_type, "data": data});
        let image = json!({"type": "image", "source": source});
        let mut body = json!({
            "model": self.model,
            // Also limits what the model thinks before it answers.
            "max_tokens": 16000,
            "messages": [{"role": "user", "content": [image, text]}],
        });
        // Models before these do not know it.
        if !["claude-haiku-4", "claude-sonnet-4-5", "claude-3"]
            .iter()
            .any(|old| self.model.starts_with(old))
        {
            body["output_config"] = json!({"effort": "low"});
        }
        if self.has_fallback() {
            body["fallbacks"] = json!("default");
        }
        ("messages", body)
    }

    /// Other servers with the interface of Anthropic may not know it.
    fn has_fallback(&self) -> bool {
        self.kind == HostedKind::Anthropic
            && Some(self.endpoint.as_str()) == self.kind.default_endpoint()
            && WITH_FALLBACK.contains(&self.model.as_str())
    }

    /// Send a photo, and again if the provider is busy.
    async fn ask(
        &self,
        image: &ImagePayload,
        cancellation: &CancellationToken,
    ) -> Result<Value, AiError> {
        let key = self.key().await?;
        let (path, body) = self.question(image);
        let mut delay = self.first_delay;
        let mut attempt = 1;
        loop {
            if cancellation.is_cancelled() {
                return Err(AiError::Cancelled);
            }
            let request = self.client().post(format!("{}/{path}", self.endpoint));
            let mut request = self.with_key(request, key.as_ref())?.json(&body);
            if self.has_fallback() {
                request = request.header("anthropic-beta", ANTHROPIC_FALLBACK);
            }
            let answer = self.send(request).await?;
            if answer.status.is_success() {
                return serde_json::from_slice(&answer.body).map_err(|_| self.no_answer());
            }
            let wait = answer.retry_after.unwrap_or(delay);
            if attempt == ATTEMPTS || !answer.is_busy() || wait > LONGEST_DELAY {
                return Err(self.error(&answer, key.as_ref()));
            }
            tokio::time::sleep(wait).await;
            attempt += 1;
            delay *= 2;
        }
    }

    async fn send(&self, request: reqwest::RequestBuilder) -> Result<Answer, AiError> {
        let server = origin(&self.endpoint).unwrap_or_default();
        let failed = |e: reqwest::Error| {
            // The text of the error contains the whole address, which is long and not helpful.
            if e.is_timeout() {
                AiError::Operation(AiOperationError::Timeout {
                    server: server.clone(),
                })
            } else {
                AiError::Operation(AiOperationError::Unreachable {
                    server: server.clone(),
                })
            }
        };
        let mut response = request.send().await.map_err(failed)?;
        let retry_after = response.headers().get(RETRY_AFTER);
        let retry_after = retry_after
            .and_then(|value| value.to_str().ok()?.trim().parse().ok())
            .map(Duration::from_secs);
        let mut body = Vec::new();
        while let Some(chunk) = response.chunk().await.map_err(failed)? {
            if body.len() + chunk.len() > MAX_ANSWER_BYTES {
                return Err(AiError::Operation(AiOperationError::TooMuchData {
                    server: server.clone(),
                }));
            }
            body.extend_from_slice(&chunk);
        }
        Ok(Answer {
            status: response.status(),
            retry_after,
            body,
        })
    }

    fn no_answer(&self) -> AiError {
        AiError::Operation(AiOperationError::NoUsableAnswer {
            provider: self.name.clone(),
        })
    }

    /// What users can do about an error.
    fn error(&self, answer: &Answer, key: Option<&ApiKey>) -> AiError {
        let (name, model) = (&self.name, &self.model);
        let mut detail = answer.message();
        if let Some(key) = key {
            detail = detail.replace(key.expose(), "…");
        }
        let detail = if detail.is_empty() {
            None
        } else {
            Some(detail)
        };
        let status = answer.status;
        AiError::Operation(match status.as_u16() {
            // Without the text, because it can contain a part of the key.
            401 if key.is_none() => AiOperationError::KeyRequired {
                provider: name.to_string(),
            },
            401 => AiOperationError::KeyRejected {
                provider: name.to_string(),
            },
            402 => AiOperationError::NoCredit {
                provider: name.to_string(),
                detail,
            },
            403 => AiOperationError::NotAllowed {
                provider: name.to_string(),
                detail,
            },
            404 => AiOperationError::ModelOrAddressWrong {
                provider: name.to_string(),
                model: model.to_string(),
                detail,
            },
            429 => AiOperationError::TooManyRequests {
                provider: name.to_string(),
                detail,
            },
            300..=399 => AiOperationError::Moved {
                provider: name.to_string(),
            },
            500.. => AiOperationError::ServerProblem {
                provider: name.to_string(),
                status: status.to_string(),
                detail,
            },
            // Other photos may work.
            _ => AiOperationError::RejectedPhoto {
                provider: name.to_string(),
                status: status.to_string(),
                detail,
            },
        })
    }

    /// The text in the answer to a question.
    fn text(&self, answer: &Value) -> Result<String, AiError> {
        let declined = || {
            AiError::Operation(AiOperationError::Declined {
                provider: self.name.clone(),
            })
        };
        // Parts can also contain what the model thought.
        let last_text = |parts: &Value| {
            let parts = parts.as_array()?.iter().rev();
            let mut texts = parts.filter(|part| part["type"] == "text");
            texts.find_map(|part| part["text"].as_str().map(str::to_string))
        };
        let text = if self.kind == HostedKind::Anthropic {
            if answer["stop_reason"] == "refusal" {
                return Err(declined());
            }
            last_text(&answer["content"])
        } else {
            let choice = &answer["choices"][0];
            let message = &choice["message"];
            if choice["finish_reason"] == "content_filter" || message["refusal"].is_string() {
                return Err(declined());
            }
            let content = &message["content"];
            let text = content.as_str().map(str::to_string);
            text.or_else(|| last_text(content))
        };
        text.ok_or_else(|| self.no_answer())
    }

    /// Whether the model can be used, from what the provider says about its models.
    fn check_model(&self, models: &Value) -> (bool, ProviderHealthDisplay) {
        let (name, model) = (&self.name, &self.model);
        let found = if self.kind == HostedKind::Anthropic {
            Some(models)
        } else {
            let Some(models) = models["data"].as_array() else {
                return (
                    true,
                    ProviderHealthDisplay::ReachableButModelUnknown {
                        provider: name.to_string(),
                        model: model.to_string(),
                    },
                );
            };
            models.iter().find(|found| {
                let aliases = found["aliases"].as_array();
                found["id"] == model.as_str()
                    || aliases.is_some_and(|names| names.iter().any(|name| name == model.as_str()))
            })
        };
        let Some(found) = found else {
            return (
                false,
                ProviderHealthDisplay::ModelMissing {
                    provider: name.to_string(),
                    model: model.to_string(),
                },
            );
        };
        let capabilities = &found["capabilities"];
        let sees = match self.kind {
            HostedKind::Anthropic => &capabilities["image_input"]["supported"],
            _ => &capabilities["vision"],
        };
        if sees == false {
            return (
                false,
                ProviderHealthDisplay::ModelCannotSeePhotos {
                    model: model.to_string(),
                },
            );
        }
        (
            true,
            ProviderHealthDisplay::Ready {
                model: model.to_string(),
            },
        )
    }
}

/// The address of the user, or the usual one.
fn endpoint(kind: HostedKind, config: &ProviderConfig) -> Result<String, AiError> {
    let entered = config.endpoint.as_deref().unwrap_or_default().trim();
    let mut endpoint = match (entered, kind.default_endpoint()) {
        ("", None) => {
            return Err(AiError::Configuration(AiConfigError::EnterAddress));
        }
        ("", Some(usual)) => usual.to_string(),
        _ => entered.trim_end_matches('/').to_string(),
    };
    if !endpoint.contains("://") {
        let local = format!("http://{endpoint}");
        endpoint = if is_on_this_computer(&local) {
            local
        } else {
            format!("https://{endpoint}")
        };
    }
    let url = reqwest::Url::parse(&endpoint).ok();
    let is_plain = |url: &reqwest::Url| {
        url.username().is_empty()
            && url.password().is_none()
            && url.query().is_none()
            && url.fragment().is_none()
    };
    if origin(&endpoint).is_none() || !url.as_ref().is_some_and(is_plain) {
        return Err(AiError::Configuration(AiConfigError::InvalidAddress));
    }
    Ok(endpoint)
}

/// What a provider sent back.
struct Answer {
    status: StatusCode,
    /// How long the provider wants us to wait.
    retry_after: Option<Duration>,
    body: Vec<u8>,
}

impl Answer {
    /// Whether the same request can work later.
    fn is_busy(&self) -> bool {
        let body: Value = serde_json::from_slice(&self.body).unwrap_or_default();
        let is_out_of_credit = body["error"]["code"] == "insufficient_quota";
        matches!(self.status.as_u16(), 429 | 500 | 502 | 503 | 504 | 529) && !is_out_of_credit
    }

    /// The explanation of the provider, shortened.
    fn message(&self) -> String {
        let body: Value = serde_json::from_slice(&self.body).unwrap_or_default();
        let places = [
            &body["error"]["message"],
            &body["message"],
            &body["detail"],
            &body["error"],
        ];
        let message = places.iter().find_map(|place| place.as_str());
        let words = message.unwrap_or_default().split_whitespace();
        let message = words.collect::<Vec<_>>().join(" ");
        message.chars().take(200).collect()
    }
}

#[async_trait]
impl AiProvider for HostedProvider {
    fn id(&self) -> &str {
        self.kind.id()
    }

    fn display_name(&self) -> &str {
        &self.name
    }

    fn capabilities(&self) -> &[AiCapability] {
        &[AiCapability::AutoTagging]
    }

    fn is_remote(&self) -> bool {
        !is_on_this_computer(&self.endpoint)
    }

    fn server(&self) -> Option<String> {
        origin(&self.endpoint)
    }

    fn configure(&mut self, config: &ProviderConfig) -> Result<(), AiError> {
        let endpoint = endpoint(self.kind, config)?;
        let model = config.model.as_deref().unwrap_or_default().trim();
        let model = match (model, self.kind.default_model()) {
            ("", None) => {
                return Err(AiError::Configuration(AiConfigError::EnterModel));
            }
            ("", Some(usual)) => usual,
            _ => model,
        };
        // Part of an address when it is checked.
        let is_name = |c: char| c.is_ascii_alphanumeric() || "-_.:/@".contains(c);
        if !model.chars().all(is_name) || model.contains("..") {
            return Err(AiError::Configuration(AiConfigError::InvalidModel));
        }
        let key = Self::key_reference(self.kind, config);
        if key.is_none() && self.kind.needs_key() {
            return Err(AiError::Configuration(AiConfigError::EnterApiKey));
        }
        if key.is_some() && !is_on_this_computer(&endpoint) && !endpoint.starts_with("https://") {
            return Err(AiError::Configuration(AiConfigError::InsecureApiKeyAddress));
        }
        if self.kind == HostedKind::OpenAiCompatible {
            let server = origin(&endpoint).unwrap_or_default();
            let host = server.split_once("://").map_or("", |(_, host)| host);
            self.name = host.to_string();
        }
        self.endpoint = endpoint;
        self.model = model.to_string();
        self.key_reference = key.map(str::to_string);
        self.client = OnceLock::new();
        Ok(())
    }

    /// Asks which models there are. Costs nothing, and sends no photo.
    async fn health_check(&self) -> Result<ProviderHealth, AiError> {
        let start = Instant::now();
        let key = self.key().await?;
        let path = match self.kind {
            HostedKind::Anthropic => format!("{}/models/{}", self.endpoint, self.model),
            _ => format!("{}/models", self.endpoint),
        };
        let request = self.client().get(path).timeout(CHECK_TIMEOUT);
        let answer = self.send(self.with_key(request, key.as_ref())?).await?;
        let models = match answer.status {
            // Not every server has a list.
            StatusCode::NOT_FOUND if self.kind == HostedKind::OpenAiCompatible => Value::Null,
            status if status.is_success() => {
                serde_json::from_slice(&answer.body).map_err(|_| self.no_answer())?
            }
            _ => return Err(self.error(&answer, key.as_ref())),
        };
        let (available, display) = self.check_model(&models);
        let message = display.to_string();
        Ok(ProviderHealth {
            available,
            latency: Some(start.elapsed()),
            message,
            display: Some(display),
        })
    }

    async fn run(&self, request: AiRequest) -> Result<AiResponse, AiError> {
        if request.capability != AiCapability::AutoTagging {
            let id = self.id().to_string();
            return Err(AiError::UnsupportedCapability(id, request.capability));
        }
        let Some(image) = &request.image else {
            return Err(AiError::NoPhoto);
        };
        let start = Instant::now();
        let cancellation = &request.cancellation;
        let answer = cancellation
            // Closes the connection.
            .run_until_cancelled(self.ask(image, cancellation))
            .await
            .unwrap_or(Err(AiError::Cancelled))?;
        Ok(AiResponse {
            result: AiResult::Tags(keywords::parse(&self.text(&answer)?)),
            provider_id: self.id().to_string(),
            duration: start.elapsed(),
            was_remote: self.is_remote(),
        })
    }
}

#[cfg(test)]
mod tests;
