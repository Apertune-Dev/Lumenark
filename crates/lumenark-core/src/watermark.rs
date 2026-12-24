//! Text watermark configuration for export.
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

/// A text watermark to render onto an exported image.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WatermarkConfig {
    /// The text to render, e.g. "© 2025 Name".
    pub text: String,
    /// Where on the image to place it.
    pub position: WatermarkPosition,
    /// Text height as a fraction of the image width (e.g. 0.03 = 3%).
    /// Clamped to a sane range when rendering.
    pub scale: f32,
    /// Opacity, 0.0 (invisible) to 1.0 (fully opaque).
    pub opacity: f32,
    /// Text color.
    pub color: WatermarkColor,
}

impl Default for WatermarkConfig {
    fn default() -> Self {
        Self {
            text: String::new(),
            position: WatermarkPosition::BottomRight,
            scale: 0.03,
            opacity: 0.7,
            color: WatermarkColor::White,
        }
    }
}

impl WatermarkConfig {
    /// Whether the watermark has any text to render.
    pub fn is_empty(&self) -> bool {
        self.text.trim().is_empty()
    }
}

/// Global watermark applied on export when no project watermark overrides it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WatermarkSettings {
    /// Whether the global watermark is applied on export.
    pub enabled: bool,
    /// The watermark text and appearance.
    pub config: WatermarkConfig,
}

impl WatermarkSettings {
    /// The watermark if it is turned on and has a text.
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
            text: "© 2025 Name".into(),
            position: WatermarkPosition::BottomRight,
            scale: 0.04,
            opacity: 0.5,
            color: WatermarkColor::Black,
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
