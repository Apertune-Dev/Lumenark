//! Export presets — named combinations of format, quality, size, and color space.

use std::path::PathBuf;

use lumenark_catalog::Catalog;
use lumenark_core::{
    ColorSpace, ExportColor, ExportMetadata, ImageFormat, OutputSharpening, ResizeTarget,
    SharpenPreset, WatermarkSettings,
};
use serde::{Deserialize, Serialize};

use crate::ServiceError;
use crate::export::{ExportDestination, OverwritePolicy};
use crate::preset_store::{Preset, PresetStore};

/// What was saved before WebP files had a quality keeps making the same files.
pub fn was_lossless() -> bool {
    true
}

/// A named export configuration for common use cases.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExportPreset {
    /// Display name, e.g. "Instagram".
    pub name: String,
    /// Short description of the intended use.
    #[serde(default)]
    pub description: String,
    /// File format to encode to.
    pub format: ImageFormat,
    /// Quality of JPEG, WebP, and AVIF files (1–100).
    pub jpeg_quality: u8,
    /// Whether WebP files keep every pixel as it is, no matter the quality.
    #[serde(default = "was_lossless")]
    pub is_lossless: bool,
    /// Whether PNG and TIFF have 16 bits per channel instead of 8.
    pub is_16_bits: bool,
    /// Whether JPEG and AVIF have highlights that are brighter than white.
    #[serde(default)]
    pub is_hdr: bool,
    /// Target color space.
    pub color_space: ExportColor,
    /// Whether to export the JPEG of RAW and JPEG pairs without edits.
    #[serde(default)]
    pub uses_camera_jpeg: bool,
    /// Optional resize applied before encoding.
    pub resize: Option<ResizeTarget>,
    /// Whether a network enlarges photos that are smaller than `resize`.
    #[serde(default)]
    pub enlarges: bool,
    /// Optional output sharpening applied after resizing, before encoding.
    pub output_sharpening: Option<OutputSharpening>,
    /// Default policy when the destination file exists.
    pub overwrite_policy: OverwritePolicy,
    /// `None` keeps the current setting, also for the ones below.
    pub metadata: Option<ExportMetadata>,
    pub watermark: Option<WatermarkSettings>,
    #[serde(default)]
    pub destination: Option<ExportDestination>,
    pub folder: Option<PathBuf>,
}

impl ExportPreset {
    /// File extension for this preset's format.
    pub fn extension(&self) -> &'static str {
        self.format.as_str()
    }

    /// Where the files go. `None` keeps the current setting.
    pub fn destination(&self) -> Option<ExportDestination> {
        // Older presets only have a folder.
        let folder = self.folder.as_ref().map(|_| ExportDestination::Folder);
        self.destination.or(folder)
    }

    /// Whether an export with the settings `current` is the same as one with this preset.
    /// `current` has all settings, and its name does not matter.
    pub fn is_used_in(&self, current: &Self) -> bool {
        let watermark = |preset: &Self| {
            let settings = preset.watermark.as_ref();
            settings.and_then(|settings| settings.active().cloned())
        };
        self.format == current.format
            && self.jpeg_quality == current.jpeg_quality
            && self.is_lossless == current.is_lossless
            && self.is_16_bits == current.is_16_bits
            && self.is_hdr == current.is_hdr
            && self.color_space == current.color_space
            && self.uses_camera_jpeg == current.uses_camera_jpeg
            && self.resize == current.resize
            && self.enlarges == current.enlarges
            && self.output_sharpening == current.output_sharpening
            && self.overwrite_policy == current.overwrite_policy
            && (self.metadata.is_none() || self.metadata == current.metadata)
            && (self.watermark.is_none() || watermark(self) == watermark(current))
            && (self.destination().is_none() || self.destination() == current.destination())
            && (self.folder.is_none() || self.folder == current.folder)
    }
}

impl Preset for ExportPreset {
    fn name(&self) -> &str {
        &self.name
    }

    fn set_name(&mut self, name: String) {
        self.name = name;
    }
}

/// The stable identity of a service-owned built-in export preset.
///
/// This is presentation metadata for frontends, not part of `ExportPreset` or
/// its serialized representation. Persisted names and automation contracts
/// therefore remain the original raw values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BuiltinExportPresetKind {
    Original,
    Instagram,
    Web,
    WebWebp,
    Print,
    PrintJpeg,
    Email,
    DngArchive,
}

impl BuiltinExportPresetKind {
    pub const ALL: [Self; 8] = [
        Self::Original,
        Self::Instagram,
        Self::Web,
        Self::WebWebp,
        Self::Print,
        Self::PrintJpeg,
        Self::Email,
        Self::DngArchive,
    ];

    /// Stable, language-neutral key for the app-owned name/description messages.
    pub fn key(self) -> &'static str {
        match self {
            Self::Original => "original",
            Self::Instagram => "instagram",
            Self::Web => "web",
            Self::WebWebp => "web-webp",
            Self::Print => "print",
            Self::PrintJpeg => "print-jpeg",
            Self::Email => "email",
            Self::DngArchive => "dng-archive",
        }
    }
}

/// A built-in preset together with its stable owner-side identity.
///
/// The inner preset is the unchanged serializable/export contract. Frontends
/// use `kind` for display text and `preset.name` for applying or persisting the
/// preset, never a translated name.
#[derive(Debug, Clone, PartialEq)]
pub struct BuiltinExportPreset {
    pub kind: BuiltinExportPresetKind,
    pub preset: ExportPreset,
}

/// The built-in preset or one of the user with this name.
pub fn find_export_preset(own: &PresetStore<ExportPreset>, name: &str) -> Option<ExportPreset> {
    let builtin = builtin_presets().into_iter().find(|p| p.name == name);
    builtin.or_else(|| own.find(name).cloned())
}

/// Rename a preset of the user, also in the projects that use it. Returns `false` if the new
/// name is taken or the preset does not exist.
pub fn rename_export_preset(
    own: &mut PresetStore<ExportPreset>,
    catalog: Option<&Catalog>,
    old_name: &str,
    new_name: &str,
) -> Result<bool, ServiceError> {
    if builtin_presets().iter().any(|p| p.name == new_name) || !own.rename(old_name, new_name) {
        return Ok(false);
    }
    own.save()?;
    if let Some(catalog) = catalog {
        catalog.rename_export_preset(old_name, new_name)?;
    }
    Ok(true)
}

fn builtin_preset_base() -> ExportPreset {
    ExportPreset {
        name: String::new(),
        description: String::new(),
        format: ImageFormat::Jpeg,
        jpeg_quality: 95,
        is_lossless: false,
        is_16_bits: false,
        is_hdr: false,
        color_space: ExportColor::default(),
        uses_camera_jpeg: false,
        resize: None,
        enlarges: false,
        output_sharpening: None,
        overwrite_policy: OverwritePolicy::Rename,
        metadata: None,
        watermark: None,
        destination: None,
        folder: None,
    }
}

/// All built-in export presets with their stable owner-side identities.
pub fn builtin_preset_descriptors() -> Vec<BuiltinExportPreset> {
    let base = builtin_preset_base();
    let builtin = |kind, preset: ExportPreset| BuiltinExportPreset { kind, preset };
    vec![
        builtin(
            BuiltinExportPresetKind::Original,
            ExportPreset {
                name: "Original".into(),
                description: "Full resolution, minimal compression".into(),
                format: ImageFormat::Tiff,
                jpeg_quality: 95,
                is_16_bits: true,
                color_space: ExportColor::Standard(ColorSpace::ProPhotoRgb),
                resize: None,
                enlarges: false,
                output_sharpening: None,
                ..base.clone()
            },
        ),
        builtin(
            BuiltinExportPresetKind::Instagram,
            ExportPreset {
                name: "Instagram".into(),
                description: "1080px JPEG, optimized for social media".into(),
                format: ImageFormat::Jpeg,
                jpeg_quality: 80,
                is_16_bits: false,
                color_space: ExportColor::Standard(ColorSpace::Srgb),
                resize: Some(ResizeTarget::LongEdge(1080)),
                enlarges: false,
                output_sharpening: Some(OutputSharpening {
                    preset: SharpenPreset::Screen,
                    amount: 25.0,
                }),
                ..base.clone()
            },
        ),
        builtin(
            BuiltinExportPresetKind::Web,
            ExportPreset {
                name: "Web".into(),
                description: "2048px JPEG for web galleries".into(),
                format: ImageFormat::Jpeg,
                jpeg_quality: 85,
                is_16_bits: false,
                color_space: ExportColor::Standard(ColorSpace::Srgb),
                resize: Some(ResizeTarget::LongEdge(2048)),
                enlarges: false,
                output_sharpening: Some(OutputSharpening {
                    preset: SharpenPreset::Screen,
                    amount: 30.0,
                }),
                ..base.clone()
            },
        ),
        builtin(
            BuiltinExportPresetKind::WebWebp,
            ExportPreset {
                name: "Web (WebP)".into(),
                description: "2048px WebP for modern browsers".into(),
                format: ImageFormat::Webp,
                jpeg_quality: 80,
                is_16_bits: false,
                color_space: ExportColor::Standard(ColorSpace::Srgb),
                resize: Some(ResizeTarget::LongEdge(2048)),
                enlarges: false,
                output_sharpening: Some(OutputSharpening {
                    preset: SharpenPreset::Screen,
                    amount: 30.0,
                }),
                ..base.clone()
            },
        ),
        builtin(
            BuiltinExportPresetKind::Print,
            ExportPreset {
                name: "Print".into(),
                description: "Full-resolution 16-bit TIFF in Adobe RGB".into(),
                format: ImageFormat::Tiff,
                jpeg_quality: 95,
                is_16_bits: true,
                color_space: ExportColor::Standard(ColorSpace::AdobeRgb),
                resize: None,
                enlarges: false,
                output_sharpening: Some(OutputSharpening {
                    preset: SharpenPreset::PrintGlossy,
                    amount: 40.0,
                }),
                ..base.clone()
            },
        ),
        builtin(
            BuiltinExportPresetKind::PrintJpeg,
            ExportPreset {
                name: "Print (JPEG)".into(),
                description: "Full-resolution JPEG q95 in Adobe RGB".into(),
                format: ImageFormat::Jpeg,
                jpeg_quality: 95,
                is_16_bits: false,
                color_space: ExportColor::Standard(ColorSpace::AdobeRgb),
                resize: None,
                enlarges: false,
                output_sharpening: Some(OutputSharpening {
                    preset: SharpenPreset::PrintGlossy,
                    amount: 40.0,
                }),
                ..base.clone()
            },
        ),
        builtin(
            BuiltinExportPresetKind::Email,
            ExportPreset {
                name: "Email".into(),
                description: "1024px JPEG for sharing".into(),
                format: ImageFormat::Jpeg,
                jpeg_quality: 75,
                is_16_bits: false,
                color_space: ExportColor::Standard(ColorSpace::Srgb),
                resize: Some(ResizeTarget::LongEdge(1024)),
                enlarges: false,
                output_sharpening: Some(OutputSharpening {
                    preset: SharpenPreset::Screen,
                    amount: 25.0,
                }),
                ..base.clone()
            },
        ),
        builtin(
            BuiltinExportPresetKind::DngArchive,
            ExportPreset {
                name: "DNG (Archive)".into(),
                description: "Copy the original RAW file as DNG".into(),
                format: ImageFormat::Dng,
                jpeg_quality: 95,
                is_16_bits: true,
                color_space: ExportColor::Standard(ColorSpace::ProPhotoRgb),
                resize: None,
                enlarges: false,
                output_sharpening: None,
                ..base.clone()
            },
        ),
    ]
}

/// All built-in export presets, with their original raw names and serialization.
pub fn builtin_presets() -> Vec<ExportPreset> {
    builtin_preset_descriptors()
        .into_iter()
        .map(|builtin| builtin.preset)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use lumenark_core::ProjectSettings;

    #[test]
    fn test_rename_preset_of_a_project() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config/export-presets.json");
        let catalog = Catalog::open_or_create(&dir.path().join("a.lumcat")).unwrap();
        let [client, other] = ["Client", "Other"].map(|name| {
            let project = catalog.create_project(name).unwrap();
            let settings = ProjectSettings {
                export_preset: Some(name.into()),
                ..ProjectSettings::default()
            };
            catalog.set_project_settings(project, &settings).unwrap();
            project
        });
        let mut own = PresetStore::load(path.clone());
        for name in ["Client", "Other"] {
            own.upsert(ExportPreset {
                name: name.into(),
                folder: Some("/exports".into()),
                ..builtin_presets().remove(1)
            });
        }
        let mut rename =
            |old, new| rename_export_preset(&mut own, Some(&catalog), old, new).unwrap();
        assert!(!rename("Client", "Web"), "built-in");
        assert!(!rename("Client", "Other"));
        assert!(!rename("Missing", "New"));
        assert!(rename("Client", "Anna"));

        let used = |id| catalog.project_settings(id).unwrap().unwrap().export_preset;
        assert_eq!(used(client).as_deref(), Some("Anna"));
        assert_eq!(used(other).as_deref(), Some("Other"));
        let saved = PresetStore::load(path);
        assert_eq!(saved.presets(), own.presets());
        assert!(find_export_preset(&saved, "Anna").is_some());
        assert!(find_export_preset(&saved, "Web").is_some());
        assert!(find_export_preset(&saved, "Client").is_none());
    }

    #[test]
    fn test_builtin_presets_are_unique() {
        let presets = builtin_presets();
        let names: std::collections::HashSet<_> = presets.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names.len(), presets.len(), "preset names must be unique");
    }

    #[test]
    fn builtin_descriptors_have_stable_unique_kinds_without_changing_presets() {
        let descriptors = builtin_preset_descriptors();
        let kinds: std::collections::HashSet<_> =
            descriptors.iter().map(|builtin| builtin.kind).collect();
        assert_eq!(kinds.len(), descriptors.len());
        assert_eq!(descriptors.len(), BuiltinExportPresetKind::ALL.len());
        for kind in BuiltinExportPresetKind::ALL {
            assert!(descriptors.iter().any(|builtin| builtin.kind == kind));
            assert!(!kind.key().is_empty());
        }
        let described: Vec<ExportPreset> = descriptors
            .iter()
            .map(|builtin| builtin.preset.clone())
            .collect();
        assert_eq!(described, builtin_presets());
        assert_eq!(
            serde_json::to_string(&described).unwrap(),
            serde_json::to_string(&builtin_presets()).unwrap()
        );
        for builtin in &descriptors {
            let value = serde_json::to_value(&builtin.preset).unwrap();
            assert_eq!(value["name"], builtin.preset.name);
            assert_eq!(value["description"], builtin.preset.description);
            assert!(value.get("kind").is_none());
            assert!(value.get("builtin_kind").is_none());
        }
    }

    #[test]
    fn test_instagram_preset() {
        let presets = builtin_presets();
        let instagram = presets.iter().find(|p| p.name == "Instagram").unwrap();
        assert_eq!(instagram.format, ImageFormat::Jpeg);
        assert_eq!(instagram.jpeg_quality, 80);
        assert_eq!(instagram.resize, Some(ResizeTarget::LongEdge(1080)));
        assert_eq!(instagram.color_space, ExportColor::default());
    }

    #[test]
    fn test_presets_keep_megapixels() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("export-presets.json");
        let preset = ExportPreset {
            name: "Agency".into(),
            resize: Some(ResizeTarget::Megapixels { tenths: 25 }),
            ..builtin_presets().remove(1)
        };
        let mut own = PresetStore::load(path.clone());
        own.upsert(preset.clone());
        own.save().unwrap();
        let own = PresetStore::<ExportPreset>::load(path);
        assert_eq!(own.find("Agency"), Some(&preset));
    }

    #[test]
    fn test_webp_preset() {
        let presets = builtin_presets();
        let webp = presets.iter().find(|p| p.name == "Web (WebP)").unwrap();
        assert_eq!(webp.format, ImageFormat::Webp);
        assert_eq!((webp.jpeg_quality, webp.is_lossless), (80, false));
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
