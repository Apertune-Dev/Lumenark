//! Export presets — named combinations of format, quality, size, and color space.

use lumenark_core::{ColorSpace, ImageFormat, OutputSharpening, ResizeTarget, SharpenPreset};
use lumenark_image::BitDepth;

use crate::export::OverwritePolicy;

/// A named export configuration for common use cases.
#[derive(Debug, Clone, PartialEq)]
pub struct ExportPreset {
    /// Display name, e.g. "Instagram".
    pub name: &'static str,
    /// Short description of the intended use.
    pub description: &'static str,
    /// File format to encode to.
    pub format: ImageFormat,
    /// JPEG quality (1–100). Ignored for non-JPEG formats.
    pub jpeg_quality: u8,
    /// Bit depth for PNG/TIFF. Ignored for JPEG/WebP.
    pub bit_depth: BitDepth,
    /// Target color space.
    pub color_space: ColorSpace,
    /// Optional resize applied before encoding.
    pub resize: Option<ResizeTarget>,
    /// Optional output sharpening applied after resizing, before encoding.
    pub output_sharpening: Option<OutputSharpening>,
    /// Default policy when the destination file exists.
    pub overwrite_policy: OverwritePolicy,
}

impl ExportPreset {
    /// File extension for this preset's format.
    pub fn extension(&self) -> &'static str {
        self.format.as_str()
    }
}

/// All built-in export presets.
pub fn builtin_presets() -> Vec<ExportPreset> {
    vec![
        ExportPreset {
            name: "Original",
            description: "Full resolution, minimal compression",
            format: ImageFormat::Tiff,
            jpeg_quality: 95,
            bit_depth: BitDepth::Sixteen,
            color_space: ColorSpace::ProPhotoRgb,
            resize: None,
            output_sharpening: None,
            overwrite_policy: OverwritePolicy::Rename,
        },
        ExportPreset {
            name: "Instagram",
            description: "1080px JPEG, optimized for social media",
            format: ImageFormat::Jpeg,
            jpeg_quality: 80,
            bit_depth: BitDepth::Eight,
            color_space: ColorSpace::Srgb,
            resize: Some(ResizeTarget::LongEdge(1080)),
            output_sharpening: Some(OutputSharpening {
                preset: SharpenPreset::Screen,
                amount: 25.0,
            }),
            overwrite_policy: OverwritePolicy::Rename,
        },
        ExportPreset {
            name: "Web",
            description: "2048px JPEG for web galleries",
            format: ImageFormat::Jpeg,
            jpeg_quality: 85,
            bit_depth: BitDepth::Eight,
            color_space: ColorSpace::Srgb,
            resize: Some(ResizeTarget::LongEdge(2048)),
            output_sharpening: Some(OutputSharpening {
                preset: SharpenPreset::Screen,
                amount: 30.0,
            }),
            overwrite_policy: OverwritePolicy::Rename,
        },
        ExportPreset {
            name: "Web (WebP)",
            description: "2048px lossless WebP for modern browsers",
            format: ImageFormat::Webp,
            jpeg_quality: 85,
            bit_depth: BitDepth::Eight,
            color_space: ColorSpace::Srgb,
            resize: Some(ResizeTarget::LongEdge(2048)),
            output_sharpening: Some(OutputSharpening {
                preset: SharpenPreset::Screen,
                amount: 30.0,
            }),
            overwrite_policy: OverwritePolicy::Rename,
        },
        ExportPreset {
            name: "Print",
            description: "Full-resolution 16-bit TIFF in Adobe RGB",
            format: ImageFormat::Tiff,
            jpeg_quality: 95,
            bit_depth: BitDepth::Sixteen,
            color_space: ColorSpace::AdobeRgb,
            resize: None,
            output_sharpening: Some(OutputSharpening {
                preset: SharpenPreset::PrintGlossy,
                amount: 40.0,
            }),
            overwrite_policy: OverwritePolicy::Rename,
        },
        ExportPreset {
            name: "Print (JPEG)",
            description: "Full-resolution JPEG q95 in Adobe RGB",
            format: ImageFormat::Jpeg,
            jpeg_quality: 95,
            bit_depth: BitDepth::Eight,
            color_space: ColorSpace::AdobeRgb,
            resize: None,
            output_sharpening: Some(OutputSharpening {
                preset: SharpenPreset::PrintGlossy,
                amount: 40.0,
            }),
            overwrite_policy: OverwritePolicy::Rename,
        },
        ExportPreset {
            name: "Email",
            description: "1024px JPEG for sharing",
            format: ImageFormat::Jpeg,
            jpeg_quality: 75,
            bit_depth: BitDepth::Eight,
            color_space: ColorSpace::Srgb,
            resize: Some(ResizeTarget::LongEdge(1024)),
            output_sharpening: Some(OutputSharpening {
                preset: SharpenPreset::Screen,
                amount: 25.0,
            }),
            overwrite_policy: OverwritePolicy::Rename,
        },
        ExportPreset {
            name: "DNG (Archive)",
            description: "Copy the original RAW file as DNG",
            format: ImageFormat::Dng,
            jpeg_quality: 95,
            bit_depth: BitDepth::Sixteen,
            color_space: ColorSpace::ProPhotoRgb,
            resize: None,
            output_sharpening: None,
            overwrite_policy: OverwritePolicy::Rename,
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_builtin_presets_are_unique() {
        let presets = builtin_presets();
        let names: std::collections::HashSet<_> = presets.iter().map(|p| p.name).collect();
        assert_eq!(names.len(), presets.len(), "preset names must be unique");
    }

    #[test]
    fn test_instagram_preset() {
        let presets = builtin_presets();
        let instagram = presets.iter().find(|p| p.name == "Instagram").unwrap();
        assert_eq!(instagram.format, ImageFormat::Jpeg);
        assert_eq!(instagram.jpeg_quality, 80);
        assert_eq!(instagram.resize, Some(ResizeTarget::LongEdge(1080)));
        assert_eq!(instagram.color_space, ColorSpace::Srgb);
    }

    #[test]
    fn test_webp_preset() {
        let presets = builtin_presets();
        let webp = presets.iter().find(|p| p.name == "Web (WebP)").unwrap();
        assert_eq!(webp.format, ImageFormat::Webp);
        assert!(webp.format.is_exportable());
    }

    #[test]
    fn test_dng_preset() {
        let presets = builtin_presets();
        let dng = presets.iter().find(|p| p.name == "DNG (Archive)").unwrap();
        assert_eq!(dng.format, ImageFormat::Dng);
        assert!(dng.format.is_exportable());
    }

    #[test]
    fn test_all_preset_formats_are_exportable() {
        for preset in builtin_presets() {
            assert!(
                preset.format.is_exportable(),
                "preset '{}' uses non-exportable format {:?}",
                preset.name,
                preset.format
            );
        }
    }

    #[test]
    fn test_output_sharpening_presets() {
        let presets = builtin_presets();
        let sharpening = |name: &str| {
            presets
                .iter()
                .find(|p| p.name == name)
                .unwrap()
                .output_sharpening
        };
        // Full-resolution and RAW-copy exports are not sharpened.
        assert_eq!(sharpening("Original"), None);
        assert_eq!(sharpening("DNG (Archive)"), None);
        // Resized for screen presets sharpen for screen.
        assert_eq!(
            sharpening("Instagram"),
            Some(OutputSharpening {
                preset: SharpenPreset::Screen,
                amount: 25.0,
            })
        );
        assert_eq!(
            sharpening("Web"),
            Some(OutputSharpening {
                preset: SharpenPreset::Screen,
                amount: 30.0,
            })
        );
        // Print presets sharpen for glossy paper.
        assert_eq!(
            sharpening("Print"),
            Some(OutputSharpening {
                preset: SharpenPreset::PrintGlossy,
                amount: 40.0,
            })
        );
        assert_eq!(
            sharpening("Print (JPEG)"),
            Some(OutputSharpening {
                preset: SharpenPreset::PrintGlossy,
                amount: 40.0,
            })
        );
    }
}
