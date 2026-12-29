//! The provider of every supported format, and whether opening and exporting can run (ADR-048).
//!
//! JPEG, PNG, TIFF, and RAW decoding are built in. HEIC, AVIF, WebP, and standalone JPEG XL use
//! the libraries installed on the system; only AVIF export keeps a bundled compatibility
//! fallback. Apple ProRAW stays inside `flashraw`, independently of standalone JPEG XL.

use lumenark_core::{
    CodecAvailability, CodecCapability, CodecDetail, CodecInfo, CodecProviderKind, ImageFormat,
    MissingCodecKind,
};

use crate::{jxl, webp};

fn built_in(provider: &str) -> CodecCapability {
    CodecCapability::built_in(provider)
}

fn built_in_label(provider: &str) -> CodecCapability {
    CodecCapability::built_in(provider).with_provider_kind(CodecProviderKind::BuiltIn)
}

fn installed(provider: String, detail: CodecDetail) -> CodecCapability {
    CodecCapability::new(CodecAvailability::Available, provider, detail)
}

fn missing(provider: &str, kind: MissingCodecKind, hint: &str) -> CodecCapability {
    CodecCapability::missing(provider, kind, hint)
}

fn not_offered(detail: CodecDetail) -> CodecCapability {
    CodecCapability::new(CodecAvailability::NotOffered, "—", detail)
}

/// Opening and exporting availability of every format, for the Settings Codecs page and for
/// export format choices. Opening and exporting are reported independently.
pub fn codec_registry() -> Vec<CodecInfo> {
    let heif = lumenark_heif::libheif_status();
    let heif_version = format!("libheif {}", heif.version);
    let webp = webp::status();
    let jxl = jxl::status();

    let mut rows = vec![
        CodecInfo {
            format: ImageFormat::Jpeg,
            opening: built_in_label("Built in"),
            exporting: built_in_label("Built in"),
        },
        CodecInfo {
            format: ImageFormat::Png,
            opening: built_in_label("Built in"),
            exporting: built_in_label("Built in"),
        },
        CodecInfo {
            format: ImageFormat::Tiff,
            opening: built_in_label("Built in"),
            exporting: built_in_label("Built in"),
        },
        CodecInfo {
            format: ImageFormat::Webp,
            opening: if webp.decode {
                installed(format!("libwebp {}", webp.version), CodecDetail::Installed)
            } else {
                missing(
                    "libwebp",
                    MissingCodecKind::WebpDecode,
                    webp::DECODE_MISSING,
                )
            },
            exporting: if webp.encode {
                installed(
                    format!("libwebp {} + libwebpmux {}", webp.version, webp.mux_version),
                    CodecDetail::Installed,
                )
            } else if webp.installed {
                missing(
                    "libwebpmux",
                    MissingCodecKind::WebpExport,
                    webp::EXPORT_MISSING,
                )
            } else {
                missing(
                    "libwebp and libwebpmux",
                    MissingCodecKind::WebpExport,
                    webp::EXPORT_MISSING,
                )
            },
        },
        CodecInfo {
            format: ImageFormat::Jxl,
            opening: if jxl.installed {
                installed(format!("libjxl {}", jxl.version), CodecDetail::JxlInstalled)
            } else {
                missing("libjxl", MissingCodecKind::JxlDecode, jxl::DECODE_MISSING)
            },
            exporting: not_offered(CodecDetail::JxlExportNotOffered),
        },
        CodecInfo {
            format: ImageFormat::Avif,
            opening: if heif.avif_decode {
                installed(heif_version.clone(), CodecDetail::Installed)
            } else {
                missing(
                    "libheif with an AV1 decoder",
                    MissingCodecKind::AvifDecode,
                    lumenark_heif::AVIF_DECODE_MISSING,
                )
            },
            exporting: if heif.avif_encode {
                installed(heif_version.clone(), CodecDetail::AvifInstalled)
            } else {
                CodecCapability::new(
                    CodecAvailability::Fallback,
                    "Bundled rav1e",
                    CodecDetail::AvifFallback,
                )
                .with_provider_kind(CodecProviderKind::Bundled("rav1e"))
            },
        },
        CodecInfo {
            format: ImageFormat::Heic,
            opening: if heif.heic_decode {
                installed(heif_version, CodecDetail::Installed)
            } else {
                missing(
                    "libheif with an HEVC decoder",
                    MissingCodecKind::HeicDecodeRegistry,
                    lumenark_heif::HEIC_DECODE_MISSING,
                )
            },
            exporting: not_offered(CodecDetail::HeicExportNotOffered),
        },
    ];

    // RAW decoding is built in, including the JPEG XL inside Apple ProRAW.
    for format in [
        ImageFormat::Cr2,
        ImageFormat::Cr3,
        ImageFormat::Nef,
        ImageFormat::Arw,
        ImageFormat::Dng,
        ImageFormat::Raf,
        ImageFormat::Nrw,
        ImageFormat::Srw,
        ImageFormat::Orf,
        ImageFormat::Rw2,
        ImageFormat::Pef,
    ] {
        let exporting = if format == ImageFormat::Dng {
            CodecCapability::new(
                CodecAvailability::BuiltIn,
                "Original file copy",
                CodecDetail::DngCopy,
            )
            .with_provider_kind(CodecProviderKind::OriginalFileCopy)
        } else {
            not_offered(CodecDetail::RawExportNotOffered)
        };
        rows.push(CodecInfo {
            format,
            opening: built_in("flashraw"),
            exporting,
        });
    }
    rows.push(CodecInfo {
        format: ImageFormat::Video,
        opening: not_offered(CodecDetail::VideoOpeningNotOffered),
        exporting: not_offered(CodecDetail::VideoExportNotOffered),
    });
    rows
}

/// Forget everything known about system codecs, so the next query loads the libraries again.
/// Call this after the user installs a codec, and invalidate the affected thumbnails.
pub fn rescan_codecs() {
    lumenark_heif::rescan_libheif();
    webp::rescan();
    jxl::rescan();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(format: ImageFormat) -> CodecInfo {
        codec_registry()
            .into_iter()
            .find(|row| row.format == format)
            .unwrap()
    }

    #[test]
    fn every_format_has_independent_open_and_export_status() {
        let rows = codec_registry();
        assert_eq!(rows.len(), 19);
        for row in &rows {
            // The two operations are always reported separately.
            let _ = (row.opening.status, row.exporting.status);
        }
        assert_eq!(
            row(ImageFormat::Jxl).exporting.status,
            CodecAvailability::NotOffered
        );
        assert_eq!(
            row(ImageFormat::Heic).exporting.status,
            CodecAvailability::NotOffered
        );
        assert_eq!(
            row(ImageFormat::Video).opening.status,
            CodecAvailability::NotOffered
        );
        assert_eq!(
            row(ImageFormat::Cr2).exporting.status,
            CodecAvailability::NotOffered
        );
        assert_eq!(
            row(ImageFormat::Dng).exporting.status,
            CodecAvailability::BuiltIn
        );
    }

    #[test]
    fn built_in_formats_never_become_missing() {
        for format in [
            ImageFormat::Jpeg,
            ImageFormat::Png,
            ImageFormat::Tiff,
            ImageFormat::Cr2,
            ImageFormat::Cr3,
            ImageFormat::Nef,
            ImageFormat::Arw,
            ImageFormat::Dng,
            ImageFormat::Raf,
            ImageFormat::Nrw,
            ImageFormat::Srw,
            ImageFormat::Orf,
            ImageFormat::Rw2,
            ImageFormat::Pef,
        ] {
            assert_eq!(
                row(format).opening.status,
                CodecAvailability::BuiltIn,
                "{format:?}"
            );
        }
    }

    #[test]
    fn avif_export_is_never_missing_because_of_the_fallback() {
        // The bundled encoder always exists, so export is installed or a fallback, never missing.
        let status = row(ImageFormat::Avif).exporting.status;
        assert!(
            matches!(
                status,
                CodecAvailability::Available | CodecAvailability::Fallback
            ),
            "{status:?}"
        );
        assert_ne!(status, CodecAvailability::Missing);
        assert_ne!(CodecAvailability::Fallback, CodecAvailability::Missing);
    }

    #[test]
    fn system_formats_report_installed_or_missing_with_guidance() {
        for format in [
            ImageFormat::Heic,
            ImageFormat::Avif,
            ImageFormat::Webp,
            ImageFormat::Jxl,
        ] {
            let opening = row(format).opening;
            assert!(
                matches!(
                    opening.status,
                    CodecAvailability::Available | CodecAvailability::Missing
                ),
                "{format:?}: {:?}",
                opening.status
            );
            if opening.status == CodecAvailability::Missing {
                assert!(!opening.detail.is_empty(), "{format:?} needs guidance");
            }
        }
        // WebP export distinguishes a missing mux library from a missing encoder.
        let webp = row(ImageFormat::Webp).exporting;
        assert!(
            matches!(
                webp.status,
                CodecAvailability::Available | CodecAvailability::Missing
            ),
            "{:?}",
            webp.status
        );
    }

    #[test]
    fn rescan_keeps_the_registry_consistent() {
        rescan_codecs();
        let rows = codec_registry();
        assert_eq!(rows.len(), 19);
        assert_eq!(
            row(ImageFormat::Jpeg).opening.status,
            CodecAvailability::BuiltIn
        );
    }

    #[test]
    fn every_capability_has_a_presentable_provider_and_status() {
        for row in codec_registry() {
            for capability in [&row.opening, &row.exporting] {
                // The provider name is never empty; "—" marks not-offered.
                assert!(
                    !capability.provider.is_empty(),
                    "{:?} has an empty provider",
                    row.format
                );
                // The status has a stable app-boundary key.
                assert!(
                    !capability.status.key().is_empty(),
                    "{:?} has an empty status key",
                    row.format
                );
                // Missing and fallback states carry guidance for the user.
                if matches!(
                    capability.status,
                    CodecAvailability::Missing | CodecAvailability::Fallback
                ) {
                    assert!(
                        !capability.detail.is_empty(),
                        "{:?} {:?} needs guidance",
                        row.format,
                        capability.status
                    );
                }
                // Not-offered states explain why.
                if capability.status == CodecAvailability::NotOffered {
                    assert!(
                        !capability.detail.is_empty(),
                        "{:?} not-offered needs an explanation",
                        row.format
                    );
                }
            }
        }
    }

    #[test]
    fn built_in_capabilities_have_neutral_details() {
        for row in codec_registry() {
            for capability in [&row.opening, &row.exporting] {
                if capability.status == CodecAvailability::BuiltIn {
                    assert!(
                        matches!(
                            capability.detail,
                            CodecDetail::AlwaysAvailable | CodecDetail::DngCopy
                        ),
                        "{:?} built-in has unexpected detail: {:?}",
                        row.format,
                        capability.detail
                    );
                }
            }
        }
    }

    #[test]
    fn provider_labels_keep_library_names_raw() {
        assert_eq!(
            row(ImageFormat::Jpeg).opening.provider_kind,
            Some(CodecProviderKind::BuiltIn)
        );
        let raw = row(ImageFormat::Cr2);
        assert_eq!(raw.opening.provider, "flashraw");
        assert_eq!(raw.opening.provider_kind, None);
        assert_eq!(
            row(ImageFormat::Dng).exporting.provider_kind,
            Some(CodecProviderKind::OriginalFileCopy)
        );
        let avif = row(ImageFormat::Avif).exporting;
        if avif.status == CodecAvailability::Fallback {
            assert_eq!(
                avif.provider_kind,
                Some(CodecProviderKind::Bundled("rav1e"))
            );
        } else {
            assert_eq!(avif.provider_kind, None);
        }
    }

    #[test]
    fn missing_capabilities_keep_stable_kinds_and_raw_diagnostics() {
        for row in codec_registry() {
            for capability in [&row.opening, &row.exporting] {
                if let CodecDetail::Missing { kind, hint } = &capability.detail {
                    assert_ne!(*kind, MissingCodecKind::Custom, "{:?}", row.format);
                    assert!(!hint.is_empty(), "{:?} has an empty raw hint", row.format);
                    assert!(!capability.detail.key().is_empty());
                }
            }
        }
        assert_eq!(
            row(ImageFormat::Jxl).exporting.detail,
            CodecDetail::JxlExportNotOffered
        );
        assert_eq!(
            row(ImageFormat::Video).opening.detail,
            CodecDetail::VideoOpeningNotOffered
        );
    }
}
