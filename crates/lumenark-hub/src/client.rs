//! Requests to a Hub. The interface is described in its `docs/api.md`.

use std::error::Error;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use chrono::{DateTime, Utc};
use lumenark_core::ApiKey;
use reqwest::header::{HeaderValue, RETRY_AFTER};
use reqwest::{Method, StatusCode};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::certificate::client_config;
use crate::{CertificateInfo, ConnectionProblem, HubAddress, HubError, TrustedCertificate};

/// The version of the interface that this file was written for.
const API_VERSION: u32 = 1;
const TIMEOUT: Duration = Duration::from_secs(20);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
/// Answers without photos are much smaller.
const MAX_ANSWER_BYTES: usize = 1024 * 1024;
/// If the Hub does not say how long to wait. It counts requests for each minute.
const BUSY_DELAY: Duration = Duration::from_secs(60);
/// Why an answer was not read completely.
pub(crate) const TOO_MUCH: &str = "It sent too much data";
/// The Hub sends something at least every 20 seconds while a connection for events is open.
const EVENT_TIMEOUT: Duration = Duration::from_secs(60);
/// With a slower connection, larger things cannot be sent.
const SLOWEST_BYTES_PER_SECOND: u64 = 50_000;
/// Longest name of a user that the Hub accepts, in characters.
const MAX_NAME: usize = 100;

/// The version of a Hub that this app can use.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HubVersion(pub String);

/// The first computer of a new Hub.
#[derive(Clone, PartialEq, Eq, Deserialize)]
pub struct Enrolled {
    pub key_id: Uuid,
    /// The only way back if all computers are lost. The Hub never shows it again.
    pub recovery_code: String,
}

/// The first computer after all others were lost.
#[derive(Clone, PartialEq, Eq, Deserialize)]
pub struct Recovered {
    pub key_id: Uuid,
    /// Replaces the one that was used up. Hubs before 0.1.1 return none.
    pub recovery_code: Option<String>,
}

#[derive(Deserialize)]
struct RecoveryCode {
    recovery_code: String,
}

/// A computer that has access.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Computer {
    /// Of its key.
    pub id: Uuid,
    #[serde(default)]
    pub label: String,
    pub created_at: DateTime<Utc>,
    #[serde(default)]
    pub revoked: bool,
}

/// Adds another computer of the same person, or somebody else to a project.
#[derive(Clone, PartialEq, Eq, Deserialize)]
pub struct PairingCode {
    pub code: String,
    pub expires_in_seconds: u32,
}

#[derive(Deserialize)]
struct KeyId {
    key_id: Uuid,
}

/// Sends requests to one Hub, with the key of this computer if there is one.
#[derive(Clone)]
pub struct HubClient {
    pub(crate) address: HubAddress,
    key: Option<ApiKey>,
    http: reqwest::Client,
    /// For connections that stay open.
    streaming: reqwest::Client,
    /// The certificate that the server offered and that was rejected, so that the user can see
    /// it before deciding (ADR-070).
    offered: Arc<Mutex<Option<CertificateInfo>>>,
}

impl HubClient {
    pub fn new(address: HubAddress, trusted: &[TrustedCertificate]) -> Result<Self, HubError> {
        let offered = Arc::new(Mutex::new(None));
        // Plain HTTP only happens for a Hub on this computer, which needs no certificate.
        // The configuration trusts the certificates of the system and the saved fingerprints.
        let tls = if address.origin().starts_with("https://") {
            Some(client_config(
                address.origin(),
                trusted,
                Arc::clone(&offered),
            )?)
        } else {
            None
        };
        let build = |http: reqwest::ClientBuilder| {
            // The key is only for this server, so others must not get it by a redirect.
            let mut http = http
                .connect_timeout(CONNECT_TIMEOUT)
                .redirect(reqwest::redirect::Policy::none());
            if let Some(tls) = &tls {
                http = http.use_preconfigured_tls(tls.clone());
            }
            if address.is_local() {
                http = http.no_proxy();
            }
            // The default client would follow redirects, so it is no replacement.
            http.build().map_err(|e| {
                HubError::Local(format!("This computer cannot make secure connections: {e}"))
            })
        };
        let http = build(reqwest::Client::builder().timeout(TIMEOUT))?;
        let streaming = build(reqwest::Client::builder().read_timeout(EVENT_TIMEOUT))?;
        Ok(Self {
            address,
            key: None,
            http,
            streaming,
            offered,
        })
    }

    #[must_use]
    pub fn with_key(mut self, key: ApiKey) -> Self {
        self.key = Some(key);
        self
    }

    /// Ask for the version, and fail if this app cannot use it. Never sends the key.
    pub async fn version(&self) -> Result<HubVersion, HubError> {
        let not_a_hub = || HubError::NotAHub(self.address.origin().to_string());
        let answer = self.send(self.request(Method::GET, "version")).await?;
        match answer.status {
            StatusCode::UPGRADE_REQUIRED | StatusCode::TOO_MANY_REQUESTS => {
                return Err(self.error(&answer));
            }
            status if status.is_server_error() => return Err(self.error(&answer)),
            status if !status.is_success() => return Err(not_a_hub()),
            _ => {}
        }
        let version: Value = serde_json::from_slice(&answer.body).map_err(|_| not_a_hub())?;
        let text = |name: &str| version[name].as_str();
        let api = text("api_version").ok_or_else(not_a_hub)?;
        let hub = text("hub_version").ok_or_else(not_a_hub)?;
        let hub = shorten(hub, 40);
        match api.parse::<u32>() {
            Ok(API_VERSION) => Ok(HubVersion(hub)),
            Ok(older) if older < API_VERSION => Err(HubError::HubIsOlder(hub)),
            _ => Err(HubError::HubIsNewer(hub)),
        }
    }

    /// Set up a new Hub, with the key of this computer as the first one.
    pub async fn enroll(&self, computer: &str) -> Result<Enrolled, HubError> {
        let body = json!({"api_key": self.key()?.expose(), "label": computer});
        self.ask(self.request(Method::POST, "enroll").json(&body))
            .await
    }

    /// Add this computer with a code of another one. Returns the ID of the key.
    pub async fn pair(&self, computer: &str, code: &str) -> Result<Uuid, HubError> {
        let paired: KeyId = self.redeem("pair", computer, code).await?;
        Ok(paired.key_id)
    }

    /// Get access again with the recovery code. All other computers lose theirs.
    pub async fn recover(&self, computer: &str, code: &str) -> Result<Recovered, HubError> {
        self.redeem("recover", computer, code).await
    }

    /// Become a new user of the Hub with an invitation to a project. `name` is what others see.
    /// Returns the ID of the key.
    pub async fn join(&self, computer: &str, code: &str, name: &str) -> Result<Uuid, HubError> {
        let body = json!({
            "api_key": self.key()?.expose(),
            "label": computer,
            "code": normalize_code(code),
            "display_name": clean_name(name),
        });
        let request = self.request(Method::POST, "projects/invitations/join");
        let joined = self.ask::<KeyId>(request.json(&body)).await?;
        Ok(joined.key_id)
    }

    /// Whether the user is the owner of the Hub. Only they can create projects and galleries.
    pub async fn is_hub_owner(&self) -> Result<bool, HubError> {
        // The Hub does not say it in any other way.
        match self.stream(self.with_auth(Method::GET, "audit")?).await {
            Ok(_) => Ok(true),
            Err(HubError::NotAllowed) => Ok(false),
            Err(e) => Err(e),
        }
    }

    /// Replace the recovery code. The earlier one stops working. Only for the owner of the Hub.
    pub async fn create_recovery_code(&self) -> Result<String, HubError> {
        let request = self.with_auth(Method::POST, "recovery-code")?;
        let created: RecoveryCode = self.ask(request).await?;
        Ok(created.recovery_code)
    }

    async fn redeem<T: DeserializeOwned>(
        &self,
        path: &str,
        computer: &str,
        code: &str,
    ) -> Result<T, HubError> {
        let code = normalize_code(code);
        let body = json!({"api_key": self.key()?.expose(), "label": computer, "code": code});
        let request = self.request(Method::POST, path).json(&body);
        self.ask(request).await
    }

    /// The computers with access. Fails with [`HubError::KeyRefused`] if this one has none.
    pub async fn computers(&self) -> Result<Vec<Computer>, HubError> {
        let mut computers: Vec<Computer> = self.ask(self.with_auth(Method::GET, "keys")?).await?;
        computers.retain(|computer| !computer.revoked);
        Ok(computers)
    }

    /// Take the access from a computer, immediately.
    pub async fn revoke(&self, computer: Uuid) -> Result<(), HubError> {
        let request = self.with_auth(Method::DELETE, &format!("keys/{computer}"))?;
        self.check(request).await
    }

    pub async fn create_pairing_code(&self) -> Result<PairingCode, HubError> {
        self.ask(self.with_auth(Method::POST, "pairing-codes")?)
            .await
    }

    /// Change the name that others see for this person.
    pub async fn set_name(&self, name: &str) -> Result<(), HubError> {
        let body = json!({"display_name": clean_name(name)});
        let request = self.with_auth(Method::PATCH, "identity/display-name")?;
        self.check(request.json(&body)).await
    }

    fn key(&self) -> Result<&ApiKey, HubError> {
        self.key.as_ref().ok_or(HubError::KeyRefused)
    }

    fn request(&self, method: Method, path: &str) -> reqwest::RequestBuilder {
        let url = format!("{}/api/v{API_VERSION}/{path}", self.address.origin());
        self.http.request(method, url)
    }

    pub(crate) fn with_auth(
        &self,
        method: Method,
        path: &str,
    ) -> Result<reqwest::RequestBuilder, HubError> {
        let mut value = HeaderValue::from_str(&format!("Bearer {}", self.key()?.expose()))
            .map_err(|_| HubError::KeyRefused)?;
        // Not shown when a request is logged.
        value.set_sensitive(true);
        Ok(self.request(method, path).header("authorization", value))
    }

    pub(crate) async fn check(&self, request: reqwest::RequestBuilder) -> Result<(), HubError> {
        let answer = self.send(request).await?;
        if answer.status.is_success() {
            Ok(())
        } else {
            Err(self.error(&answer))
        }
    }

    pub(crate) async fn ask<T: DeserializeOwned>(
        &self,
        request: reqwest::RequestBuilder,
    ) -> Result<T, HubError> {
        self.ask_much(request, MAX_ANSWER_BYTES).await
    }

    /// For answers that can be larger than others.
    pub(crate) async fn ask_much<T: DeserializeOwned>(
        &self,
        request: reqwest::RequestBuilder,
        max_bytes: usize,
    ) -> Result<T, HubError> {
        let answer = self.send_much(request, max_bytes).await?;
        self.parse(&answer)
    }

    /// For answers that can take long. There is no limit for all of it, only for breaks.
    pub(crate) async fn ask_long<T: DeserializeOwned>(
        &self,
        request: reqwest::RequestBuilder,
        max_bytes: usize,
    ) -> Result<T, HubError> {
        let response = self.stream(request).await?;
        self.parse(&self.read(response, max_bytes).await?)
    }

    fn parse<T: DeserializeOwned>(&self, answer: &Answer) -> Result<T, HubError> {
        if !answer.status.is_success() {
            return Err(self.error(answer));
        }
        serde_json::from_slice(&answer.body)
            .map_err(|_| HubError::Hub("Its answer cannot be read".into()))
    }

    async fn send(&self, request: reqwest::RequestBuilder) -> Result<Answer, HubError> {
        self.send_much(request, MAX_ANSWER_BYTES).await
    }

    async fn send_much(
        &self,
        request: reqwest::RequestBuilder,
        max_bytes: usize,
    ) -> Result<Answer, HubError> {
        let response = request.send().await;
        let response = response.map_err(|e| self.connection_error(&e))?;
        self.read(response, max_bytes).await
    }

    async fn read(
        &self,
        mut response: reqwest::Response,
        max_bytes: usize,
    ) -> Result<Answer, HubError> {
        let length = response.content_length();
        if length.is_some_and(|length| length > max_bytes as u64) {
            // Not even received.
            return Err(HubError::Hub(TOO_MUCH.into()));
        }
        let retry_after = retry_after(&response);
        let mut body = Vec::new();
        while let Some(chunk) = response
            .chunk()
            .await
            .map_err(|e| self.connection_error(&e))?
        {
            if body.len() + chunk.len() > max_bytes {
                return Err(HubError::Hub(TOO_MUCH.into()));
            }
            body.extend_from_slice(&chunk);
        }
        Ok(Answer {
            status: response.status(),
            retry_after,
            body,
        })
    }

    /// Start a request whose answer has no end.
    pub(crate) async fn stream(
        &self,
        request: reqwest::RequestBuilder,
    ) -> Result<reqwest::Response, HubError> {
        let request = request.build().map_err(|e| self.connection_error(&e))?;
        let mut response = self
            .streaming
            .execute(request)
            .await
            .map_err(|e| self.connection_error(&e))?;
        if response.status().is_success() {
            return Ok(response);
        }
        let mut body = Vec::new();
        while body.len() < MAX_ANSWER_BYTES
            && let Ok(Some(chunk)) = response.chunk().await
        {
            body.extend_from_slice(&chunk);
        }
        Err(self.error(&Answer {
            status: response.status(),
            retry_after: retry_after(&response),
            body,
        }))
    }

    /// The Hub has closed a connection that should stay open.
    pub(crate) fn disconnected(&self) -> HubError {
        HubError::Connection {
            problem: ConnectionProblem::Disconnected {
                server: self.address.origin().to_string(),
            },
            may_have_arrived: true,
        }
    }

    pub(crate) fn connection_error(&self, e: &reqwest::Error) -> HubError {
        let server = self.address.origin().to_string();
        let problem = if is_certificate_error(e) {
            let certificate = self
                .offered
                .lock()
                .ok()
                .and_then(|mut offered| offered.take())
                .map(Box::new);
            ConnectionProblem::Certificate {
                server,
                certificate,
            }
        } else if e.is_timeout() {
            ConnectionProblem::Timeout { server }
        } else {
            ConnectionProblem::Unreachable { server }
        };
        HubError::Connection {
            problem,
            may_have_arrived: !e.is_connect(),
        }
    }

    fn error(&self, answer: &Answer) -> HubError {
        let body: Value = serde_json::from_slice(&answer.body).unwrap_or_default();
        let code = body["error"]["code"].as_str().unwrap_or_default();
        let message = body["error"]["message"].as_str().unwrap_or_default();
        match (answer.status, code) {
            (StatusCode::UNAUTHORIZED, _) => HubError::KeyRefused,
            (StatusCode::UPGRADE_REQUIRED, _) => HubError::NeedsHttps,
            (StatusCode::TOO_MANY_REQUESTS, _) => {
                HubError::Busy(answer.retry_after.unwrap_or(BUSY_DELAY))
            }
            (StatusCode::NOT_FOUND, "not_found") => HubError::NotFound,
            (StatusCode::PAYLOAD_TOO_LARGE, _) => HubError::TooLarge,
            // Somebody else has sent the file.
            (_, "not_pending") => HubError::NotFound,
            (_, "not_ready") => HubError::NotReady,
            (_, "membership_ended") => HubError::AccessEnded,
            (_, "already_enrolled") => HubError::AlreadySetUp,
            (_, "invalid_code") => HubError::InvalidCode,
            (_, "forbidden") => HubError::NotAllowed,
            (status, _) => {
                let mut text = message.to_string();
                if let Some(key) = &self.key {
                    text = text.replace(key.expose(), "…");
                }
                text = shorten(&text, 200);
                if text.is_empty() {
                    text = format!("Error {}", status.as_u16());
                }
                if status.is_client_error() {
                    HubError::Refused(text)
                } else {
                    HubError::Hub(text)
                }
            }
        }
    }
}

/// The longest time to send this much, also with a slow connection.
pub(crate) fn time_to_send(bytes: usize) -> Duration {
    Duration::from_secs(120 + bytes as u64 / SLOWEST_BYTES_PER_SECOND)
}

struct Answer {
    status: StatusCode,
    retry_after: Option<Duration>,
    body: Vec<u8>,
}

fn retry_after(response: &reqwest::Response) -> Option<Duration> {
    let value = response.headers().get(RETRY_AFTER)?;
    let seconds = value.to_str().ok()?.trim().parse().ok()?;
    Some(Duration::from_secs(seconds))
}

fn is_certificate_error(e: &reqwest::Error) -> bool {
    let mut source = e.source();
    while let Some(e) = source {
        if e.to_string().contains("certificate") {
            return true;
        }
        source = e.source();
    }
    false
}

/// The Hub compares codes as they are. People write them with spaces, in lower case, and with
/// letters that look like digits (Crockford's Base32 has no I, L, or O).
/// The name of a user as the Hub accepts it.
fn clean_name(name: &str) -> String {
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    shorten(&name, MAX_NAME)
}

pub(crate) fn normalize_code(code: &str) -> String {
    let letters = code.chars().filter(char::is_ascii_alphanumeric);
    letters
        .map(|c| match c.to_ascii_uppercase() {
            'I' | 'L' => '1',
            'O' => '0',
            c => c,
        })
        .collect()
}

/// The first characters, without control characters that could confuse messages.
pub(crate) fn shorten(text: &str, max: usize) -> String {
    text.chars().filter(|c| !c.is_control()).take(max).collect()
}

#[cfg(test)]
mod tests;
