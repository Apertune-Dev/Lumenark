//! Domain types for explicit, verified local-model acquisition.

use std::path::PathBuf;

use reqwest::Url;
use serde::{Deserialize, Serialize};
use tokio_util::sync::CancellationToken;

use crate::{AiCapability, ModelAdapter};

pub const MAX_MODEL_BYTES: u64 = 2 * 1024 * 1024 * 1024;
pub const MAX_MODEL_REDIRECTS: usize = 5;

/// A reviewed model that may be offered for explicit download.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ModelCatalogEntry {
    pub id: String,
    pub name: String,
    pub version: String,
    pub capability: AiCapability,
    pub file_name: String,
    pub source_url: String,
    pub expected_bytes: u64,
    pub blake3: [u8; 32],
    pub max_redirects: usize,
    pub license_name: String,
    pub license_url: String,
    pub commercial_output_review: String,
    pub commercial_output_approved: bool,
    pub adapter: ModelAdapter,
}

impl ModelCatalogEntry {
    pub fn validate(&self) -> Result<(), ModelDownloadError> {
        for (field, value) in [
            ("id", &self.id),
            ("name", &self.name),
            ("version", &self.version),
            ("file_name", &self.file_name),
            ("source_url", &self.source_url),
            ("license_name", &self.license_name),
            ("license_url", &self.license_url),
            ("commercial_output_review", &self.commercial_output_review),
        ] {
            if value.trim().is_empty() {
                return Err(ModelDownloadError::InvalidCatalog(format!(
                    "{field} must not be empty"
                )));
            }
        }
        if self.expected_bytes == 0 || self.expected_bytes > MAX_MODEL_BYTES {
            return Err(ModelDownloadError::InvalidCatalog(format!(
                "expected_bytes must be from 1 through {MAX_MODEL_BYTES}"
            )));
        }
        if self.max_redirects > MAX_MODEL_REDIRECTS {
            return Err(ModelDownloadError::InvalidCatalog(format!(
                "max_redirects cannot exceed {MAX_MODEL_REDIRECTS}"
            )));
        }
        if !self.commercial_output_approved {
            return Err(ModelDownloadError::InvalidCatalog(
                "commercial-output permission is not approved".to_string(),
            ));
        }
        validate_model_file_name(&self.file_name)?;
        let source = Url::parse(&self.source_url)
            .map_err(|_| ModelDownloadError::InvalidCatalog("invalid source_url".to_string()))?;
        validate_initial_model_url(&source)?;
        let license = Url::parse(&self.license_url)
            .map_err(|_| ModelDownloadError::InvalidCatalog("invalid license_url".to_string()))?;
        validate_https_model_url(&license)?;
        self.adapter
            .validate()
            .map_err(|error| ModelDownloadError::InvalidCatalog(error.to_string()))?;
        match self.capability {
            AiCapability::Denoise if self.adapter.expected_scale != 1 => {
                return Err(ModelDownloadError::InvalidCatalog(
                    "Denoise models must have expected_scale 1".to_string(),
                ));
            }
            AiCapability::SuperResolution if !(2..=8).contains(&self.adapter.expected_scale) => {
                return Err(ModelDownloadError::InvalidCatalog(
                    "SuperResolution models must have expected_scale from 2 through 8".to_string(),
                ));
            }
            AiCapability::Denoise | AiCapability::SuperResolution => {}
            _ => {
                return Err(ModelDownloadError::InvalidCatalog(
                    "only Denoise and SuperResolution ONNX models are supported".to_string(),
                ));
            }
        }
        Ok(())
    }

    /// Fingerprint of every reviewed field that consent must cover.
    pub fn review_fingerprint(&self) -> Result<[u8; 32], ModelDownloadError> {
        let encoded = serde_json::to_vec(self)
            .map_err(|error| ModelDownloadError::InvalidCatalog(error.to_string()))?;
        Ok(blake3::hash(&encoded).into())
    }
}

/// Consent for one exact reviewed metadata set, content hash, and destination.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelLicenseAcknowledgment {
    pub catalog_id: String,
    pub version: String,
    pub blake3: [u8; 32],
    pub review_fingerprint: [u8; 32],
    pub destination_dir: PathBuf,
}

/// A user-authorized download. The requested destination must exactly match
/// the destination covered by consent.
#[derive(Debug, Clone)]
pub struct ModelDownloadRequest {
    pub consent: ModelLicenseAcknowledgment,
    pub destination_dir: PathBuf,
    pub cancellation: CancellationToken,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelDownloadState {
    Validating,
    Downloading,
    Verifying,
    CheckingHealth,
    Finalizing,
    Complete,
    Failed,
    Cancelled,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelDownloadProgress {
    pub state: ModelDownloadState,
    pub downloaded_bytes: u64,
    pub expected_bytes: u64,
    /// Sanitized terminal message; `None` for non-terminal progress.
    pub message: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelDownloadResult {
    pub path: PathBuf,
    pub bytes: u64,
    pub blake3: [u8; 32],
    pub reused: bool,
    pub health_message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelIoOperation {
    CreateDirectory,
    CreateTemporary,
    Permissions,
    Open,
    Metadata,
    Read,
    Write,
    Sync,
    Persist,
    Remove,
    Identity,
}

impl ModelIoOperation {
    fn description(self) -> &'static str {
        match self {
            Self::CreateDirectory => "creating the model destination directory",
            Self::CreateTemporary => "creating temporary model storage",
            Self::Permissions => "securing staging directory permissions",
            Self::Open => "opening the model file",
            Self::Metadata => "reading model file metadata",
            Self::Read => "reading the model file",
            Self::Write => "writing the model file",
            Self::Sync => "synchronizing the model file",
            Self::Persist => "finalizing the model file",
            Self::Remove => "cleaning up the model file",
            Self::Identity => "verifying model file identity",
        }
    }

    fn public_message(self) -> &'static str {
        match self {
            Self::CreateDirectory => "The model destination directory could not be created",
            Self::CreateTemporary => "Temporary model storage could not be created",
            Self::Permissions => "The staging directory permissions could not be secured",
            Self::Open => "The model file could not be opened",
            Self::Metadata => "The model file metadata could not be read",
            Self::Read => "The model file could not be read",
            Self::Write => "The model file could not be written",
            Self::Sync => "The model file could not be synchronized to disk",
            Self::Persist => "The downloaded model could not be finalized",
            Self::Remove => "The downloaded model cleanup failed",
            Self::Identity => "The model file identity could not be verified",
        }
    }
}

impl std::fmt::Display for ModelIoOperation {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.description())
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ModelDownloadError {
    #[error("invalid model catalog entry: {0}")]
    InvalidCatalog(String),
    #[error("invalid model download request: {0}")]
    InvalidRequest(String),
    #[error("model download consent is required: {0}")]
    ConsentRequired(String),
    #[error("unsafe model URL: {0}")]
    InsecureUrl(String),
    #[error("model download transport failed: {0}")]
    Transport(String),
    #[error("model size mismatch: expected {expected} bytes, received {actual}")]
    SizeMismatch { expected: u64, actual: u64 },
    #[error("model hash mismatch: expected {expected}, received {actual}")]
    HashMismatch { expected: String, actual: String },
    #[error("model destination already exists: {0}")]
    DestinationExists(PathBuf),
    #[error("model file changed during validation: {0}")]
    IdentityChanged(PathBuf),
    #[error("model health check failed: {0}")]
    HealthCheck(String),
    #[error("model download cancelled")]
    Cancelled,
    #[error("model download is unsupported on this platform: {0}")]
    UnsupportedPlatform(String),
    #[error("model download failed while {operation}: {source}")]
    Io {
        operation: ModelIoOperation,
        #[source]
        source: std::io::Error,
    },
    #[error("{trigger}; additional model cleanup error: {cleanup}")]
    CleanupFailed {
        trigger: Box<ModelDownloadError>,
        cleanup: Box<ModelDownloadError>,
    },
}

impl ModelDownloadError {
    pub fn io(operation: ModelIoOperation, source: std::io::Error) -> Self {
        Self::Io { operation, source }
    }

    pub fn is_cancelled(&self) -> bool {
        match self {
            Self::Cancelled => true,
            Self::CleanupFailed { trigger, cleanup } => {
                trigger.is_cancelled() || cleanup.is_cancelled()
            }
            _ => false,
        }
    }

    /// Stable message suitable for the progress UI. Detailed sources remain
    /// available in the final `Result` for access-controlled diagnostics.
    pub fn public_message(&self) -> String {
        match self {
            Self::InvalidCatalog(_) => "The reviewed model catalog entry is invalid".to_string(),
            Self::InvalidRequest(_) => "The model download request is invalid".to_string(),
            Self::ConsentRequired(_) => {
                "Review and consent are required for this exact model and destination".to_string()
            }
            Self::InsecureUrl(_) => "The model URL failed the HTTPS privacy policy".to_string(),
            Self::Transport(_) => {
                "Model download failed; check the network and reviewed source".to_string()
            }
            Self::SizeMismatch { expected, actual } => {
                format!("Model size mismatch: expected {expected} bytes, received {actual}")
            }
            Self::HashMismatch { .. } => "The downloaded model hash does not match".to_string(),
            Self::DestinationExists(_) => {
                "A different file already exists at the destination".to_string()
            }
            Self::IdentityChanged(_) => {
                "The model file changed during validation; no replacement was removed".to_string()
            }
            Self::HealthCheck(_) => "The model failed its executable health check".to_string(),
            Self::Cancelled => "Model download cancelled".to_string(),
            Self::UnsupportedPlatform(_) => {
                "Owner-only model staging is not yet supported on this platform".to_string()
            }
            Self::Io { operation, .. } => operation.public_message().to_string(),
            Self::CleanupFailed { trigger, cleanup } => format!(
                "{} Additional cleanup error: {}",
                trigger.public_message(),
                cleanup.public_message()
            ),
        }
    }
}

pub fn model_url_origin(url: &Url) -> String {
    url.origin().ascii_serialization()
}

pub fn validate_https_model_url(url: &Url) -> Result<(), ModelDownloadError> {
    if url.scheme() != "https" {
        return Err(ModelDownloadError::InsecureUrl(format!(
            "HTTPS is required, got {}",
            model_url_origin(url)
        )));
    }
    if url.host_str().is_none() {
        return Err(ModelDownloadError::InsecureUrl(
            "the URL must include a host".to_string(),
        ));
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err(ModelDownloadError::InsecureUrl(
            "credentials in model URLs are not allowed".to_string(),
        ));
    }
    if url.fragment().is_some() {
        return Err(ModelDownloadError::InsecureUrl(
            "URL fragments are not allowed".to_string(),
        ));
    }
    Ok(())
}

pub fn validate_initial_model_url(url: &Url) -> Result<(), ModelDownloadError> {
    validate_https_model_url(url)?;
    if url.query().is_some() {
        return Err(ModelDownloadError::InsecureUrl(
            "initial model URLs must not contain query strings".to_string(),
        ));
    }
    Ok(())
}

pub fn validate_redirect_model_url(url: &Url) -> Result<(), ModelDownloadError> {
    validate_https_model_url(url)?;
    if url.query().is_some() {
        return Err(ModelDownloadError::InsecureUrl(
            "redirect query strings are not allowed".to_string(),
        ));
    }
    Ok(())
}

fn validate_model_file_name(file_name: &str) -> Result<(), ModelDownloadError> {
    let invalid = || {
        ModelDownloadError::InvalidCatalog(
            "file_name must be a conservative ASCII .onnx name without directories or device names"
                .to_string(),
        )
    };
    if file_name.is_empty() || file_name.len() > 128 || !file_name.is_ascii() {
        return Err(invalid());
    }
    let lower = file_name.to_ascii_lowercase();
    let Some(base) = lower.strip_suffix(".onnx") else {
        return Err(invalid());
    };
    if base.is_empty()
        || !base
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
        || !base.as_bytes()[0].is_ascii_alphanumeric()
        || !base.as_bytes()[base.len() - 1].is_ascii_alphanumeric()
    {
        return Err(invalid());
    }
    let device_base = base.split('.').next().unwrap_or(base);
    if matches!(device_base, "con" | "prn" | "aux" | "nul")
        || (device_base.starts_with("com") || device_base.starts_with("lpt"))
            && device_base[3..].bytes().all(|byte| byte.is_ascii_digit())
    {
        return Err(invalid());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    fn entry() -> ModelCatalogEntry {
        ModelCatalogEntry {
            id: "test-model".to_string(),
            name: "Test model".to_string(),
            version: "1".to_string(),
            capability: AiCapability::Denoise,
            file_name: "model.onnx".to_string(),
            source_url: "https://example.com/model.onnx".to_string(),
            expected_bytes: 4,
            blake3: [7; 32],
            max_redirects: 2,
            license_name: "MIT".to_string(),
            license_url: "https://example.com/license".to_string(),
            commercial_output_review: "reviewed".to_string(),
            commercial_output_approved: true,
            adapter: ModelAdapter::default(),
        }
    }

    #[test]
    fn accepts_a_reviewed_entry() {
        entry().validate().unwrap();
    }

    #[test]
    fn rejects_insecure_or_credentialed_urls_and_initial_queries() {
        let mut insecure = entry();
        insecure.source_url = "http://example.com/model.onnx".to_string();
        assert!(matches!(
            insecure.validate(),
            Err(ModelDownloadError::InsecureUrl(_))
        ));
        let mut credentialed = entry();
        credentialed.source_url = "https://user@example.com/model.onnx".to_string();
        assert!(matches!(
            credentialed.validate(),
            Err(ModelDownloadError::InsecureUrl(_))
        ));
        let mut query = entry();
        query.source_url = "https://example.com/model.onnx?token=secret".to_string();
        assert!(matches!(
            query.validate(),
            Err(ModelDownloadError::InsecureUrl(_))
        ));
    }

    #[test]
    fn redirect_queries_are_rejected() {
        let url = Url::parse("https://cdn.example.com/model.onnx?signature=abc").unwrap();
        assert!(validate_redirect_model_url(&url).is_err());
    }

    #[test]
    fn rejects_incomplete_unapproved_and_oversized_entries() {
        let mut unapproved = entry();
        unapproved.commercial_output_approved = false;
        assert!(unapproved.validate().is_err());
        let mut empty = entry();
        empty.expected_bytes = 0;
        assert!(empty.validate().is_err());
        let mut oversized = entry();
        oversized.expected_bytes = MAX_MODEL_BYTES + 1;
        assert!(oversized.validate().is_err());
        let mut redirects = entry();
        redirects.max_redirects = MAX_MODEL_REDIRECTS + 1;
        assert!(redirects.validate().is_err());
    }

    #[test]
    fn rejects_unsafe_file_names_on_every_host() {
        for file_name in [
            "../model.onnx",
            "..\\model.onnx",
            "/tmp/model.onnx",
            "model.txt",
            "model.onnx:stream.onnx",
            "CON.onnx",
            "con.config.onnx",
            "LPT1.onnx",
            "model .onnx",
            "model.onnx ",
            ".model.onnx",
            "modellä.onnx",
        ] {
            let mut candidate = entry();
            candidate.file_name = file_name.to_string();
            assert!(candidate.validate().is_err(), "{file_name}");
        }
    }

    #[test]
    fn rejects_capability_and_scale_mismatches() {
        let mut scale = entry();
        scale.adapter.expected_scale = 2;
        assert!(scale.validate().is_err());
        let mut capability = entry();
        capability.capability = AiCapability::AutoTagging;
        assert!(capability.validate().is_err());
    }

    #[test]
    fn fingerprint_covers_all_reviewed_metadata() {
        let original = entry().review_fingerprint().unwrap();
        let mut changed = entry();
        changed.license_url = "https://example.com/other-license".to_string();
        assert_ne!(original, changed.review_fingerprint().unwrap());
        let mut changed = entry();
        changed.source_url = "https://example.com/other-model.onnx".to_string();
        assert_ne!(original, changed.review_fingerprint().unwrap());
        let mut changed = entry();
        changed.adapter.halo = 1;
        changed.adapter.tile_size = Some(64);
        assert_ne!(original, changed.review_fingerprint().unwrap());
    }

    #[test]
    fn cleanup_errors_preserve_the_trigger_and_cancellation_state() {
        let error = ModelDownloadError::CleanupFailed {
            trigger: Box::new(ModelDownloadError::HealthCheck(
                "native details".to_string(),
            )),
            cleanup: Box::new(ModelDownloadError::io(
                ModelIoOperation::Remove,
                std::io::Error::other("remove details"),
            )),
        };
        assert!(matches!(
            &error,
            ModelDownloadError::CleanupFailed { trigger, cleanup }
                if matches!(trigger.as_ref(), ModelDownloadError::HealthCheck(_))
                    && matches!(cleanup.as_ref(), ModelDownloadError::Io {
                        operation: ModelIoOperation::Remove,
                        ..
                    })
        ));
        let message = error.public_message();
        assert!(message.contains("health check"));
        assert!(message.contains("cleanup"));
        assert!(!message.contains("native details"));
        assert!(!message.contains("remove details"));
        assert!(!error.is_cancelled());

        let cancelled = ModelDownloadError::CleanupFailed {
            trigger: Box::new(ModelDownloadError::Cancelled),
            cleanup: Box::new(ModelDownloadError::io(
                ModelIoOperation::Remove,
                std::io::Error::other("remove details"),
            )),
        };
        assert!(cancelled.is_cancelled());
        assert_eq!(
            ModelDownloadError::io(
                ModelIoOperation::Write,
                std::io::Error::other("write details"),
            )
            .public_message(),
            "The model file could not be written"
        );
    }

    #[test]
    fn public_messages_do_not_expose_paths_urls_or_native_details() {
        let secret = "secret https://user:pass@example.com/model?token=private";
        let errors = vec![
            ModelDownloadError::InvalidCatalog(secret.to_string()),
            ModelDownloadError::InvalidRequest(secret.to_string()),
            ModelDownloadError::ConsentRequired(secret.to_string()),
            ModelDownloadError::InsecureUrl(secret.to_string()),
            ModelDownloadError::Transport(secret.to_string()),
            ModelDownloadError::HashMismatch {
                expected: secret.to_string(),
                actual: secret.to_string(),
            },
            ModelDownloadError::DestinationExists(Path::new(secret).to_path_buf()),
            ModelDownloadError::IdentityChanged(Path::new(secret).to_path_buf()),
            ModelDownloadError::HealthCheck(secret.to_string()),
            ModelDownloadError::UnsupportedPlatform(secret.to_string()),
            ModelDownloadError::io(ModelIoOperation::Read, std::io::Error::other(secret)),
            ModelDownloadError::CleanupFailed {
                trigger: Box::new(ModelDownloadError::HealthCheck(secret.to_string())),
                cleanup: Box::new(ModelDownloadError::io(
                    ModelIoOperation::Remove,
                    std::io::Error::other(secret),
                )),
            },
        ];

        for error in errors {
            let message = error.public_message();
            assert!(!message.contains("secret"), "{message}");
            assert!(!message.contains("private"), "{message}");
            assert!(!message.contains("user:pass"), "{message}");
        }
    }
}
