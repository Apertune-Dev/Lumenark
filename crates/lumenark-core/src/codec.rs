//! Image codec capabilities and provider failures.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::ImageFormat;

/// An operation that needs a codec.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CodecOperation {
    Open,
    Export,
}

impl CodecOperation {
    /// Stable, language-neutral key for the app-owned operation label.
    pub fn key(self) -> &'static str {
        match self {
            Self::Open => "opening",
            Self::Export => "exporting",
        }
    }
}

impl fmt::Display for CodecOperation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Open => "open",
            Self::Export => "export",
        })
    }
}

/// Whether an operation can use a codec.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CodecAvailability {
    BuiltIn,
    Available,
    Fallback,
    NotOffered,
    Missing,
}

impl CodecAvailability {
    /// Stable, language-neutral key for the app-owned availability message.
    pub fn key(self) -> &'static str {
        match self {
            Self::BuiltIn => "built-in",
            Self::Available => "installed",
            Self::Fallback => "fallback",
            Self::NotOffered => "not-offered",
            Self::Missing => "missing",
        }
    }

    /// Legacy English display name. New UI code uses [`Self::key`] and the app catalog.
    pub fn name(self) -> &'static str {
        match self {
            Self::BuiltIn => "Built in",
            Self::Available => "Installed",
            Self::Fallback => "Compatibility fallback",
            Self::NotOffered => "Not offered",
            Self::Missing => "Missing",
        }
    }

    pub fn is_usable(self) -> bool {
        matches!(self, Self::BuiltIn | Self::Available | Self::Fallback)
    }
}

/// The stable kind of recovery guidance for a missing codec.
///
/// The application uses this descriptor instead of matching or translating the raw hint string.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MissingCodecKind {
    HeicDecode,
    /// The codec registry's legacy, platform-independent HEIC guidance.
    /// This is distinct from the Library's OS-specific HeicDecode presentation.
    HeicDecodeRegistry,
    AvifDecode,
    JxlDecode,
    WebpDecode,
    WebpExport,
    /// A caller supplied guidance that has no stable catalog identity.
    Custom,
}

impl MissingCodecKind {
    /// Stable, language-neutral key for app-boundary tests and diagnostics.
    pub fn key(self) -> &'static str {
        match self {
            Self::HeicDecode => "heic-decode",
            Self::HeicDecodeRegistry => "heic-decode-registry",
            Self::AvifDecode => "avif-decode",
            Self::JxlDecode => "jxl-decode",
            Self::WebpDecode => "webp-decode",
            Self::WebpExport => "webp-export",
            Self::Custom => "custom",
        }
    }
}

/// Presentation-neutral detail of a codec capability.
///
/// Known variants are formatted by the app from stable keys. `Custom` and the
/// `hint` retained by `Missing` are raw provider diagnostics, never translation
/// keys. Keeping the raw hint beside a known kind preserves diagnostics without
/// making the app match or translate its English text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CodecDetail {
    AlwaysAvailable,
    Installed,
    JxlInstalled,
    AvifInstalled,
    AvifFallback,
    DngCopy,
    NotOffered,
    JxlExportNotOffered,
    HeicExportNotOffered,
    RawExportNotOffered,
    VideoOpeningNotOffered,
    VideoExportNotOffered,
    Missing {
        kind: MissingCodecKind,
        hint: String,
    },
    Custom(String),
}

impl CodecDetail {
    /// Stable key of the non-missing app-owned detail message.
    pub fn key(&self) -> &'static str {
        match self {
            Self::AlwaysAvailable => "always-available",
            Self::Installed => "installed",
            Self::JxlInstalled => "jxl-installed",
            Self::AvifInstalled => "avif-installed",
            Self::AvifFallback => "avif-fallback",
            Self::DngCopy => "dng-copy",
            Self::NotOffered => "not-offered",
            Self::JxlExportNotOffered => "jxl-export-not-offered",
            Self::HeicExportNotOffered => "heic-export-not-offered",
            Self::RawExportNotOffered => "raw-export-not-offered",
            Self::VideoOpeningNotOffered => "video-opening-not-offered",
            Self::VideoExportNotOffered => "video-export-not-offered",
            Self::Missing { kind, .. } => match kind {
                MissingCodecKind::HeicDecode => "missing-heic-decode",
                MissingCodecKind::HeicDecodeRegistry => "missing-heic-decode-registry",
                MissingCodecKind::AvifDecode => "missing-avif-decode",
                MissingCodecKind::JxlDecode => "missing-jxl-decode",
                MissingCodecKind::WebpDecode => "missing-webp-decode",
                MissingCodecKind::WebpExport => "missing-webp-export",
                MissingCodecKind::Custom => "missing-custom",
            },
            Self::Custom(_) => "custom",
        }
    }

    /// Whether there is no detail to display. Known guidance is never empty,
    /// even when its retained raw diagnostic is empty.
    pub fn is_empty(&self) -> bool {
        match self {
            Self::Custom(hint) => hint.is_empty(),
            Self::Missing {
                kind: MissingCodecKind::Custom,
                hint,
            } => hint.is_empty(),
            _ => false,
        }
    }

    /// The unstructured provider diagnostic, if this detail has one.
    pub fn raw_hint(&self) -> Option<&str> {
        match self {
            Self::Missing { hint, .. } | Self::Custom(hint) => Some(hint),
            _ => None,
        }
    }
}

impl From<String> for CodecDetail {
    fn from(hint: String) -> Self {
        Self::Custom(hint)
    }
}

impl From<&str> for CodecDetail {
    fn from(hint: &str) -> Self {
        Self::Custom(hint.to_string())
    }
}

/// A stable identity for an app-owned provider label.
///
/// `None` on [`CodecCapability::provider_kind`] means that the raw provider
/// string is the display value. `Bundled` carries the technical library name
/// separately so the app can pass it as a raw named argument.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CodecProviderKind {
    BuiltIn,
    OriginalFileCopy,
    Bundled(&'static str),
}

impl CodecProviderKind {
    /// Stable, language-neutral key for app-boundary diagnostics.
    pub fn key(self) -> &'static str {
        match self {
            Self::BuiltIn => "built-in",
            Self::OriginalFileCopy => "original-file-copy",
            Self::Bundled(_) => "bundled",
        }
    }
}

/// The provider of one operation for one format.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodecCapability {
    pub status: CodecAvailability,
    /// Raw provider/library name and version, retained for diagnostics and
    /// custom display. Known app-owned labels use `provider_kind` instead.
    pub provider: String,
    /// Neutral identity of an app-owned provider label, if it has one.
    pub provider_kind: Option<CodecProviderKind>,
    /// Neutral display detail and, where applicable, its raw diagnostic.
    pub detail: CodecDetail,
}

impl CodecCapability {
    pub fn new(
        status: CodecAvailability,
        provider: impl Into<String>,
        detail: impl Into<CodecDetail>,
    ) -> Self {
        Self {
            status,
            provider: provider.into(),
            provider_kind: None,
            detail: detail.into(),
        }
    }

    pub fn built_in(provider: impl Into<String>) -> Self {
        Self::new(
            CodecAvailability::BuiltIn,
            provider,
            CodecDetail::AlwaysAvailable,
        )
    }

    /// Attach the stable identity of an app-owned provider label while keeping
    /// the original raw provider string for diagnostics.
    pub fn with_provider_kind(mut self, kind: CodecProviderKind) -> Self {
        self.provider_kind = Some(kind);
        self
    }

    pub fn missing(
        provider: impl Into<String>,
        kind: MissingCodecKind,
        hint: impl Into<String>,
    ) -> Self {
        Self::new(
            CodecAvailability::Missing,
            provider,
            CodecDetail::Missing {
                kind,
                hint: hint.into(),
            },
        )
    }

    pub fn not_offered() -> Self {
        Self::new(CodecAvailability::NotOffered, "—", CodecDetail::NotOffered)
    }

    pub fn is_usable(&self) -> bool {
        self.status.is_usable()
    }
}

/// Opening and exporting providers of one image format.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodecInfo {
    pub format: ImageFormat,
    pub opening: CodecCapability,
    pub exporting: CodecCapability,
}

/// A required codec provider is not installed or cannot handle the operation.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("Cannot {operation} {format} with {provider}: {hint}")]
pub struct MissingCodec {
    pub format: ImageFormat,
    pub operation: CodecOperation,
    pub provider: String,
    /// The original diagnostic or guidance, retained for logs and unstructured display.
    pub hint: String,
    /// The stable identity used to localize app-owned recovery guidance.
    pub kind: MissingCodecKind,
}

impl MissingCodec {
    pub fn new(
        format: ImageFormat,
        operation: CodecOperation,
        provider: impl Into<String>,
        hint: impl Into<String>,
    ) -> Self {
        Self {
            format,
            operation,
            provider: provider.into(),
            hint: hint.into(),
            kind: MissingCodecKind::Custom,
        }
    }

    /// Attach the stable identity of app-owned recovery guidance.
    pub fn with_kind(mut self, kind: MissingCodecKind) -> Self {
        self.kind = kind;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn availability_distinguishes_fallback_from_missing() {
        assert!(CodecAvailability::BuiltIn.is_usable());
        assert!(CodecAvailability::Available.is_usable());
        assert!(CodecAvailability::Fallback.is_usable());
        assert!(!CodecAvailability::NotOffered.is_usable());
        assert!(!CodecAvailability::Missing.is_usable());
        assert_eq!(CodecAvailability::Fallback.name(), "Compatibility fallback");
        assert_eq!(CodecAvailability::Fallback.key(), "fallback");
        assert_eq!(CodecOperation::Open.key(), "opening");
        assert_eq!(CodecOperation::Export.key(), "exporting");
    }

    #[test]
    fn capability_details_are_neutral_and_keep_custom_hints_raw() {
        let built_in = CodecCapability::built_in("test");
        assert_eq!(built_in.detail, CodecDetail::AlwaysAvailable);
        assert_eq!(built_in.detail.key(), "always-available");
        assert!(!built_in.detail.is_empty());
        assert_eq!(built_in.provider_kind, None);

        let labeled = CodecCapability::built_in("raw provider name")
            .with_provider_kind(CodecProviderKind::BuiltIn);
        assert_eq!(labeled.provider_kind, Some(CodecProviderKind::BuiltIn));
        assert_eq!(labeled.provider, "raw provider name");
        assert_eq!(CodecProviderKind::Bundled("rav1e").key(), "bundled");

        let custom = CodecCapability::new(
            CodecAvailability::Available,
            "test",
            "raw provider diagnostic",
        );
        assert_eq!(
            custom.detail,
            CodecDetail::Custom("raw provider diagnostic".to_string())
        );
        assert_eq!(custom.detail.raw_hint(), Some("raw provider diagnostic"));

        let missing = CodecCapability::missing(
            "libwebp",
            MissingCodecKind::WebpDecode,
            "raw library diagnostic",
        );
        assert_eq!(
            missing.detail,
            CodecDetail::Missing {
                kind: MissingCodecKind::WebpDecode,
                hint: "raw library diagnostic".to_string(),
            }
        );
        assert_eq!(missing.detail.key(), "missing-webp-decode");
        assert_eq!(missing.detail.raw_hint(), Some("raw library diagnostic"));
    }

    #[test]
    fn missing_codec_keeps_operation_and_guidance() {
        let error = MissingCodec::new(
            ImageFormat::Avif,
            CodecOperation::Open,
            "libheif with AV1",
            "Install the AV1 decoder and restart",
        );
        assert_eq!(error.kind, MissingCodecKind::Custom);
        let error = error.with_kind(MissingCodecKind::AvifDecode);
        assert_eq!(error.kind, MissingCodecKind::AvifDecode);
        let message = error.to_string();
        assert!(message.contains("open avif"), "{message}");
        assert!(message.contains("libheif with AV1"), "{message}");
        assert!(message.contains("Install the AV1 decoder"), "{message}");
    }
}
