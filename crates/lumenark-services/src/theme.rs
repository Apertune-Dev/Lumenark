//! Colors and sizes of the user interface, which can be saved and exchanged as files.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::error::ServiceError;
use crate::preset_store::{Preset, PresetStore};

/// Extension of files with a theme.
pub const THEME_EXTENSION: &str = "lumtheme";
const FORMAT: &str = "lumenark-theme";
const VERSION: u32 = 1;

/// Red, green, and blue in sRGB.
pub type Rgb = [u8; 3];

/// Text with less contrast than this is hard to read (WCAG 2, level AA).
pub const LEAST_CONTRAST: f32 = 4.5;

/// Sizes of text that make sense, in percent.
pub const TEXT_SIZES: std::ops::RangeInclusive<u16> = 80..=200;

/// The colors of panels and text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Palette {
    #[default]
    Dark,
    Gray,
    Studio,
    Light,
    Nordic,
}

/// How much space there is around everything.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Density {
    #[default]
    Comfortable,
    Compact,
}

/// How the user interface looks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "StoredTheme")]
pub struct Theme {
    /// The saved or built-in theme that it was at first. Empty if there is none.
    pub name: String,
    pub palette: Palette,
    pub accent: Rgb,
    /// The gray around the photo. It has no tint, because that would change how the colors of
    /// the photo look.
    pub canvas: u8,
    pub density: Density,
    /// In percent.
    pub text_size: u16,
}

/// A theme in the settings.
#[derive(Deserialize)]
#[serde(untagged)]
enum StoredTheme {
    /// Earlier versions had only two, which could not be changed.
    Old(OldTheme),
    New(ThemeValues),
}

#[derive(Deserialize)]
enum OldTheme {
    Dark,
    Light,
}

#[derive(Deserialize)]
#[serde(default)]
struct ThemeValues {
    name: String,
    palette: Palette,
    accent: Rgb,
    canvas: u8,
    density: Density,
    text_size: u16,
}

impl Default for ThemeValues {
    fn default() -> Self {
        let Theme {
            name,
            palette,
            accent,
            canvas,
            density,
            text_size,
        } = Theme::default();
        Self {
            name,
            palette,
            accent,
            canvas,
            density,
            text_size,
        }
    }
}

impl From<StoredTheme> for Theme {
    fn from(stored: StoredTheme) -> Self {
        match stored {
            StoredTheme::Old(OldTheme::Dark) => Self::built_in(Palette::Dark),
            StoredTheme::Old(OldTheme::Light) => Self::built_in(Palette::Nordic),
            StoredTheme::New(values) => Self {
                name: values.name,
                palette: values.palette,
                accent: values.accent,
                canvas: values.canvas,
                density: values.density,
                text_size: values
                    .text_size
                    .clamp(*TEXT_SIZES.start(), *TEXT_SIZES.end()),
            },
        }
    }
}

/// The colors of a palette.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PaletteColors {
    pub panel: Rgb,
    /// Text fields.
    pub field: Rgb,
    /// Buttons.
    pub raised: Rgb,
    pub line: Rgb,
    /// Sliders.
    pub track: Rgb,
    pub text: Rgb,
    pub weak_text: Rgb,
    pub warning: Rgb,
}

impl Palette {
    pub const ALL: [Self; 5] = [
        Self::Dark,
        Self::Gray,
        Self::Studio,
        Self::Light,
        Self::Nordic,
    ];

    pub fn is_dark(self) -> bool {
        matches!(self, Self::Dark | Self::Gray | Self::Studio)
    }

    pub fn colors(self) -> PaletteColors {
        const WARNING: Rgb = [0xff, 0x8f, 0x00];
        const DARK_WARNING: Rgb = [0xa3, 0x3f, 0x00];
        match self {
            Self::Dark => PaletteColors {
                panel: [0x1d; 3],
                field: [0x14; 3],
                raised: [0x2a; 3],
                line: [0x35; 3],
                track: [0x4a; 3],
                text: [0xe6; 3],
                weak_text: [0xa8; 3],
                warning: WARNING,
            },
            Self::Gray => PaletteColors {
                panel: [0x2d; 3],
                field: [0x22; 3],
                raised: [0x3a; 3],
                line: [0x48; 3],
                track: [0x5a; 3],
                text: [0xf0; 3],
                weak_text: [0xb8; 3],
                warning: WARNING,
            },
            Self::Studio => PaletteColors {
                panel: [0x17, 0x17, 0x1f],
                field: [0x10, 0x10, 0x16],
                raised: [0x23, 0x23, 0x2f],
                line: [0x33, 0x33, 0x4a],
                track: [0x44, 0x44, 0x5c],
                text: [0xd6, 0xdc, 0xf5],
                weak_text: [0xa0, 0xa4, 0xc4],
                warning: WARNING,
            },
            Self::Light => PaletteColors {
                panel: [0xf2; 3],
                field: [0xff; 3],
                raised: [0xe0; 3],
                line: [0xcf; 3],
                track: [0xbd; 3],
                text: [0x1f; 3],
                weak_text: [0x55; 3],
                warning: DARK_WARNING,
            },
            Self::Nordic => PaletteColors {
                panel: [0xec, 0xef, 0xf4],
                field: [0xf8, 0xf9, 0xfb],
                raised: [0xd8, 0xde, 0xe9],
                line: [0xc2, 0xca, 0xd6],
                track: [0xb3, 0xbd, 0xcb],
                text: [0x2e, 0x34, 0x40],
                weak_text: [0x4c, 0x56, 0x6a],
                warning: DARK_WARNING,
            },
        }
    }

    /// Accent colors with names that are easy to read on this palette.
    pub fn accents(self) -> [(&'static str, Rgb); 7] {
        if self.is_dark() {
            [
                ("Orange", [0xff, 0x9d, 0x33]),
                ("Yellow", [0xe5, 0xc0, 0x4a]),
                ("Green", [0x7f, 0xc4, 0x6b]),
                ("Teal", [0x4f, 0xc1, 0xb5]),
                ("Blue", [0x63, 0xad, 0xff]),
                ("Violet", [0xbb, 0x9a, 0xf7]),
                ("Pink", [0xf5, 0x8b, 0xab]),
            ]
        } else {
            [
                ("Orange", [0xa3, 0x4a, 0x00]),
                ("Yellow", [0x7a, 0x5c, 0x00]),
                ("Green", [0x2f, 0x6f, 0x2a]),
                ("Teal", [0x0f, 0x69, 0x62]),
                ("Blue", [0x3b, 0x61, 0x8e]),
                ("Violet", [0x6a, 0x48, 0xb8]),
                ("Pink", [0xa8, 0x32, 0x60]),
            ]
        }
    }
}

impl Default for Theme {
    fn default() -> Self {
        Self::built_in(Palette::default())
    }
}

impl Preset for Theme {
    fn name(&self) -> &str {
        &self.name
    }

    fn set_name(&mut self, name: String) {
        self.name = name;
    }
}

impl Theme {
    /// The theme that comes with the app for each palette.
    pub fn built_in(palette: Palette) -> Self {
        let (name, accent, canvas) = match palette {
            Palette::Dark => ("Lumenark Dark", 0, 0x14),
            Palette::Gray => ("Lumenark Gray", 4, 0x22),
            Palette::Studio => ("Studio Pro", 5, 0x14),
            Palette::Light => ("Lumenark Light", 0, 0xc9),
            Palette::Nordic => ("Nordic Light", 4, 0xc9),
        };
        Self {
            name: name.into(),
            palette,
            accent: palette.accents()[accent].1,
            canvas,
            density: Density::default(),
            text_size: 100,
        }
    }

    pub fn is_built_in_name(name: &str) -> bool {
        let mut names = Palette::ALL.into_iter().map(|p| Self::built_in(p).name);
        names.any(|other| other == name)
    }

    /// The colors of `other`. Sizes stay for the built-in themes, because they fit the user and
    /// the screen.
    pub fn switched_to(&self, other: &Self) -> Self {
        let mut theme = other.clone();
        if Self::is_built_in_name(&other.name) {
            theme.density = self.density;
            theme.text_size = self.text_size;
        }
        theme
    }

    /// The color of text on the accent color.
    pub fn on_accent(&self) -> Rgb {
        text_on(self.accent)
    }

    /// How readable text is: what it is, and its contrast.
    pub fn contrasts(&self) -> [(&'static str, f32); 4] {
        let colors = self.palette.colors();
        [
            ("Text on panels", contrast(colors.text, colors.panel)),
            (
                "Secondary text on panels",
                contrast(colors.weak_text, colors.panel),
            ),
            (
                "Accent color on panels",
                contrast(self.accent, colors.panel),
            ),
            (
                "Text on the accent color",
                contrast(self.on_accent(), self.accent),
            ),
        ]
    }

    /// Write it to a file for another computer.
    pub fn export(&self, path: &Path) -> Result<(), ServiceError> {
        let file = ThemeFile {
            format: FORMAT.into(),
            version: VERSION,
            theme: self.clone(),
        };
        let content = serde_json::to_string_pretty(&file).map_err(invalid)?;
        Ok(std::fs::write(path, content)?)
    }

    pub fn import(path: &Path) -> Result<Self, ServiceError> {
        let content = std::fs::read_to_string(path)?;
        let header: FileHeader = serde_json::from_str(&content).map_err(invalid)?;
        if header.format != FORMAT {
            return Err(ServiceError::Theme("it is another kind of file".into()));
        }
        if header.version > VERSION {
            let problem = "it was created with a newer version of Lumenark";
            return Err(ServiceError::Theme(problem.into()));
        }
        let file: ThemeFile = serde_json::from_str(&content).map_err(invalid)?;
        let mut theme = file.theme;
        theme.name = match theme.name.trim() {
            "" => "Imported".into(),
            name => name.into(),
        };
        Ok(theme)
    }
}

/// The part of a file that says whether the rest can be read.
#[derive(Deserialize)]
struct FileHeader {
    format: String,
    version: u32,
}

#[derive(Serialize, Deserialize)]
struct ThemeFile {
    format: String,
    version: u32,
    theme: Theme,
}

fn invalid(e: serde_json::Error) -> ServiceError {
    ServiceError::Theme(e.to_string())
}

/// `name`, or with a number if another theme has it.
pub fn free_theme_name(themes: &PresetStore<Theme>, name: &str) -> String {
    let numbered = (2..).map(|number| format!("{name} {number}"));
    std::iter::once(name.to_string())
        .chain(numbered)
        .find(|name| themes.find(name).is_none() && !Theme::is_built_in_name(name))
        .unwrap_or_default()
}

/// Black or white, whichever is easier to read on `background`.
pub fn text_on(background: Rgb) -> Rgb {
    const BLACK: Rgb = [0x11; 3];
    const WHITE: Rgb = [0xff; 3];
    if contrast(BLACK, background) >= contrast(WHITE, background) {
        BLACK
    } else {
        WHITE
    }
}

/// The contrast ratio of two colors as defined by WCAG 2, from 1 to 21.
pub fn contrast(a: Rgb, b: Rgb) -> f32 {
    let [a, b] = [a, b].map(brightness);
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

fn brightness(color: Rgb) -> f32 {
    let [red, green, blue] = color.map(|value| {
        let value = f32::from(value) / 255.0;
        if value <= 0.04045 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    });
    0.2126 * red + 0.7152 * green + 0.0722 * blue
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_contrast() {
        assert!((contrast([0; 3], [255; 3]) - 21.0).abs() < 1e-3);
        assert_eq!(contrast([90, 20, 7], [90, 20, 7]), 1.0);
        // The darkest gray that WCAG allows on white.
        assert!((contrast([0x76; 3], [255; 3]) - 4.54).abs() < 0.01);
        assert_eq!(text_on([255, 157, 51]), [0x11; 3]);
        assert_eq!(text_on([0x3b, 0x61, 0x8e]), [0xff; 3]);
    }

    #[test]
    fn test_everything_offered_is_readable() {
        for palette in Palette::ALL {
            let colors = palette.colors();
            for (name, accent) in palette.accents() {
                let theme = Theme {
                    accent,
                    ..Theme::built_in(palette)
                };
                for (what, contrast) in theme.contrasts() {
                    assert!(
                        contrast >= LEAST_CONTRAST,
                        "{palette:?}, {name}, {what}: {contrast}"
                    );
                }
            }
            for text in [colors.text, colors.weak_text] {
                let ratio = contrast(text, colors.raised);
                assert!(ratio >= LEAST_CONTRAST, "{palette:?}, button: {ratio}");
            }
            assert!(contrast(colors.warning, colors.panel) >= LEAST_CONTRAST);
        }
    }

    #[test]
    fn test_settings_of_older_versions() {
        let read = |json: &str| serde_json::from_str::<Theme>(json).unwrap();
        assert_eq!(read("\"Dark\""), Theme::built_in(Palette::Dark));
        assert_eq!(read("\"Light\""), Theme::built_in(Palette::Nordic));
        assert_eq!(read(r#"{"text_size": 9000}"#).text_size, 200);
        let theme = Theme {
            density: Density::Compact,
            canvas: 7,
            ..Theme::built_in(Palette::Studio)
        };
        assert_eq!(read(&serde_json::to_string(&theme).unwrap()), theme);
    }

    #[test]
    fn test_built_in_themes_keep_sizes() {
        let mine = Theme {
            name: "Mine".into(),
            density: Density::Compact,
            text_size: 125,
            ..Theme::default()
        };
        let light = mine.switched_to(&Theme::built_in(Palette::Light));
        assert_eq!(light.palette, Palette::Light);
        assert_eq!((light.density, light.text_size), (Density::Compact, 125));
        assert_eq!(
            light
                .switched_to(&Theme {
                    text_size: 90,
                    ..mine
                })
                .text_size,
            90
        );
    }

    #[test]
    fn test_files() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.lumtheme");
        let theme = Theme {
            name: "My Theme".into(),
            accent: [1, 2, 3],
            ..Theme::built_in(Palette::Light)
        };
        theme.export(&path).unwrap();
        assert_eq!(Theme::import(&path).unwrap(), theme);
        for (content, problem) in [
            (r#"{"format": "x", "version": 1}"#, "another kind"),
            (r#"{"format": "lumenark-theme", "version": 9}"#, "newer"),
            ("nothing", "theme cannot be used"),
        ] {
            std::fs::write(&path, content).unwrap();
            let error = Theme::import(&path).unwrap_err().to_string();
            assert!(error.contains(problem), "{error}");
        }

        let mut themes = PresetStore::load(dir.path().join("themes.json"));
        themes.upsert(theme);
        assert_eq!(free_theme_name(&themes, "My Theme"), "My Theme 2");
        assert_eq!(free_theme_name(&themes, "Studio Pro"), "Studio Pro 2");
        assert_eq!(free_theme_name(&themes, "Other"), "Other");
    }
}
