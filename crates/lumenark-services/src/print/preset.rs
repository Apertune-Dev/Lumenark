//! Print presets — named combinations of page setup, layout, and output options.

use serde::{Deserialize, Serialize};

use crate::preset_store::{Preset, PresetStore};
use crate::print::layout::{
    ContactSheetOptions, LayoutTemplate, Orientation, PageSetup, PaperSize, PicturePackageOptions,
    SingleImageOptions,
};
use crate::print::render::PrintSettings;
use lumenark_core::{ExportColor, OutputSharpening, SharpenPreset};

/// A named print configuration for common use cases.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PrintPreset {
    /// Display name, e.g. "A4 Portfolio".
    pub name: String,
    /// Short description of the intended use.
    #[serde(default)]
    pub description: String,
    /// The print settings this preset applies.
    pub settings: PrintSettings,
}

impl Preset for PrintPreset {
    fn name(&self) -> &str {
        &self.name
    }

    fn set_name(&mut self, name: String) {
        self.name = name;
    }
}

impl PrintPreset {
    /// Whether the settings `current` match this preset (name aside).
    pub fn is_used_in(&self, current: &PrintSettings) -> bool {
        &self.settings == current
    }
}

/// The built-in preset or one of the user with this name.
pub fn find_print_preset(own: &PresetStore<PrintPreset>, name: &str) -> Option<PrintPreset> {
    let builtin = builtin_print_presets().into_iter().find(|p| p.name == name);
    builtin.or_else(|| own.find(name).cloned())
}

/// All built-in print presets.
pub fn builtin_print_presets() -> Vec<PrintPreset> {
    let base = PrintSettings::default();
    vec![
        PrintPreset {
            name: "Single Image (A4)".into(),
            description: "One photo, as large as fits on an A4 page".into(),
            settings: PrintSettings {
                setup: PageSetup {
                    paper: PaperSize::A4,
                    orientation: Orientation::Portrait,
                    margins_mm: [10.0; 4],
                },
                template: LayoutTemplate::SingleImage(SingleImageOptions::default()),
                sharpening: Some(OutputSharpening {
                    preset: SharpenPreset::PrintGlossy,
                    amount: 40.0,
                }),
                ..base.clone()
            },
        },
        PrintPreset {
            name: "Single Image (Letter)".into(),
            description: "One photo, as large as fits on a US Letter page".into(),
            settings: PrintSettings {
                setup: PageSetup {
                    paper: PaperSize::LETTER,
                    orientation: Orientation::Portrait,
                    margins_mm: [12.7; 4],
                },
                template: LayoutTemplate::SingleImage(SingleImageOptions::default()),
                sharpening: Some(OutputSharpening {
                    preset: SharpenPreset::PrintGlossy,
                    amount: 40.0,
                }),
                ..base.clone()
            },
        },
        PrintPreset {
            name: "Contact Sheet 3×3".into(),
            description: "Nine thumbnails per A4 page for proofing".into(),
            settings: PrintSettings {
                setup: PageSetup {
                    paper: PaperSize::A4,
                    orientation: Orientation::Portrait,
                    margins_mm: [10.0; 4],
                },
                template: LayoutTemplate::ContactSheet(ContactSheetOptions {
                    rows: 3,
                    columns: 3,
                    spacing_mm: 5.0,
                    repeat_single: false,
                }),
                sharpening: None,
                ..base.clone()
            },
        },
        PrintPreset {
            name: "Contact Sheet 4×6".into(),
            description: "Twenty-four thumbnails per A4 page".into(),
            settings: PrintSettings {
                setup: PageSetup {
                    paper: PaperSize::A4,
                    orientation: Orientation::Portrait,
                    margins_mm: [10.0; 4],
                },
                template: LayoutTemplate::ContactSheet(ContactSheetOptions {
                    rows: 4,
                    columns: 6,
                    spacing_mm: 3.0,
                    repeat_single: false,
                }),
                sharpening: None,
                ..base.clone()
            },
        },
        PrintPreset {
            name: "Picture Package".into(),
            description: "One large and two small prints on an A4 page".into(),
            settings: PrintSettings {
                setup: PageSetup {
                    paper: PaperSize::A4,
                    orientation: Orientation::Portrait,
                    margins_mm: [10.0; 4],
                },
                template: LayoutTemplate::PicturePackage(PicturePackageOptions::default()),
                sharpening: Some(OutputSharpening {
                    preset: SharpenPreset::PrintGlossy,
                    amount: 40.0,
                }),
                ..base.clone()
            },
        },
        PrintPreset {
            name: "Matte Fine-Art (A3)".into(),
            description: "One photo on A3 with matte paper sharpening".into(),
            settings: PrintSettings {
                setup: PageSetup {
                    paper: PaperSize::A3,
                    orientation: Orientation::Portrait,
                    margins_mm: [15.0; 4],
                },
                template: LayoutTemplate::SingleImage(SingleImageOptions::default()),
                color: ExportColor::default(),
                sharpening: Some(OutputSharpening {
                    preset: SharpenPreset::PrintMatte,
                    amount: 50.0,
                }),
                ..base.clone()
            },
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::print::layout::{CaptionOptions, CaptionText};

    #[test]
    fn builtin_presets_are_unique() {
        let presets = builtin_print_presets();
        let names: std::collections::HashSet<_> = presets.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names.len(), presets.len(), "preset names must be unique");
    }

    #[test]
    fn find_preset_finds_builtin_and_own() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("print-presets.json");
        let mut own = PresetStore::load(path.clone());
        own.upsert(PrintPreset {
            name: "My Preset".into(),
            description: String::new(),
            settings: PrintSettings::default(),
        });
        own.save().unwrap();

        let loaded = PresetStore::load(path);
        assert!(find_print_preset(&loaded, "Single Image (A4)").is_some());
        assert!(find_print_preset(&loaded, "My Preset").is_some());
        assert!(find_print_preset(&loaded, "Missing").is_none());
    }

    #[test]
    fn preset_roundtrips_through_json() {
        let preset = builtin_print_presets().remove(0);
        let json = serde_json::to_string(&preset).unwrap();
        let back: PrintPreset = serde_json::from_str(&json).unwrap();
        assert_eq!(preset, back);
    }

    #[test]
    fn is_used_in_compares_settings() {
        let preset = builtin_print_presets().remove(0);
        assert!(preset.is_used_in(&preset.settings));
        let mut changed = preset.settings.clone();
        changed.dpi = 150.0;
        assert!(!preset.is_used_in(&changed));
    }

    #[test]
    fn presets_of_older_versions_do_not_enlarge() {
        let preset = builtin_print_presets().remove(0);
        let mut json = serde_json::to_value(&preset).unwrap();
        let settings = json["settings"].as_object_mut().unwrap();
        settings.remove("enlarges").unwrap();
        let back: PrintPreset = serde_json::from_value(json).unwrap();
        assert_eq!(preset, back);
        assert!(!back.settings.enlarges);
    }

    #[test]
    fn presets_of_older_versions_have_no_caption() {
        let mut preset = builtin_print_presets().remove(0);
        let mut json = serde_json::to_value(&preset).unwrap();
        let options = &mut json["settings"]["template"]["SingleImage"];
        options.as_object_mut().unwrap().remove("caption").unwrap();
        let back: PrintPreset = serde_json::from_value(json).unwrap();
        assert_eq!(preset, back);

        let options = SingleImageOptions {
            caption: Some(CaptionOptions::new(CaptionText::Title)),
            ..SingleImageOptions::default()
        };
        preset.settings.template = LayoutTemplate::SingleImage(options);
        let json = serde_json::to_string(&preset).unwrap();
        let back: PrintPreset = serde_json::from_str(&json).unwrap();
        assert_eq!(preset, back);
    }
}
