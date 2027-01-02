//! Settings and panel layout that are kept until the next start.
//!
//! [`window`] shows them on pages, such as [`shortcut_settings`], [`theme_settings`],
//! [`ai_settings`], [`collaboration`], [`hub_settings`], [`custom_fields`],
//! and [`custom_templates`]. Pens and screens have their pages in [`crate::pen`]
//! and [`crate::screens`]. [`profiles`] switches between named sets of settings.

use std::collections::{BTreeMap, HashMap};
use std::io::ErrorKind;
use std::path::PathBuf;

use eframe::egui;
use egui_dock::{DockState, NodeIndex};
use lumenark_core::PhotoOrder;
use lumenark_core::{
    ExportColor, ImageFormat, OutputSharpening, PrinterProfile, RenderingIntent, ResizeTarget,
    SharpenPreset, WatermarkColor, WatermarkConfig, WatermarkPosition, WatermarkSettings,
};
use lumenark_image::{ImageError, supports_hdr};
use lumenark_services::theme::Theme;
use lumenark_services::{
    AiSettings, BackupSettings, BitDepth, DownloadedModel, EncodeOptions, ExportDestination,
    ExportFiles, ExportPreset, OutputColor, SidecarSettings, was_lossless,
};
use serde::{Deserialize, Deserializer, Serialize};
use tracing::warn;

use crate::app::Module;
use crate::controls::choice_row;
use crate::develop::histogram::HistogramStyle;
use crate::develop::tabs::DevelopTab;
use crate::import::ImportSettings;
use crate::import::watch::WatchSettings;
use crate::localization::{Localizer, MessageArgs, MessageId};
use crate::pen::tablet_bar::SecondWindowSettings;
use crate::pen::tablet_keys::TabletKeys;
use crate::screens::hdr::HdrSettings;
use crate::screens::second_screen::SecondScreen;
use crate::screens::settings::ScreenColors;
use crate::settings::collaboration::CollaborationSettings;
use crate::tether::TetherSettings;
use crate::toggle::ToggleUi;

pub mod ai_model_downloads;
pub mod ai_settings;
pub mod codecs;
pub mod collaboration;
pub mod content_credentials;
pub mod custom_fields;
pub mod custom_templates;
pub mod hub_settings;
pub mod profiles;
pub mod shortcut_settings;
pub mod theme_settings;
pub mod window;

/// Dockable panel tabs. Canvas is NOT a dock tab — it is a fixed central panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Tab {
    Tools,
    Layers,
}

/// The UI language chosen for this user and computer, not for a settings profile.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LanguagePreference {
    /// Match the operating system's ordered language preferences.
    #[default]
    System,
    /// Use this normalized BCP 47 tag, with catalog matching and English fallback.
    Explicit(String),
}

/// The graphics card that computes, saved on this computer and excluded from
/// settings profiles. `None` in [`Settings`] is Automatic.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct GraphicsCardSettings {
    /// The display name, kept for the Settings list.
    pub name: String,
    /// The stable backend key, such as "vulkan".
    pub backend: String,
    /// The backend-specific vendor ID.
    pub vendor: u32,
    /// The backend-specific device ID.
    pub device: u32,
    /// The PCI bus ID, empty when the backend does not supply one.
    pub pci_bus_id: String,
}

impl GraphicsCardSettings {
    /// The identity to match adapters with, or `None` if a saved value is
    /// unusable, such as an unknown backend key.
    pub fn identity(&self) -> Option<lumenark_image::AdapterIdentity> {
        Some(lumenark_image::AdapterIdentity {
            name: self.name.clone(),
            backend: lumenark_image::backend_from_key(&self.backend)?,
            vendor: self.vendor,
            device: self.device,
            pci_bus_id: self.pci_bus_id.clone(),
        })
    }

    /// The saved form of an adapter identity.
    pub fn from_identity(identity: &lumenark_image::AdapterIdentity) -> Self {
        Self {
            name: identity.name.clone(),
            backend: lumenark_image::backend_key(identity.backend).to_string(),
            vendor: identity.vendor,
            device: identity.device,
            pci_bus_id: identity.pci_bus_id.clone(),
        }
    }
}

/// Everything the user can set up in the app, except for edits.
#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// The settings profile that was used last.
    pub active_profile: Option<String>,
    /// The UI language, local to this user and computer and excluded from profiles.
    pub language: LanguagePreference,
    /// The graphics card that computes. It belongs to this computer, so it is
    /// not a part of settings profiles. `None` is Automatic.
    #[serde(default, deserialize_with = "graphics_card_or_default")]
    pub graphics_card: Option<GraphicsCardSettings>,
    /// What the app shows first.
    pub start_module: Module,
    pub theme: Theme,
    /// File format of exports.
    pub export_format: ImageFormat,
    /// Quality of JPEG, WebP, and AVIF exports, from 1 to 100.
    #[serde(deserialize_with = "quality")]
    pub export_quality: u8,
    /// Whether WebP exports keep every pixel as it is, no matter the quality.
    #[serde(default = "was_lossless")]
    pub export_lossless: bool,
    /// Whether PNG and TIFF exports have 16 bits per channel instead of 8.
    pub export_16_bits: bool,
    /// Whether JPEG and AVIF exports have highlights that are brighter than white.
    pub export_hdr: bool,
    pub export_color_space: ExportColor,
    /// Whether exports use the JPEG of RAW and JPEG pairs, without edits.
    pub export_camera_jpeg: bool,
    /// Optional resize applied on export, before encoding.
    pub export_resize: Option<ResizeTarget>,
    /// Whether a network enlarges photos that are smaller than the chosen size.
    pub export_enlarges: bool,
    /// Output sharpening preset for exports; None turns it off.
    pub export_sharpen_preset: Option<SharpenPreset>,
    /// Strength of output sharpening, from 0 to 100.
    pub export_sharpen_amount: f32,
    /// What to do when the export destination already exists.
    pub export_overwrite_policy: lumenark_services::OverwritePolicy,
    pub export_metadata: lumenark_core::ExportMetadata,
    pub export_destination: ExportDestination,
    /// The chosen folder for exports. It may not exist any more, for example on a removed drive.
    pub export_folder: Option<PathBuf>,
    /// The choice for all screens in earlier versions. sRGB was the default then, so it now means
    /// that nothing was chosen.
    pub screen: ScreenColors,
    /// What the user chose for single screens, by their ID. Others are automatic.
    pub screens: BTreeMap<String, ScreenColors>,
    /// Whether photos are brighter than white on screens with a high dynamic range.
    pub hdr: HdrSettings,
    pub soft_proof: SoftProofSettings,
    pub watermark: WatermarkSettings,
    pub ai: AiSettings,
    pub import: ImportSettings,
    pub pen: lumenark_services::PenSettings,
    pub second_window: SecondWindowSettings,
    /// Belongs to the computer, so it is not a part of settings profiles.
    pub second_screen: SecondScreen,
    /// The same.
    pub tablet_keys: TabletKeys,
    /// The display name for new comments. It belongs to this user, so it is not a part of
    /// settings profiles.
    #[serde(deserialize_with = "collaboration_or_default")]
    pub collaboration: CollaborationSettings,
    pub watch: WatchSettings,
    pub tether: TetherSettings,
    pub backup: BackupSettings,
    pub sidecars: SidecarSettings,
    /// For imported photos.
    pub description_template: lumenark_core::DescriptionTemplate,
    /// Whether the Develop module shows the photos of the library.
    pub show_filmstrip: bool,
    /// Whether the photos next to the open one are read before the user opens them.
    pub reads_ahead: bool,
    pub histogram_style: HistogramStyle,
    /// Whether the photo info shows a map, which asks OpenStreetMap for the area. Not a part of
    /// settings profiles, so that switching them never turns it on again.
    pub shows_map: bool,
    /// Whether the trust lists of Content Credentials are updated from the internet. Belongs to
    /// this computer, so it is not a part of settings profiles, and a profile never turns it on.
    pub content_credentials: lumenark_services::ContentCredentialsSettings,
    /// Whether new RAW photos start with sharpening and noise reduction.
    pub sharpens_new_raw: bool,
    /// Whether new RAW photos start with a corrected lens, if its profile is known.
    pub corrects_lens_of_new_raw: bool,
    /// The order of the photos in the Library. Not a part of settings profiles, because it is
    /// changed while working.
    #[serde(deserialize_with = "order_or_default")]
    pub library_order: PhotoOrder,
    /// AI models that were downloaded to this computer, by their ID in the catalog. Not a part of settings
    /// profiles, because they contain local paths and what this user agreed to.
    #[serde(deserialize_with = "models_or_default")]
    pub downloaded_models: HashMap<String, DownloadedModel>,
    /// Which tools the Develop module shows.
    #[serde(deserialize_with = "tab_or_default")]
    pub develop_tab: DevelopTab,
    /// Layout of the side panels.
    #[serde(deserialize_with = "dock_or_default")]
    pub dock: DockState<Tab>,
    /// Customizable keyboard shortcuts.
    pub shortcuts: crate::shortcuts::Shortcuts,
}

/// Soft proofing settings: simulating a printer profile in the preview.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SoftProofSettings {
    /// Whether soft proofing is active.
    pub enabled: bool,
    /// Path of the printer ICC profile.
    pub profile: Option<PathBuf>,
    /// Rendering intent for the proof transform.
    pub intent: RenderingIntent,
    pub black_point_compensation: bool,
    /// Whether to highlight colors the printer cannot reproduce.
    pub gamut_warning: bool,
}

impl Default for SoftProofSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            profile: None,
            intent: RenderingIntent::default(),
            black_point_compensation: true,
            gamut_warning: false,
        }
    }
}

impl SoftProofSettings {
    /// `None` if no profile is chosen.
    pub fn printer(&self) -> Option<PrinterProfile> {
        Some(PrinterProfile {
            path: self.profile.clone()?,
            intent: self.intent,
            black_point_compensation: self.black_point_compensation,
        })
    }
}

/// The switch for black point compensation, which exports and soft proofs have.
pub(crate) fn ui_black_point(ui: &mut egui::Ui, is_on: &mut bool, localization: &Localizer) {
    let label = localization.text(MessageId::SettingsBlackPointCompensation);
    let hint = localization.text(MessageId::SettingsBlackPointCompensationHint);
    ui.toggle(is_on, label).on_hover_text(hint);
}

/// Stable select key for a rendering intent; serialized enum names stay in core.
fn rendering_intent_key(intent: RenderingIntent) -> &'static str {
    match intent {
        RenderingIntent::Perceptual => "perceptual",
        RenderingIntent::RelativeColorimetric => "relative-colorimetric",
    }
}

/// Display a rendering intent through the app catalog, not core's English name.
fn rendering_intent_label(localization: &Localizer, intent: RenderingIntent) -> String {
    let args = MessageArgs::new().with("intent", rendering_intent_key(intent));
    localization.format(MessageId::RenderingIntent, &args)
}

/// Resolve which watermark applies on export: the project's when it has one,
/// otherwise the global one when enabled with text.
pub(crate) fn resolve_watermark(
    project: Option<WatermarkConfig>,
    global: &WatermarkSettings,
) -> Option<WatermarkConfig> {
    if let Some(project) = project {
        return Some(project);
    }
    global.active().cloned()
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: Theme::default(),
            export_format: ImageFormat::Jpeg,
            export_quality: 90,
            export_lossless: false,
            export_16_bits: true,
            export_hdr: false,
            export_color_space: ExportColor::default(),
            export_camera_jpeg: false,
            export_resize: None,
            export_enlarges: false,
            export_sharpen_preset: None,
            export_sharpen_amount: 30.0,
            export_overwrite_policy: lumenark_services::OverwritePolicy::Overwrite,
            export_metadata: lumenark_core::ExportMetadata::default(),
            export_destination: ExportDestination::default(),
            export_folder: None,
            screen: ScreenColors::default(),
            screens: BTreeMap::new(),
            hdr: HdrSettings::default(),
            soft_proof: SoftProofSettings::default(),
            watermark: WatermarkSettings::default(),
            ai: AiSettings::default(),
            import: ImportSettings::default(),
            pen: Default::default(),
            second_window: SecondWindowSettings::default(),
            second_screen: SecondScreen::default(),
            tablet_keys: TabletKeys::default(),
            collaboration: CollaborationSettings::default(),
            watch: WatchSettings::default(),
            tether: TetherSettings::default(),
            backup: BackupSettings::default(),
            sidecars: SidecarSettings::default(),
            description_template: Default::default(),
            show_filmstrip: true,
            reads_ahead: true,
            histogram_style: HistogramStyle::default(),
            shows_map: true,
            content_credentials: lumenark_services::ContentCredentialsSettings::default(),
            sharpens_new_raw: true,
            corrects_lens_of_new_raw: false,
            active_profile: None,
            language: LanguagePreference::System,
            graphics_card: None,
            start_module: Module::Library,
            library_order: PhotoOrder::default(),
            downloaded_models: HashMap::new(),
            develop_tab: DevelopTab::default(),
            dock: default_dock(),
            shortcuts: crate::shortcuts::Shortcuts::default(),
        }
    }
}

impl Settings {
    /// Go back to how the app looked at first. Everything that changes photos, files, or how
    /// tools work stays.
    pub fn reset_interface(&mut self) {
        let Self {
            theme,
            language,
            start_module,
            show_filmstrip,
            histogram_style,
            develop_tab,
            dock,
            ..
        } = Self::default();
        self.theme = theme;
        self.language = language;
        self.start_module = start_module;
        self.show_filmstrip = show_filmstrip;
        self.histogram_style = histogram_style;
        self.develop_tab = develop_tab;
        self.dock = dock;
    }

    /// Whether the chosen format and colors can have highlights that are brighter than white.
    pub fn can_export_hdr(&self) -> bool {
        supports_hdr(self.export_format, &self.export_color_space)
    }

    /// Where exports are saved, unless they are of a project with a folder on disk.
    pub fn export_files(&self) -> ExportFiles {
        ExportFiles {
            destination: self.export_destination,
            folder: self.export_folder.clone(),
        }
    }

    /// The current export settings as a preset.
    pub fn export_preset(&self, name: String) -> ExportPreset {
        let needs_folder = self.export_destination.needs_folder();
        ExportPreset {
            name,
            description: String::new(),
            format: self.export_format,
            jpeg_quality: self.export_quality,
            is_lossless: self.export_lossless,
            is_16_bits: self.export_16_bits,
            is_hdr: self.export_hdr,
            color_space: self.export_color_space.clone(),
            uses_camera_jpeg: self.export_camera_jpeg,
            resize: self.export_resize,
            enlarges: self.export_enlarges,
            output_sharpening: self.output_sharpening(),
            overwrite_policy: self.export_overwrite_policy,
            metadata: Some(self.export_metadata.clone()),
            watermark: Some(self.watermark.clone()),
            destination: Some(self.export_destination),
            folder: self.export_folder.clone().filter(|_| needs_folder),
        }
    }

    /// Use the values of a preset. What it does not contain stays.
    pub fn apply_export_preset(&mut self, preset: &ExportPreset) {
        self.export_format = preset.format;
        self.export_quality = preset.jpeg_quality;
        self.export_lossless = preset.is_lossless;
        self.export_16_bits = preset.is_16_bits;
        self.export_hdr = preset.is_hdr;
        self.export_color_space = preset.color_space.clone();
        self.export_camera_jpeg = preset.uses_camera_jpeg;
        self.export_resize = preset.resize;
        self.export_enlarges = preset.enlarges;
        self.export_sharpen_preset = preset.output_sharpening.map(|s| s.preset);
        if let Some(sharpening) = preset.output_sharpening {
            self.export_sharpen_amount = sharpening.amount;
        }
        self.export_overwrite_policy = preset.overwrite_policy;
        if let Some(metadata) = &preset.metadata {
            self.export_metadata = metadata.clone();
        }
        if let Some(watermark) = &preset.watermark {
            if watermark.active().is_some() {
                self.watermark = watermark.clone();
            } else {
                // Keeps the text for the next time.
                self.watermark.enabled = false;
            }
        }
        if let Some(destination) = preset.destination() {
            self.export_destination = destination;
        }
        if let Some(folder) = &preset.folder {
            self.export_folder = Some(folder.clone());
        }
    }

    /// Controls for soft proofing. Returns whether the user changed them.
    pub fn ui_soft_proof(&mut self, ui: &mut egui::Ui, localization: &Localizer) -> bool {
        let before = self.soft_proof.clone();
        let enabled_label = localization.text(MessageId::SettingsSoftProofEnabled);
        let profile_hint = localization.text(MessageId::SettingsSoftProofProfileHint);
        let filter_label = localization.text(MessageId::FileFilterColorProfiles);

        ui.horizontal(|ui| {
            ui.toggle(&mut self.soft_proof.enabled, enabled_label);
            if self.soft_proof.enabled {
                let file_name = self
                    .soft_proof
                    .profile
                    .as_ref()
                    .and_then(|p| p.file_name())
                    .map(|n| n.to_string_lossy().into_owned());
                let profile_label = match file_name {
                    Some(name) => {
                        let args = MessageArgs::new().with("file-name", name.as_str());
                        localization.format(MessageId::SettingsSoftProofProfile, &args)
                    }
                    None => localization.text(MessageId::SettingsSoftProofNoProfile),
                };
                if ui
                    .button(profile_label)
                    .on_hover_text(profile_hint)
                    .clicked()
                {
                    let file = rfd::FileDialog::new()
                        .add_filter(filter_label, &["icc", "icm", "ICC", "ICM"])
                        .pick_file();
                    if let Some(path) = file {
                        self.soft_proof.profile = Some(path);
                    }
                }
            }
        });

        if self.soft_proof.enabled {
            let intent_label = localization.text(MessageId::SettingsSoftProofIntent);
            let gamut_label = localization.text(MessageId::SettingsGamutWarning);
            let gamut_hint = localization.text(MessageId::SettingsGamutWarningHint);
            ui.horizontal(|ui| {
                ui.label(intent_label);
                let selected = rendering_intent_label(localization, self.soft_proof.intent);
                egui::ComboBox::from_id_salt("proof intent")
                    .selected_text(selected)
                    .show_ui(ui, |ui| {
                        for intent in RenderingIntent::ALL {
                            let label = rendering_intent_label(localization, intent);
                            ui.selectable_value(&mut self.soft_proof.intent, intent, label);
                        }
                    });
                ui.toggle(&mut self.soft_proof.gamut_warning, gamut_label)
                    .on_hover_text(gamut_hint);
            });
            ui_black_point(
                ui,
                &mut self.soft_proof.black_point_compensation,
                localization,
            );
        }

        self.soft_proof != before
    }

    /// Controls for the global watermark. Returns whether the user changed them.
    pub fn ui_watermark(&mut self, ui: &mut egui::Ui, localization: &Localizer) -> bool {
        let before = self.watermark.clone();
        let label = localization.text(MessageId::SettingsWatermarkEnabled);
        let hint = localization.text(MessageId::SettingsWatermarkEnabledHint);
        ui.toggle(&mut self.watermark.enabled, label)
            .on_hover_text(hint);
        if self.watermark.enabled {
            ui_watermark_fields(
                ui,
                "global_watermark",
                &mut self.watermark.config,
                localization,
            );
        }
        self.watermark != before
    }

    /// Fails if the color profile cannot be used.
    pub fn encode_options(&self) -> Result<EncodeOptions, ImageError> {
        // Copies of the original keep their colors.
        let color = if self.export_format == ImageFormat::Dng {
            &ExportColor::default()
        } else {
            &self.export_color_space
        };
        let color = OutputColor::new(color)?;
        color.check_format(self.export_format)?;
        Ok(EncodeOptions {
            jpeg_quality: self.export_quality,
            is_lossless: self.export_lossless,
            color,
            bit_depth: if self.export_16_bits {
                BitDepth::Sixteen
            } else {
                BitDepth::Eight
            },
            is_hdr: self.export_hdr && self.can_export_hdr(),
        })
    }

    /// Output sharpening for an export, or None when it is off.
    pub fn output_sharpening(&self) -> Option<OutputSharpening> {
        self.export_sharpen_preset.map(|preset| OutputSharpening {
            preset,
            amount: self.export_sharpen_amount,
        })
    }
}

/// Stable select key for a watermark position; serialized names stay in core.
fn watermark_position_key(position: WatermarkPosition) -> &'static str {
    match position {
        WatermarkPosition::TopLeft => "top-left",
        WatermarkPosition::TopCenter => "top-center",
        WatermarkPosition::TopRight => "top-right",
        WatermarkPosition::CenterLeft => "center-left",
        WatermarkPosition::Center => "center",
        WatermarkPosition::CenterRight => "center-right",
        WatermarkPosition::BottomLeft => "bottom-left",
        WatermarkPosition::BottomCenter => "bottom-center",
        WatermarkPosition::BottomRight => "bottom-right",
    }
}

fn watermark_position_label(localization: &Localizer, position: WatermarkPosition) -> String {
    let args = MessageArgs::new().with("position", watermark_position_key(position));
    localization.format(MessageId::WatermarkPosition, &args)
}

fn watermark_color_key(color: WatermarkColor) -> &'static str {
    match color {
        WatermarkColor::White => "white",
        WatermarkColor::Black => "black",
    }
}

fn watermark_color_label(localization: &Localizer, color: WatermarkColor) -> String {
    let args = MessageArgs::new().with("color", watermark_color_key(color));
    localization.format(MessageId::WatermarkColor, &args)
}

fn watermark_size_value(localization: &Localizer, scale: &str) -> String {
    let args = MessageArgs::new().with("scale", scale);
    localization.format(MessageId::SettingsWatermarkSizeValue, &args)
}

/// The editable fields of a text watermark, shared by the Settings window and
/// the project settings dialog. `id` keeps the widget ids unique per location.
pub(crate) fn ui_watermark_fields<'a>(
    ui: &mut egui::Ui,
    id: &str,
    config: &'a mut WatermarkConfig,
    localization: &'a Localizer,
) {
    let text_label = localization.text(MessageId::SettingsWatermarkText);
    ui.horizontal(|ui| {
        ui.label(text_label);
        ui.text_edit_singleline(&mut config.text);
    });

    let position_label = localization.text(MessageId::SettingsWatermarkPosition);
    let selected = watermark_position_label(localization, config.position);
    let positions = WatermarkPosition::ALL;
    let labels = positions.map(|position| watermark_position_label(localization, position));
    ui.horizontal(|ui| {
        ui.label(position_label);
        egui::ComboBox::from_id_salt((id, "position"))
            .selected_text(selected)
            .show_ui(ui, |ui| {
                for (position, label) in positions.into_iter().zip(labels.iter()) {
                    ui.selectable_value(&mut config.position, position, label.as_str());
                }
            });
    });

    let size_label = localization.text(MessageId::SettingsWatermarkSize);
    let number_formatter = ui.style().number_formatter.clone();
    ui.horizontal(|ui| {
        ui.label(size_label);
        ui.add(
            egui::Slider::new(&mut config.scale, 0.01..=0.15).custom_formatter(
                move |value, decimals| {
                    let scale = number_formatter.format(value, decimals);
                    watermark_size_value(localization, &scale)
                },
            ),
        );
    });

    let opacity_label = localization.text(MessageId::SettingsWatermarkOpacity);
    ui.horizontal(|ui| {
        ui.label(opacity_label);
        ui.add(egui::Slider::new(&mut config.opacity, 0.0..=1.0));
    });

    let color_label = localization.text(MessageId::SettingsWatermarkColor);
    let colors = [WatermarkColor::White, WatermarkColor::Black];
    let labels = colors.map(|color| watermark_color_label(localization, color));
    let choices: Vec<_> = colors
        .into_iter()
        .zip(labels.iter())
        .map(|(color, label)| (color, label.as_str()))
        .collect();
    choice_row(ui, &color_label, &mut config.color, &choices);
}

/// Layers above the settings of the selected one.
pub fn default_dock() -> DockState<Tab> {
    let mut dock = DockState::new(vec![Tab::Layers]);
    dock.main_surface_mut()
        .split_below(NodeIndex::root(), 0.3, vec![Tab::Tools]);
    dock
}

fn quality<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u8, D::Error> {
    Ok(u8::deserialize(deserializer)?.clamp(1, 100))
}

/// A damaged collaboration section must not damage the other settings.
fn collaboration_or_default<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<CollaborationSettings, D::Error> {
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(serde_json::from_value(value).unwrap_or_default())
}

/// A damaged graphics-card section means Automatic, without discarding the
/// other settings.
fn graphics_card_or_default<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<GraphicsCardSettings>, D::Error> {
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(serde_json::from_value(value).unwrap_or_default())
}

/// Versions of the app can have different tabs.
fn tab_or_default<'de, D: Deserializer<'de>>(deserializer: D) -> Result<DevelopTab, D::Error> {
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(serde_json::from_value(value).unwrap_or_default())
}

/// The same for the order of photos.
fn order_or_default<'de, D: Deserializer<'de>>(deserializer: D) -> Result<PhotoOrder, D::Error> {
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(serde_json::from_value(value).unwrap_or_default())
}

/// The same for downloaded models, whose files stay.
fn models_or_default<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<HashMap<String, DownloadedModel>, D::Error> {
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(serde_json::from_value(value).unwrap_or_default())
}

/// Only the layout is lost if it comes from an incompatible version, or if it
/// lacks a panel, which could not be opened again.
fn dock_or_default<'de, D: Deserializer<'de>>(deserializer: D) -> Result<DockState<Tab>, D::Error> {
    let mut value = serde_json::Value::deserialize(deserializer)?;
    replace_missing_coordinates(&mut value);
    let is_complete = |dock: &DockState<Tab>| {
        let count = |tab| dock.iter_all_tabs().filter(|(_, t)| **t == tab).count();
        count(Tab::Tools) == 1 && count(Tab::Layers) == 1
    };
    let dock = serde_json::from_value(value).ok().filter(is_complete);
    Ok(dock.unwrap_or_else(|| {
        warn!("Panel layout is not usable, using the default");
        default_dock()
    }))
}

/// Panels that were never drawn have infinite coordinates, which JSON stores as
/// `null`. The actual ones are calculated when drawing.
fn replace_missing_coordinates(value: &mut serde_json::Value) {
    match value {
        serde_json::Value::Object(fields) => {
            for (name, field) in fields {
                if field.is_null() && (name == "x" || name == "y") {
                    *field = 0.into();
                }
                replace_missing_coordinates(field);
            }
        }
        serde_json::Value::Array(values) => {
            values.iter_mut().for_each(replace_missing_coordinates);
        }
        _ => {}
    }
}

/// The file that contains the settings.
pub struct SettingsFile {
    path: PathBuf,
    /// What the file contains, to write only changes.
    content: String,
}

impl SettingsFile {
    /// Read the settings. Uses defaults if there are none or they are damaged.
    pub fn load(path: PathBuf) -> (Self, Settings) {
        let content = std::fs::read_to_string(&path).unwrap_or_else(|e| {
            if e.kind() != ErrorKind::NotFound {
                warn!(error = %e, "Failed to read settings");
            }
            String::new()
        });
        let mut settings = if content.is_empty() {
            Settings::default()
        } else {
            serde_json::from_str(&content).unwrap_or_else(|e| {
                warn!(error = %e, "Settings are damaged, using defaults");
                Settings::default()
            })
        };
        settings.ai.update_names();
        (Self { path, content }, settings)
    }

    /// Write the settings if they changed.
    pub fn save(&mut self, settings: &Settings) -> std::io::Result<()> {
        let content = serde_json::to_string_pretty(settings)?;
        if content != self.content {
            if let Some(folder) = self.path.parent() {
                std::fs::create_dir_all(folder)?;
            }
            std::fs::write(&self.path, &content)?;
            self.content = content;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use lumenark_services::theme::Palette;

    use lumenark_core::{ColorSpace, SortKey};

    use crate::settings::collaboration::os_default_name;

    use super::*;

    /// The MCP server reads the same file.
    #[test]
    fn test_assistants_get_the_choices_of_the_user() {
        use lumenark_ai::AiCapability;
        use lumenark_services::AssistantSettings;

        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        let (mut file, mut settings) = SettingsFile::load(path.clone());
        settings.import.destination = "/photos".into();
        settings.import.by_date = true;
        settings.import.combines_pairs = false;
        settings.description_template.creator = "A".into();
        let provider = AiSettings::OLLAMA.to_string();
        let capability = AiCapability::AutoTagging;
        let routing = &mut settings.ai.routing;
        routing.insert(capability.key().into(), provider);
        file.save(&settings).unwrap();

        let read = AssistantSettings::load(&path).unwrap();
        assert_eq!(read.ai, settings.ai);
        assert_eq!(read.ai.provider_for(capability), Some(AiSettings::OLLAMA));
        assert_eq!(read.description_template, settings.description_template);
        assert!(!read.import.combines_pairs);
        let destination = read.import.destination().unwrap();
        assert_eq!(destination.path, std::path::Path::new("/photos"));
        assert!(destination.by_date);
    }

    #[test]
    fn rendering_intent_labels_use_stable_select_keys() {
        let localization = Localizer::bootstrap();
        let cases = [
            (RenderingIntent::Perceptual, "perceptual", "Perceptual"),
            (
                RenderingIntent::RelativeColorimetric,
                "relative-colorimetric",
                "Relative colorimetric",
            ),
        ];
        for (intent, key, label) in cases {
            assert_eq!(rendering_intent_key(intent), key);
            assert_eq!(rendering_intent_label(&localization, intent), label);
        }
    }

    #[test]
    fn watermark_position_labels_cover_every_variant() {
        let localization = Localizer::bootstrap();
        let cases = [
            (WatermarkPosition::TopLeft, "top-left", "Top left"),
            (WatermarkPosition::TopCenter, "top-center", "Top center"),
            (WatermarkPosition::TopRight, "top-right", "Top right"),
            (WatermarkPosition::CenterLeft, "center-left", "Center left"),
            (WatermarkPosition::Center, "center", "Center"),
            (
                WatermarkPosition::CenterRight,
                "center-right",
                "Center right",
            ),
            (WatermarkPosition::BottomLeft, "bottom-left", "Bottom left"),
            (
                WatermarkPosition::BottomCenter,
                "bottom-center",
                "Bottom center",
            ),
            (
                WatermarkPosition::BottomRight,
                "bottom-right",
                "Bottom right",
            ),
        ];
        assert_eq!(cases.len(), WatermarkPosition::ALL.len());
        for (position, key, label) in cases {
            assert_eq!(watermark_position_key(position), key);
            assert_eq!(watermark_position_label(&localization, position), label);
        }
    }

    #[test]
    fn watermark_color_and_size_values_keep_their_english_text() {
        let localization = Localizer::bootstrap();
        for (color, key, label) in [
            (WatermarkColor::White, "white", "White"),
            (WatermarkColor::Black, "black", "Black"),
        ] {
            assert_eq!(watermark_color_key(color), key);
            assert_eq!(watermark_color_label(&localization, color), label);
        }
        assert_eq!(watermark_size_value(&localization, "0.03"), "0.03 of width");
        assert_eq!(watermark_size_value(&localization, "0.10"), "0.10 of width");
    }

    #[test]
    fn test_export_presets() {
        let mut settings = Settings {
            export_format: ImageFormat::Tiff,
            export_sharpen_preset: Some(SharpenPreset::PrintMatte),
            export_folder: Some("/prints".into()),
            ..Settings::default()
        };
        settings.watermark.enabled = true;
        settings.watermark.config.text = "Me".into();
        let mut saved = settings.export_preset("Prints".into());
        assert!(saved.is_used_in(&saved));

        let mut other = Settings::default();
        assert!(!saved.is_used_in(&other.export_preset(String::new())));
        other.apply_export_preset(&saved);
        assert!(saved.is_used_in(&other.export_preset(String::new())));
        assert_eq!(other.export_folder, settings.export_folder);

        // Built-in presets do not contain a watermark or folder.
        other.apply_export_preset(&lumenark_services::builtin_presets()[1]);
        assert_eq!(other.export_folder, settings.export_folder);
        assert_eq!(other.watermark, settings.watermark);

        // Next to the originals, the folder does not matter.
        settings.export_destination = ExportDestination::Originals;
        let originals = settings.export_preset("Originals".into());
        assert_eq!(originals.folder, None);
        assert!(!saved.is_used_in(&originals));
        other.apply_export_preset(&originals);
        assert!(originals.is_used_in(&other.export_preset(String::new())));
        assert!(other.export_files().is_complete());

        // Presets of older versions only have a folder.
        saved.destination = None;
        other.apply_export_preset(&saved);
        assert_eq!(other.export_destination, ExportDestination::Folder);

        // Turning the watermark off does not forget its text.
        saved.watermark = Some(WatermarkSettings::default());
        other.apply_export_preset(&saved);
        assert!(!other.watermark.enabled);
        assert_eq!(other.watermark.config.text, "Me");
        assert!(saved.is_used_in(&other.export_preset(String::new())));
    }

    #[test]
    fn test_reset_interface() {
        let mut settings = Settings {
            theme: Theme {
                text_size: 150,
                ..Theme::built_in(Palette::Light)
            },
            start_module: Module::Develop,
            show_filmstrip: false,
            histogram_style: HistogramStyle::Brightness,
            develop_tab: DevelopTab::Lens,
            dock: DockState::new(vec![Tab::Layers, Tab::Tools]),
            export_quality: 61,
            reads_ahead: false,
            shows_map: false,
            export_folder: Some("/prints".into()),
            active_profile: Some("Studio".into()),
            language: LanguagePreference::Explicit("de".into()),
            ..Settings::default()
        };
        settings.collaboration.user_name = "Alice".into();
        settings.reset_interface();

        // Only what has nothing to do with the interface differs.
        let mut expected = Settings {
            export_quality: 61,
            reads_ahead: false,
            shows_map: false,
            export_folder: Some("/prints".into()),
            active_profile: Some("Studio".into()),
            ..Settings::default()
        };
        expected.collaboration.user_name = "Alice".into();
        assert_eq!(settings.language, LanguagePreference::System);
        let json = |settings: &Settings| serde_json::to_value(settings).unwrap();
        assert_eq!(json(&settings), json(&expected));
    }

    #[test]
    fn test_looking_for_similar_photos_is_on_after_an_update() {
        let load = |import: &str| -> Settings {
            serde_json::from_str(&format!(r#"{{"import": {import}}}"#)).unwrap()
        };
        // It was off at first, so nobody chose this.
        let mut settings = load(r#"{"finds_similar": false, "by_date": true}"#);
        assert!(settings.import.finds_similar && settings.import.by_date);
        // But a choice from now on stays.
        settings.import.finds_similar = false;
        let import = serde_json::to_string(&settings.import).unwrap();
        assert!(!load(&import).import.finds_similar);
    }

    #[test]
    fn test_order_of_the_library_is_restored() {
        let order = PhotoOrder {
            key: SortKey::Rating,
            is_reversed: true,
        };
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        let (mut file, mut settings) = SettingsFile::load(path.clone());
        settings.library_order = order;
        file.save(&settings).unwrap();
        assert_eq!(SettingsFile::load(path).1.library_order, order);

        // A newer version can have others, which must not damage the other settings.
        let newer = r#"{"library_order": {"key": "sharpness"}, "export_quality": 61}"#;
        let settings: Settings = serde_json::from_str(newer).unwrap();
        assert_eq!(settings.library_order, PhotoOrder::default());
        assert_eq!(settings.export_quality, 61);
    }

    #[test]
    fn test_unknown_downloaded_models_do_not_damage_other_settings() {
        let newer = r#"{"downloaded_models": {"a": {"path": 1}}, "export_quality": 61}"#;
        let settings: Settings = serde_json::from_str(newer).unwrap();
        assert!(settings.downloaded_models.is_empty());
        assert_eq!(settings.export_quality, 61);
    }

    #[test]
    fn test_settings_are_restored() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("new folder/settings.json");
        let (mut file, mut settings) = SettingsFile::load(path.clone());
        settings.theme = Theme::built_in(Palette::Light);
        settings.export_quality = 75;
        settings.language = LanguagePreference::Explicit("de-at".into());
        settings.show_filmstrip = false;
        settings.reads_ahead = false;
        assert!(settings.shows_map);
        settings.shows_map = false;
        settings.develop_tab = DevelopTab::Lens;
        settings.export_color_space = ExportColor::Standard(ColorSpace::AdobeRgb);
        settings.export_sharpen_preset = Some(SharpenPreset::PrintMatte);
        settings.export_sharpen_amount = 45.0;
        settings.screens = [("1", ScreenColors::Profile("screen.icc".into()))]
            .map(|(id, colors)| (id.to_string(), colors))
            .into();
        settings.dock = DockState::new(vec![Tab::Layers, Tab::Tools]);
        settings.collaboration.user_name = "Alice".into();
        settings.watermark = WatermarkSettings {
            enabled: true,
            config: WatermarkConfig {
                text: "© 2025 Name".into(),
                position: WatermarkPosition::BottomRight,
                scale: 0.05,
                opacity: 0.6,
                color: WatermarkColor::Black,
            },
        };
        file.save(&settings).unwrap();

        let (_, restored) = SettingsFile::load(path);
        assert_eq!(restored.theme, Theme::built_in(Palette::Light));
        assert_eq!(restored.export_quality, 75);
        assert_eq!(
            restored.language,
            LanguagePreference::Explicit("de-at".into())
        );
        assert!(!restored.show_filmstrip);
        assert!(!restored.reads_ahead);
        assert!(!restored.shows_map);
        assert_eq!(restored.develop_tab, DevelopTab::Lens);
        assert_eq!(restored.export_color_space, settings.export_color_space);
        assert_eq!(
            restored.export_sharpen_preset,
            Some(SharpenPreset::PrintMatte)
        );
        assert_eq!(restored.export_sharpen_amount, 45.0);
        assert_eq!(restored.screens, settings.screens);
        assert_eq!(restored.collaboration.user_name, "Alice");
        assert_eq!(restored.watermark, settings.watermark);
        let tabs: Vec<_> = restored.dock.iter_all_tabs().map(|(_, tab)| *tab).collect();
        assert_eq!(tabs, [Tab::Layers, Tab::Tools]);
    }

    #[test]
    fn test_resolve_watermark_project_overrides_global() {
        let project = WatermarkConfig {
            text: "Project".into(),
            ..WatermarkConfig::default()
        };
        let global = WatermarkSettings {
            enabled: true,
            config: WatermarkConfig {
                text: "Global".into(),
                ..WatermarkConfig::default()
            },
        };
        // The project watermark wins.
        assert_eq!(
            resolve_watermark(Some(project.clone()), &global),
            Some(project)
        );
    }

    #[test]
    fn test_resolve_watermark_global_fallback() {
        let global = WatermarkSettings {
            enabled: true,
            config: WatermarkConfig {
                text: "Global".into(),
                ..WatermarkConfig::default()
            },
        };
        // No project watermark: the global one applies.
        assert_eq!(
            resolve_watermark(None, &global).map(|c| c.text),
            Some("Global".to_string())
        );
    }

    #[test]
    fn test_resolve_watermark_none() {
        // Global disabled.
        let disabled = WatermarkSettings {
            enabled: false,
            config: WatermarkConfig {
                text: "Global".into(),
                ..WatermarkConfig::default()
            },
        };
        assert_eq!(resolve_watermark(None, &disabled), None);
        // Global enabled but empty text.
        let empty = WatermarkSettings {
            enabled: true,
            config: WatermarkConfig::default(),
        };
        assert_eq!(resolve_watermark(None, &empty), None);
        // Neither project nor global.
        assert_eq!(resolve_watermark(None, &WatermarkSettings::default()), None);
    }

    #[test]
    fn test_output_sharpening_settings() {
        let mut settings = Settings::default();
        assert_eq!(settings.output_sharpening(), None);
        settings.export_sharpen_preset = Some(SharpenPreset::Screen);
        assert_eq!(
            settings.output_sharpening(),
            Some(OutputSharpening {
                preset: SharpenPreset::Screen,
                amount: 30.0,
            })
        );
    }

    #[test]
    fn test_collaboration_name() {
        let load = |content: &str| {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().join("settings.json");
            std::fs::write(&path, content).unwrap();
            SettingsFile::load(path).1
        };
        // A missing collaboration name is the OS default and does not affect other settings.
        let settings = load(r#"{"export_quality": 40}"#);
        assert_eq!(settings.export_quality, 40);
        assert_eq!(settings.collaboration.user_name, os_default_name());
        // An invalid stored name falls back safely and does not damage other settings.
        let settings = load(r#"{"export_quality": 40, "collaboration": {"user_name": ""}}"#);
        assert_eq!(settings.export_quality, 40);
        assert_eq!(settings.collaboration.user_name, os_default_name());
        let overlong = format!(
            r#"{{"collaboration": {{"user_name": "{}"}}}}"#,
            "a".repeat(129)
        );
        assert_eq!(load(&overlong).collaboration.user_name, os_default_name());
        // Control characters in a stored name are rejected (\u0007 is a JSON escape).
        let control = r#"{"collaboration": {"user_name": "A\u0007B"}}"#;
        assert_eq!(load(control).collaboration.user_name, os_default_name());
        // A collaboration section of the wrong kind does not damage other settings either.
        let settings = load(r#"{"export_quality": 40, "collaboration": 42}"#);
        assert_eq!(settings.export_quality, 40);
        assert_eq!(settings.collaboration.user_name, os_default_name());
        // A valid stored name is kept, trimmed.
        let settings = load(r#"{"collaboration": {"user_name": "  Alice  "}}"#);
        assert_eq!(settings.collaboration.user_name, "Alice");
    }

    #[test]
    fn test_language_preference() {
        let load = |content: &str| {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().join("settings.json");
            std::fs::write(&path, content).unwrap();
            SettingsFile::load(path).1
        };
        // Older settings have no language field and keep following the OS.
        assert_eq!(
            load(r#"{"export_quality": 40}"#).language,
            LanguagePreference::System
        );
        assert_eq!(
            load(r#"{"language": "system"}"#).language,
            LanguagePreference::System
        );
        assert_eq!(
            load(r#"{"language": {"explicit": "de"}}"#).language,
            LanguagePreference::Explicit("de".into())
        );
        // A malformed value follows the existing whole-settings recovery, not
        // a new language-specific field recovery path.
        let damaged = load(r#"{"export_quality": 40, "language": 42}"#);
        assert_eq!(damaged.export_quality, 90);
        assert_eq!(damaged.language, LanguagePreference::System);
    }

    #[test]
    fn test_damaged_settings() {
        let load = |content: &str| {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().join("settings.json");
            std::fs::write(&path, content).unwrap();
            SettingsFile::load(path).1
        };
        assert_eq!(load("{").export_quality, 90);
        // WebP files had no quality at first, and stay as they were.
        assert!(load(r#"{"export_quality": 40}"#).export_lossless);
        assert!(!load("").export_lossless);
        assert_eq!(load(r#"{"export_quality": 0}"#).export_quality, 1);
        let other_tab = load(r#"{"export_quality": 40, "develop_tab": "Unknown"}"#);
        assert_eq!(other_tab.export_quality, 40);
        assert_eq!(other_tab.develop_tab, DevelopTab::Light);
        // What the tab Info had is in History now.
        let old_tab = load(r#"{"develop_tab": "Info"}"#);
        assert_eq!(old_tab.develop_tab, DevelopTab::History);

        // An unusable layout does not affect other settings.
        let only_tools = serde_json::to_string(&DockState::new(vec![Tab::Tools])).unwrap();
        for dock in ["3", only_tools.as_str()] {
            let settings = load(&format!(r#"{{"export_quality": 50, "dock": {dock}}}"#));
            assert_eq!(settings.export_quality, 50);
            assert_eq!(settings.dock.iter_all_tabs().count(), 2);
        }
    }

    #[test]
    fn test_graphics_card_settings() {
        let load = |content: &str| {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().join("settings.json");
            std::fs::write(&path, content).unwrap();
            SettingsFile::load(path).1
        };
        // Older settings have no graphics card and stay automatic.
        assert_eq!(load(r#"{"export_quality": 40}"#).graphics_card, None);
        // A saved card round-trips through the file.
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        let (mut file, mut settings) = SettingsFile::load(path.clone());
        settings.graphics_card = Some(GraphicsCardSettings {
            name: "GPU".into(),
            backend: "vulkan".into(),
            vendor: 0x10de,
            device: 0x2504,
            pci_bus_id: "0000:01:00.0".into(),
        });
        file.save(&settings).unwrap();
        let read = SettingsFile::load(path).1;
        assert_eq!(read.graphics_card, settings.graphics_card);
        let identity = read.graphics_card.as_ref().unwrap().identity().unwrap();
        assert_eq!(lumenark_image::backend_key(identity.backend), "vulkan");
        assert_eq!(identity.pci_bus_id, "0000:01:00.0");
        // A damaged section means Automatic and keeps the other settings.
        for content in [
            r#"{"export_quality": 40, "graphics_card": 42}"#,
            r#"{"export_quality": 40, "graphics_card": {"name": "GPU", "backend": 3}}"#,
        ] {
            let damaged = load(content);
            assert_eq!(damaged.export_quality, 40);
            assert_eq!(damaged.graphics_card, None);
        }
        // An unknown backend key is unusable and means Automatic at startup.
        let unknown = load(
            r#"{"graphics_card": {"name": "GPU", "backend": "beos", "vendor": 1, "device": 2, "pci_bus_id": ""}}"#,
        );
        assert!(unknown.graphics_card.as_ref().unwrap().identity().is_none());
    }
}
