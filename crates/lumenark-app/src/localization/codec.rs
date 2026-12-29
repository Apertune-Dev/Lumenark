//! App-boundary formatting for neutral codec capabilities and guidance.
//!
//! Capability crates retain raw provider names and diagnostics. This module
//! maps their stable kinds to registered app messages; it never compares or
//! translates an English hint string.

use lumenark_core::{
    CodecAvailability, CodecCapability, CodecDetail, CodecOperation, CodecProviderKind,
    MissingCodec, MissingCodecKind,
};

use super::{Localizer, MessageArgs, MessageId, TECHNICAL_DETAILS};

/// Format an availability from its stable domain key.
pub(crate) fn codec_availability_text(
    localization: &Localizer,
    status: CodecAvailability,
) -> String {
    let args = MessageArgs::new().with("status", status.key());
    localization.format(MessageId::CodecAvailability, &args)
}

/// Format an opening/exporting label from its stable domain key.
pub(crate) fn codec_operation_text(localization: &Localizer, operation: CodecOperation) -> String {
    let args = MessageArgs::new().with("operation", operation.key());
    localization.format(MessageId::CodecOperation, &args)
}

/// Format a provider label without translating raw library names or versions.
/// Known app-owned labels use their neutral kind; `Bundled` passes the technical
/// library name as a raw named argument.
pub(crate) fn codec_provider_text(
    localization: &Localizer,
    capability: &CodecCapability,
) -> String {
    match capability.provider_kind {
        Some(CodecProviderKind::BuiltIn) => localization.text(MessageId::CodecProviderBuiltIn),
        Some(CodecProviderKind::OriginalFileCopy) => {
            localization.text(MessageId::CodecProviderOriginalFileCopy)
        }
        Some(CodecProviderKind::Bundled(provider)) => {
            let args = MessageArgs::new().with("provider", provider);
            localization.format(MessageId::CodecProviderBundled, &args)
        }
        None => capability.provider.clone(),
    }
}

/// Format a capability detail in the active catalog.
///
/// Known non-missing details use the complete `codec-detail` select message.
/// Missing guidance reuses the existing `MissingCodecKind` mapping below.
/// A plain `Custom` value is a raw provider diagnostic and stays byte-identical.
pub(crate) fn codec_detail_text(localization: &Localizer, detail: &CodecDetail) -> String {
    match detail {
        CodecDetail::Custom(hint) => hint.clone(),
        CodecDetail::Missing { kind, hint } => missing_codec_kind_text(*kind, hint, localization),
        _ => {
            let args = MessageArgs::new().with("detail", detail.key());
            localization.format(MessageId::CodecDetail, &args)
        }
    }
}

/// Format recovery guidance from the stable identity carried by a missing codec.
pub(crate) fn missing_codec_hint(missing: &MissingCodec, localization: &Localizer) -> String {
    missing_codec_kind_text(missing.kind, &missing.hint, localization)
}

/// Format Export's missing-codec hover without changing its legacy English.
///
/// Known kinds delegate to the shared mapper, whose OS variants match the
/// provider diagnostics. Export historically showed a Custom hint verbatim,
/// without the Library's technical-details wrapper, so that exception is explicit.
pub(crate) fn missing_codec_hint_for_export(
    missing: &MissingCodec,
    localization: &Localizer,
) -> String {
    match missing.kind {
        MissingCodecKind::Custom => missing.hint.clone(),
        _ => missing_codec_hint(missing, localization),
    }
}

/// The single app-boundary mapping for all missing-codec guidance consumers.
fn missing_codec_kind_text(
    kind: MissingCodecKind,
    raw_hint: &str,
    localization: &Localizer,
) -> String {
    let id = match kind {
        MissingCodecKind::HeicDecode => MessageId::LibraryMissingCodecHeic,
        MissingCodecKind::HeicDecodeRegistry => {
            // The registry's legacy hint was deliberately not OS-specific.
            return localization.text(MessageId::CodecMissingHeicRegistry);
        }
        MissingCodecKind::AvifDecode => MessageId::LibraryMissingCodecAvif,
        MissingCodecKind::JxlDecode => MessageId::LibraryMissingCodecJxl,
        MissingCodecKind::WebpDecode => MessageId::LibraryMissingCodecWebpDecode,
        MissingCodecKind::WebpExport => MessageId::LibraryMissingCodecWebpExport,
        MissingCodecKind::Custom => {
            let args = MessageArgs::new().with(TECHNICAL_DETAILS, raw_hint);
            return localization.format(MessageId::TechnicalDetails, &args);
        }
    };
    let os = match std::env::consts::OS {
        "linux" => "linux",
        "windows" => "windows",
        "macos" => "macos",
        _ => "other",
    };
    let args = MessageArgs::new().with("os", os);
    localization.format(id, &args)
}

#[cfg(test)]
mod tests {
    use super::*;
    use lumenark_core::ImageFormat;

    const LEGACY_HEIC: &str = "HEIC photos need libheif with a decoder for HEVC. On Fedora, install libheif-freeworld from RPM Fusion; on Ubuntu and Debian, libheif1 and libheif-plugin-libde265. Then restart the app";

    #[test]
    fn availability_and_operation_labels_preserve_exact_english() {
        let localization = Localizer::bootstrap();
        for (status, expected) in [
            (CodecAvailability::BuiltIn, "Built in"),
            (CodecAvailability::Available, "Installed"),
            (CodecAvailability::Fallback, "Compatibility fallback"),
            (CodecAvailability::NotOffered, "Not offered"),
            (CodecAvailability::Missing, "Missing"),
        ] {
            assert_eq!(codec_availability_text(&localization, status), expected);
        }
        assert_eq!(
            codec_operation_text(&localization, CodecOperation::Open),
            "Opening"
        );
        assert_eq!(
            codec_operation_text(&localization, CodecOperation::Export),
            "Exporting"
        );
    }

    #[test]
    fn provider_labels_use_neutral_kinds_and_keep_raw_technical_values() {
        let localization = Localizer::bootstrap();
        let built_in = CodecCapability::built_in("raw provider name")
            .with_provider_kind(CodecProviderKind::BuiltIn);
        assert_eq!(codec_provider_text(&localization, &built_in), "Built in");
        assert_eq!(built_in.provider, "raw provider name");

        let copy = CodecCapability::new(
            CodecAvailability::BuiltIn,
            "Original file copy",
            CodecDetail::DngCopy,
        )
        .with_provider_kind(CodecProviderKind::OriginalFileCopy);
        assert_eq!(
            codec_provider_text(&localization, &copy),
            "Original file copy"
        );

        let bundled = CodecCapability::new(
            CodecAvailability::Fallback,
            "Bundled rav1e",
            CodecDetail::AvifFallback,
        )
        .with_provider_kind(CodecProviderKind::Bundled("rav1e"));
        assert_eq!(
            codec_provider_text(&localization, &bundled),
            "Bundled rav1e"
        );

        let flashraw = CodecCapability::built_in("flashraw");
        assert_eq!(codec_provider_text(&localization, &flashraw), "flashraw");
        let library = CodecCapability::new(
            CodecAvailability::Available,
            "libwebp 1.2.3",
            CodecDetail::Installed,
        );
        assert_eq!(
            codec_provider_text(&localization, &library),
            "libwebp 1.2.3"
        );
    }

    #[test]
    fn known_details_preserve_exact_english() {
        let localization = Localizer::bootstrap();
        for (detail, expected) in [
            (CodecDetail::AlwaysAvailable, "Always available"),
            (CodecDetail::Installed, "Installed"),
            (
                CodecDetail::JxlInstalled,
                "Installed. Animation, CMYK, and spot colors are not supported",
            ),
            (
                CodecDetail::AvifInstalled,
                "Installed. 10-bit HDR export uses the bundled encoder",
            ),
            (
                CodecDetail::AvifFallback,
                "Compatibility fallback: no system AV1 encoder was found. 10-bit HDR export always uses the bundled encoder",
            ),
            (CodecDetail::DngCopy, "DNG export copies the original file"),
            (CodecDetail::NotOffered, "This operation is not offered"),
            (
                CodecDetail::JxlExportNotOffered,
                "JPEG XL export is not offered",
            ),
            (
                CodecDetail::HeicExportNotOffered,
                "HEIC export is not offered",
            ),
            (
                CodecDetail::RawExportNotOffered,
                "RAW export is not offered; export to JPEG, PNG, TIFF, WebP, or AVIF",
            ),
            (
                CodecDetail::VideoOpeningNotOffered,
                "Videos are kept next to photos; other programs play them",
            ),
            (
                CodecDetail::VideoExportNotOffered,
                "Video export is not offered",
            ),
        ] {
            assert_eq!(codec_detail_text(&localization, &detail), expected);
        }
    }

    #[test]
    fn missing_details_use_the_shared_kind_mapping_not_the_raw_hint() {
        let localization = Localizer::bootstrap();
        let detail = CodecDetail::Missing {
            kind: MissingCodecKind::WebpExport,
            hint: "raw hint that must not be matched".to_string(),
        };
        let missing = MissingCodec::new(
            ImageFormat::Webp,
            CodecOperation::Export,
            "libwebp and libwebpmux",
            "raw hint that must not be matched",
        )
        .with_kind(MissingCodecKind::WebpExport);
        let rendered = codec_detail_text(&localization, &detail);
        assert_eq!(rendered, missing_codec_hint(&missing, &localization));
        assert_ne!(rendered, "raw hint that must not be matched");
    }

    #[test]
    fn export_guidance_preserves_custom_and_os_specific_decoder_bytes() {
        let localization = Localizer::bootstrap();
        let custom = MissingCodec::new(
            ImageFormat::Avif,
            CodecOperation::Open,
            "provider",
            "raw diagnostic",
        );
        assert_eq!(
            missing_codec_hint_for_export(&custom, &localization),
            "raw diagnostic"
        );
        // The shared Library mapping intentionally retains its own Custom wrapper.
        assert_eq!(
            missing_codec_hint(&custom, &localization),
            "Technical details: raw diagnostic"
        );

        // Linux, Windows, and fallback platforms use these exact provider
        // MissingDecoder bytes. macOS retains the shared mapping for this kind.
        let expected = match std::env::consts::OS {
            "linux" => LEGACY_HEIC,
            "windows" => {
                "HEIC photos need “HEIF Image Extensions” and “HEVC Video Extensions” from the Microsoft Store. Then restart the app"
            }
            "macos" => "HEIC photos need a system HEVC decoder. Then restart the app",
            _ => "HEIC photos cannot be opened on this system",
        };
        let heic = MissingCodec::new(
            ImageFormat::Heic,
            CodecOperation::Open,
            "the system HEIC decoder",
            expected,
        )
        .with_kind(MissingCodecKind::HeicDecode);
        let exported = missing_codec_hint_for_export(&heic, &localization);
        assert_eq!(exported, expected);
        assert_eq!(exported, missing_codec_hint(&heic, &localization));

        let webp = MissingCodec::new(
            ImageFormat::Webp,
            CodecOperation::Export,
            "libwebp and libwebpmux",
            "raw diagnostic",
        )
        .with_kind(MissingCodecKind::WebpExport);
        assert_eq!(
            missing_codec_hint_for_export(&webp, &localization),
            missing_codec_hint(&webp, &localization)
        );
    }

    #[test]
    fn registry_heic_guidance_keeps_its_legacy_bytes_on_every_os() {
        let localization = Localizer::bootstrap();
        let detail = CodecDetail::Missing {
            kind: MissingCodecKind::HeicDecodeRegistry,
            hint: "a different raw diagnostic".to_string(),
        };
        assert_eq!(codec_detail_text(&localization, &detail), LEGACY_HEIC);
        assert_eq!(
            MissingCodecKind::HeicDecodeRegistry.key(),
            "heic-decode-registry"
        );
    }

    #[test]
    fn custom_details_remain_raw_technical_values() {
        let localization = Localizer::bootstrap();
        assert_eq!(
            codec_detail_text(
                &localization,
                &CodecDetail::Custom("raw diagnostic".to_string())
            ),
            "raw diagnostic"
        );
        let missing = CodecDetail::Missing {
            kind: MissingCodecKind::Custom,
            hint: "raw diagnostic".to_string(),
        };
        assert_eq!(
            codec_detail_text(&localization, &missing),
            "Technical details: raw diagnostic"
        );
    }
}
