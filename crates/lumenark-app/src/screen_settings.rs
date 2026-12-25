//! What the user can choose for the colors of each screen.

use std::path::PathBuf;

use eframe::egui;
use lumenark_core::ColorSpace;
use lumenark_image::{Display, ImageError, Profile};
use lumenark_screen::{Colors, Screen};
use serde::{Deserialize, Serialize};

use crate::settings::Settings;

/// How a screen shows colors.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScreenColors {
    Standard(ColorSpace),
    /// ICC profile file.
    Profile(PathBuf),
}

impl Default for ScreenColors {
    fn default() -> Self {
        Self::Standard(ColorSpace::Srgb)
    }
}

impl ScreenColors {
    fn display(&self) -> Result<Display, ImageError> {
        Ok(match self {
            Self::Standard(color_space) => display(*color_space),
            Self::Profile(path) => Display::new(&Profile::read(path)?),
        })
    }

    fn name(&self) -> String {
        match self {
            Self::Standard(color_space) => color_space.name().to_string(),
            Self::Profile(path) => {
                let name = path.file_name().unwrap_or_default();
                name.to_string_lossy().into_owned()
            }
        }
    }
}

fn display(color_space: ColorSpace) -> Display {
    match color_space {
        ColorSpace::Srgb => Display::default(),
        _ => Display::new(&Profile::of(color_space)),
    }
}

/// The colors without a choice of the user.
fn automatic(colors: &Colors) -> Display {
    match colors {
        Colors::FromDisplayP3 => display(ColorSpace::DisplayP3),
        Colors::Unchanged(Some(content)) => {
            let profile = Profile::from_content(content);
            profile.map_or_else(|_| Display::default(), |profile| Display::new(&profile))
        }
        Colors::FromSrgb
        | Colors::ProbablyFromSrgb
        | Colors::Unchanged(None)
        | Colors::Unusable => Display::default(),
    }
}

/// Find out whether the app can use the profile that is set in the system.
pub fn checked(screen: Screen) -> Screen {
    if let Colors::Unchanged(Some(content)) = &screen.colors
        && let Err(e) = Profile::from_content(content)
    {
        tracing::warn!(screen = screen.name, error = %e, "Unusable profile of the screen");
        return Screen {
            colors: Colors::Unusable,
            ..screen
        };
    }
    screen
}

fn is_converted(screen: &Screen) -> bool {
    matches!(screen.colors, Colors::FromSrgb | Colors::FromDisplayP3)
}

impl Settings {
    /// What the user chose for a screen, unless it is automatic.
    fn chosen_screen_colors(&self, screen: &Screen) -> Option<&ScreenColors> {
        let for_all = (self.screen != ScreenColors::default()).then_some(&self.screen);
        self.screens.get(&screen.id).or(for_all)
    }

    /// `None` is automatic.
    pub fn choose_screen_colors(&mut self, screen: &Screen, colors: Option<ScreenColors>) {
        match colors {
            Some(colors) => {
                self.screens.insert(screen.id.clone(), colors);
            }
            None => {
                self.screens.remove(&screen.id);
                self.screen = ScreenColors::default();
            }
        }
    }

    /// Fails if the file that the user chose cannot be used.
    pub fn display_of(&self, screen: &Screen) -> Result<Display, ImageError> {
        match self.chosen_screen_colors(screen) {
            Some(colors) if !is_converted(screen) => colors.display(),
            _ => Ok(automatic(&screen.colors)),
        }
    }

    /// Render the choices for the screens that show a window. Returns whether one changed.
    pub fn ui_screens(&mut self, ui: &mut egui::Ui, screens: &[Screen]) -> bool {
        let mut is_changed = false;
        for screen in screens {
            ui.push_id(&screen.id, |ui| {
                if !screen.name.is_empty() {
                    ui.label(&screen.name);
                }
                // There are no names on macOS, because there is nothing to choose.
                if !cfg!(target_os = "macos") {
                    is_changed |= self.ui_screen(ui, screen);
                }
                ui.weak(self.screen_note(screen));
            });
            ui.add_space(4.0);
        }
        if screens.iter().any(|screen| !screen.name.is_empty()) {
            ui.weak(
                "Each screen has its own choice. For another one, move the window of Lumenark \
                 there first.",
            );
        }
        is_changed
    }

    fn ui_screen(&mut self, ui: &mut egui::Ui, screen: &Screen) -> bool {
        let before = self.chosen_screen_colors(screen).cloned();
        let mut chosen = before.clone();
        let is_enabled = !is_converted(screen);
        ui.add_enabled_ui(is_enabled, |ui| {
            ui.horizontal(|ui| ui_choice(ui, &mut chosen, is_enabled));
        });
        let is_changed = chosen != before;
        if is_changed {
            self.choose_screen_colors(screen, chosen);
        }
        is_changed
    }

    /// Where the colors come from.
    fn screen_note(&self, screen: &Screen) -> &'static str {
        match &screen.colors {
            Colors::FromDisplayP3 => {
                "macOS converts the colors for each of your screens, so there is nothing to \
                 choose. It gets them in Display P3, which contains more colors than sRGB."
            }
            Colors::FromSrgb if cfg!(target_os = "macos") => {
                "macOS converts the colors for each of your screens, so there is nothing to choose."
            }
            Colors::FromSrgb => {
                "HDR or automatic color management is on for this screen, so Windows converts the \
                 colors. Your own choice is used again when both are off."
            }
            _ if self.chosen_screen_colors(screen).is_some() => {
                "This is your own choice, whatever is set in the system."
            }
            Colors::ProbablyFromSrgb => {
                "Your desktop converts the colors for the screen and expects sRGB. Only choose \
                 something else if you know that yours does not do that."
            }
            Colors::Unchanged(None) => {
                "No color profile is set for this screen in the system, so sRGB is used."
            }
            Colors::Unusable => {
                "The color profile that is set in the system cannot be used, so sRGB is used."
            }
            Colors::Unchanged(Some(_)) => {
                "The color profile that is set for this screen in the system is used."
            }
        }
    }
}

fn ui_choice(ui: &mut egui::Ui, chosen: &mut Option<ScreenColors>, is_enabled: bool) {
    const AUTOMATIC: &str = "Automatic";
    let name = match chosen {
        Some(colors) if is_enabled => colors.name(),
        _ => AUTOMATIC.to_string(),
    };
    egui::ComboBox::from_id_salt("screen")
        .selected_text(name)
        .show_ui(ui, |ui| {
            ui.selectable_value(chosen, None, AUTOMATIC);
            // Screens cannot show all colors of the larger ones.
            for color_space in [
                ColorSpace::Srgb,
                ColorSpace::DisplayP3,
                ColorSpace::AdobeRgb,
            ] {
                let colors = Some(ScreenColors::Standard(color_space));
                ui.selectable_value(chosen, colors, color_space.name());
            }
        })
        .response
        .on_hover_text("The colors your screen can show");
    let button = ui.button("Profile…");
    if button
        .on_hover_text("Use the profile of a calibrated screen (ICC file)")
        .clicked()
        && let Some(path) = pick_profile()
    {
        *chosen = Some(ScreenColors::Profile(path));
    }
}

fn pick_profile() -> Option<PathBuf> {
    rfd::FileDialog::new()
        .add_filter("Color profiles", &["icc", "icm", "ICC", "ICM"])
        .pick_file()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn name(settings: &Settings, screen: &Screen) -> Option<String> {
        settings
            .chosen_screen_colors(screen)
            .map(ScreenColors::name)
    }

    #[test]
    fn test_each_screen_has_its_own_choice() {
        let [first, second] = ["1", "2"].map(|id| Screen::unknown(id, Colors::Unchanged(None)));
        let mut settings = Settings::default();
        assert_eq!(name(&settings, &first), None);
        let p3 = ScreenColors::Standard(ColorSpace::DisplayP3);
        settings.choose_screen_colors(&first, Some(p3));
        assert_eq!(name(&settings, &first).unwrap(), "Display P3");
        assert_eq!(name(&settings, &second), None);
        // sRGB is different from automatic.
        let srgb = ScreenColors::Standard(ColorSpace::Srgb);
        settings.choose_screen_colors(&second, Some(srgb));
        assert_eq!(name(&settings, &second).unwrap(), "sRGB");
        settings.choose_screen_colors(&second, None);
        assert_eq!(name(&settings, &second), None);
        assert_eq!(settings.screens.len(), 1);
    }

    #[test]
    fn test_choice_of_an_earlier_version() {
        let screen = Screen::unknown("1", Colors::Unchanged(None));
        let mut settings = Settings {
            screen: ScreenColors::Profile("/a/screen.icc".into()),
            ..Settings::default()
        };
        assert_eq!(name(&settings, &screen).unwrap(), "screen.icc");
        assert!(settings.display_of(&screen).is_err());
        settings.choose_screen_colors(&screen, None);
        assert_eq!(name(&settings, &screen), None);
        assert!(settings.display_of(&screen).is_ok());
    }

    #[test]
    fn test_choice_is_not_used_if_the_system_converts() {
        let mut settings = Settings::default();
        for colors in [Colors::FromSrgb, Colors::FromDisplayP3] {
            let screen = Screen::unknown("1", colors);
            let missing = ScreenColors::Profile("/a/screen.icc".into());
            settings.choose_screen_colors(&screen, Some(missing));
            assert!(settings.display_of(&screen).is_ok());
        }
    }

    #[test]
    fn test_damaged_profile_of_the_system() {
        let screen = Screen::unknown("1", Colors::Unchanged(Some(vec![1; 200])));
        assert!(Settings::default().display_of(&screen).is_ok());
        let screen = checked(screen);
        let settings = Settings::default();
        assert!(settings.display_of(&screen).is_ok());
        assert!(settings.screen_note(&screen).contains("cannot be used"));
    }
}
