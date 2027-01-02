//! Watermark configuration for export: a text or a logo.
//!
//! A watermark is rendered onto the exported image only; the original file
//! and the catalog edit are never modified. The configuration serializes to
//! JSON so it can be stored in the catalog (e.g. per project).

use serde::{Deserialize, Serialize};

/// Where on the image the watermark is placed (3x3 grid).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WatermarkPosition {
    TopLeft,
    #[default]
    TopCenter,
    TopRight,
    CenterLeft,
    Center,
    CenterRight,
    BottomLeft,
    BottomCenter,
    BottomRight,
}

impl WatermarkPosition {
    /// All positions, for pickers.
    pub const ALL: [WatermarkPosition; 9] = [
        WatermarkPosition::TopLeft,
        WatermarkPosition::TopCenter,
        WatermarkPosition::TopRight,
        WatermarkPosition::CenterLeft,
        WatermarkPosition::Center,
        WatermarkPosition::CenterRight,
        WatermarkPosition::BottomLeft,
        WatermarkPosition::BottomCenter,
        WatermarkPosition::BottomRight,
    ];

    /// Short label for UI.
    pub fn name(self) -> &'static str {
        match self {
            WatermarkPosition::TopLeft => "Top left",
            WatermarkPosition::TopCenter => "Top center",
            WatermarkPosition::TopRight => "Top right",
            WatermarkPosition::CenterLeft => "Center left",
            WatermarkPosition::Center => "Center",
            WatermarkPosition::CenterRight => "Center right",
            WatermarkPosition::BottomLeft => "Bottom left",
            WatermarkPosition::BottomCenter => "Bottom center",
            WatermarkPosition::BottomRight => "Bottom right",
        }
    }
}

/// What a watermark shows.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WatermarkKind {
    #[default]
    Text,
    Logo,
}

/// A picture that the user chose as a watermark. The app keeps a copy of it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WatermarkLogo {
    /// Name of the copy in the folder for logos, made from its content.
    pub file: String,
    /// Name of the file that the user chose, for display.
    pub name: String,
}

/// Text color of the watermark, in linear light.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WatermarkColor {
    #[default]
    White,
    Black,
}

impl WatermarkColor {
    /// Linear-light RGB of the color.
    pub fn linear_rgb(self) -> [f32; 3] {
        match self {
            WatermarkColor::White => [1.0, 1.0, 1.0],
            WatermarkColor::Black => [0.0, 0.0, 0.0],
        }
    }

    /// Short label for UI.
    pub fn name(self) -> &'static str {
        match self {
            WatermarkColor::White => "White",
            WatermarkColor::Black => "Black",
        }
    }
}

/// A watermark to render onto an exported image.
///
/// What belongs to the other [kind](WatermarkKind) is kept, so that switching does not lose it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WatermarkConfig {
    pub kind: WatermarkKind,
    /// The text to render, e.g. "© 2025 Name". It can have several lines.
    pub text: String,
    /// Family name of a font of the system. `None` is the font of the app.
    pub font: Option<String>,
    /// Text color.
    pub color: WatermarkColor,
    pub logo: Option<WatermarkLogo>,
    /// Where on the image to place it.
    pub position: WatermarkPosition,
    /// How far it is moved from there to the right and down, as fractions of the image width and
    /// height. It always stays inside of the image.
    pub offset: [f32; 2],
    /// Height of a line of text as a fraction of the image width (e.g. 0.03 = 3%).
    /// Clamped to a sane range when rendering.
    pub scale: f32,
    /// Width of a logo as a fraction of the image width.
    pub logo_scale: f32,
    /// Opacity, 0.0 (invisible) to 1.0 (fully opaque).
    pub opacity: f32,
}

impl Default for WatermarkConfig {
    fn default() -> Self {
        Self {
            kind: WatermarkKind::Text,
            text: String::new(),
            font: None,
            color: WatermarkColor::White,
            logo: None,
            position: WatermarkPosition::BottomRight,
            offset: [0.0; 2],
            scale: 0.03,
            logo_scale: 0.15,
            opacity: 0.7,
        }
    }
}

impl WatermarkConfig {
    /// Whether the user wants none. A logo that is not chosen yet does not count, because photos must
    /// not be exported without it by accident.
    pub fn is_empty(&self) -> bool {
        self.kind == WatermarkKind::Text && self.text.trim().is_empty()
    }

    /// Whether something was entered that must not get lost, also for the other kind.
    pub fn has_content(&self) -> bool {
        self.kind == WatermarkKind::Logo || !self.text.trim().is_empty() || self.logo.is_some()
    }

    /// The text in one line, or the name of the logo.
    pub fn label(&self) -> String {
        match self.kind {
            WatermarkKind::Text => {
                let lines = self.text.lines().map(str::trim);
                let lines: Vec<_> = lines.filter(|line| !line.is_empty()).collect();
                lines.join(" ")
            }
            WatermarkKind::Logo => self
                .logo
                .as_ref()
                .map_or_else(String::new, |logo| logo.name.clone()),
        }
    }
}

/// Global watermark applied on export when no project watermark overrides it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WatermarkSettings {
    /// Whether the global watermark is applied on export.
    pub enabled: bool,
    /// What the watermark shows, and how.
    pub config: WatermarkConfig,
}

impl WatermarkSettings {
    /// The watermark if it is turned on and not empty.
    pub fn active(&self) -> Option<&WatermarkConfig> {
        (self.enabled && !self.config.is_empty()).then_some(&self.config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_serde_round_trip() {
        let config = WatermarkConfig {
            kind: WatermarkKind::Logo,
            text: "© 2025 Name".into(),
            font: Some("Noto Serif".into()),
            color: WatermarkColor::Black,
            logo: Some(WatermarkLogo {
                file: "0a1b.png".into(),
                name: "Studio.png".into(),
            }),
            position: WatermarkPosition::BottomLeft,
            offset: [0.1, -0.05],
            scale: 0.04,
            logo_scale: 0.2,
            opacity: 0.5,
        };
        let json = serde_json::to_string(&config).unwrap();
        let parsed: WatermarkConfig = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed, config);
    }

    #[test]
    fn test_config_default_on_missing_fields() {
        // Older or partial JSON keeps the defaults for missing fields.
        let parsed: WatermarkConfig = serde_json::from_str(r#"{"text":"Hi"}"#).unwrap();
        assert_eq!(parsed.text, "Hi");
        assert_eq!(parsed.position, WatermarkPosition::BottomRight);
        assert_eq!(parsed.scale, 0.03);
        assert_eq!(parsed.opacity, 0.7);
        assert_eq!(parsed.color, WatermarkColor::White);
        // Saved before there were logos.
        assert_eq!(parsed.kind, WatermarkKind::Text);
        assert_eq!((parsed.offset, parsed.font), ([0.0; 2], None));
    }

    #[test]
    fn test_kind_decides_what_is_empty_and_its_label() {
        let mut config = WatermarkConfig {
            text: "Studio \n\n Example".into(),
            ..WatermarkConfig::default()
        };
        assert_eq!(config.label(), "Studio Example");
        config.kind = WatermarkKind::Logo;
        assert!(!config.is_empty(), "the logo is not chosen yet");
        assert_eq!(config.label(), "");
        config.logo = Some(WatermarkLogo {
            file: "0a1b.png".into(),
            name: "Studio.png".into(),
        });
        assert!(!config.is_empty());
        assert_eq!(config.label(), "Studio.png");
        config.kind = WatermarkKind::Text;
        config.text.clear();
        assert!(config.is_empty() && config.has_content());
    }

    #[test]
    fn test_empty_text() {
        assert!(WatermarkConfig::default().is_empty());
        assert!(
            WatermarkConfig {
                text: "   ".into(),
                ..WatermarkConfig::default()
            }
            .is_empty()
        );
        assert!(
            !WatermarkConfig {
                text: "x".into(),
                ..WatermarkConfig::default()
            }
            .is_empty()
        );
    }
}
