//! The screen on which the second window opens, and what happens when it is unplugged.

use std::time::{Duration, Instant};

use eframe::egui;
use serde::{Deserialize, Serialize};

use crate::app::LumenarkApp;
use crate::controls::segmented;
use crate::localization::{Localizer, MessageArgs, MessageId};

/// Desktops do not tell the app that a screen was connected or removed.
const TIME_BETWEEN_CHECKS: Duration = Duration::from_secs(2);

/// How a screen is recognized.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ScreenName {
    /// Manufacturer and model, if the system tells them.
    pub name: String,
    /// Where it is connected, or how the system calls it.
    pub connector: String,
}

/// Which photo the second window shows.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum SecondWindowSource {
    /// The open photo, or the selected one of the Library.
    #[default]
    Selection,
    /// The newest photo of a tethered session or a watched folder.
    LatestCapture,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SecondScreen {
    pub source: SecondWindowSource,
    /// The window fills this screen. `None` leaves the place to the desktop.
    pub screen: Option<ScreenName>,
    /// Whether another screen of the same model was connected, so that only the connector tells
    /// them apart.
    pub has_twin: bool,
    /// Whether the window opens with the app if the screen is connected.
    pub opens_with_app: bool,
}

/// The screens that are connected now, in the order of the window library.
#[derive(Default)]
pub(crate) struct SecondScreens {
    connected: Vec<ScreenName>,
    /// Their sizes in pixels.
    sizes: Vec<[u32; 2]>,
    /// What the window library said last: connectors and sizes. On Wayland, it contains screens
    /// twice, and some that are gone, but it changes with every change (`winit` 0.30).
    answer: Vec<(String, [u32; 2])>,
    checked_at: Option<Instant>,
    /// Whether the window comes back with the screen.
    is_waiting: bool,
}

impl ScreenName {
    /// The name for the user. The name and the connector are raw values; only
    /// their presentation comes from the catalog.
    fn label(&self, localization: &Localizer) -> String {
        let connector = self.connector.trim_start_matches(r"\\.\");
        if self.name.is_empty() {
            connector.to_string()
        } else {
            let args = MessageArgs::new()
                .with("name", self.name.as_str())
                .with("connector", connector);
            localization.format(MessageId::ScreensSecondScreenLabel, &args)
        }
    }
}

/// The index of the chosen screen. The same model counts at another connector as well, because
/// cables move, but not if there were two of them.
fn find(connected: &[ScreenName], chosen: &SecondScreen) -> Option<usize> {
    let wanted = chosen.screen.as_ref()?;
    let exact = connected.iter().position(|screen| screen == wanted);
    exact.or_else(|| {
        let is_known = !wanted.name.is_empty() && !chosen.has_twin;
        let is_same = |screen: &ScreenName| is_known && screen.name == wanted.name;
        connected.iter().position(is_same)
    })
}

impl SecondScreens {
    pub fn index_of(&self, chosen: &SecondScreen) -> Option<usize> {
        find(&self.connected, chosen)
    }

    fn has_twin(&self, wanted: &ScreenName) -> bool {
        let is_same = |screen: &&ScreenName| screen.name == wanted.name;
        self.connected.iter().filter(is_same).count() > 1
    }

    /// The user decided whether the window is open.
    pub fn stop_waiting(&mut self) {
        self.is_waiting = false;
    }

    /// Ask for the screens from time to time. Returns whether this was the first time.
    fn update(&mut self, frame: &eframe::Frame, is_wayland: bool) -> bool {
        let is_recent = |at: Instant| at.elapsed() < TIME_BETWEEN_CHECKS;
        if self.checked_at.is_some_and(is_recent) {
            return false;
        }
        let is_first = self.checked_at.replace(Instant::now()).is_none();
        let Some(window) = frame.winit_window() else {
            return is_first;
        };
        let answer: Vec<_> = window
            .available_monitors()
            .map(|monitor| (monitor.name().unwrap_or_default(), monitor.size().into()))
            .collect();
        if answer == self.answer {
            return is_first;
        }
        self.connected.clear();
        self.sizes.clear();
        if is_wayland {
            match lumenark_screen::named_screens_on_wayland() {
                Ok(screens) => {
                    for screen in screens {
                        self.sizes.push(screen.size);
                        self.connected.push(ScreenName {
                            name: screen.name,
                            connector: screen.connector,
                        });
                    }
                }
                Err(e) => tracing::warn!(error = %e, "Failed to read the names of the screens"),
            }
        } else {
            for (connector, size) in &answer {
                self.sizes.push(*size);
                self.connected.push(ScreenName {
                    name: String::new(),
                    connector: connector.clone(),
                });
            }
        }
        self.answer = answer;
        is_first
    }
}

impl LumenarkApp {
    /// Open the second window with the app, close it when its screen is unplugged, and open it
    /// again when the screen is back.
    pub(crate) fn follow_second_screen(&mut self, ctx: &egui::Context, frame: &eframe::Frame) {
        let is_first = self
            .second_screens
            .update(frame, self.main_screen.is_wayland());
        let chosen = &self.settings.second_screen;
        let index = self.second_screens.index_of(chosen);
        let is_on_screen = self.has_second_window() && self.second_window.monitor.is_some();
        // While all screens sleep, there can be none for a moment.
        let is_gone = is_on_screen && index.is_none() && !self.second_screens.connected.is_empty();
        if is_gone && chosen.screen.is_some() {
            self.close_second_window();
            self.second_screens.is_waiting = true;
            self.show_message(
                MessageId::StatusSecondScreenDisconnected,
                &MessageArgs::new(),
            );
        } else if index.is_some()
            && !self.has_second_window()
            && (self.second_screens.is_waiting || (is_first && chosen.opens_with_app))
        {
            self.second_screens.is_waiting = false;
            self.open_second_window();
        }
        if is_on_screen || self.second_screens.is_waiting {
            ctx.request_repaint_after(TIME_BETWEEN_CHECKS);
        }
    }

    /// Render the choice of what the second window shows.
    pub(crate) fn ui_second_window_source(&mut self, ui: &mut egui::Ui) {
        let localization = &self.localization;
        let selected = localization.text(MessageId::ScreensSecondWindowSourceSelection);
        let latest = localization.text(MessageId::ScreensSecondWindowSourceLatest);
        let choices = [
            (SecondWindowSource::Selection, selected.as_str()),
            (SecondWindowSource::LatestCapture, latest.as_str()),
        ];
        ui.scope(|ui| segmented(ui, &mut self.settings.second_screen.source, &choices))
            .response
            .on_hover_text(localization.text(MessageId::ScreensSecondWindowSourceHint));
    }

    /// Render the choice of the screen.
    pub(crate) fn ui_second_screen(&mut self, ui: &mut egui::Ui) {
        let localization = self.localization.clone();
        let desktop = localization.text(MessageId::ScreensSecondScreenDesktop);

        let connected = &self.second_screens.connected;
        let mut chosen = self.settings.second_screen.screen.clone();
        let settings = &self.settings.second_screen;
        let is_missing = chosen.is_some() && self.second_screens.index_of(settings).is_none();
        let text = match &chosen {
            Some(screen) if is_missing => {
                let label = screen.label(&localization);
                let args = MessageArgs::new().with("screen", label.as_str());
                localization.format(MessageId::ScreensSecondScreenMissing, &args)
            }
            Some(screen) => screen.label(&localization),
            None => desktop.clone(),
        };
        egui::ComboBox::from_id_salt("second_screen")
            .selected_text(text)
            .width(240.0)
            .truncate()
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut chosen, None, desktop);
                for (screen, [width, height]) in connected.iter().zip(&self.second_screens.sizes) {
                    let label = screen.label(&localization);
                    let width = width.to_string();
                    let height = height.to_string();
                    let args = MessageArgs::new()
                        .with("screen", label.as_str())
                        .with("width", width.as_str())
                        .with("height", height.as_str());
                    let label = localization.format(MessageId::ScreensSecondScreenSize, &args);
                    ui.selectable_value(&mut chosen, Some(screen.clone()), label);
                }
            })
            .response
            .on_hover_text(localization.text(MessageId::ScreensSecondScreenHint));
        if chosen != self.settings.second_screen.screen {
            let screens = &self.second_screens;
            let settings = &mut self.settings.second_screen;
            settings.has_twin = chosen.as_ref().is_some_and(|it| screens.has_twin(it));
            settings.screen = chosen;
            let is_connected = screens.index_of(settings).is_some();
            // An open window moves there. It has to be a new one, because the window library counts
            // screens in another way for those that are open.
            self.second_screens.is_waiting = self.has_second_window() && is_connected;
            if self.second_screens.is_waiting {
                self.close_second_window();
                ui.ctx().request_repaint();
            }
            self.second_window.monitor = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_screens_are_recognized() {
        let screen = |name: &str, connector: &str| ScreenName {
            name: name.into(),
            connector: connector.into(),
        };
        let find_in = |list: &[ScreenName], wanted: &ScreenName, has_twin| {
            let chosen = SecondScreen {
                screen: Some(wanted.clone()),
                has_twin,
                ..Default::default()
            };
            find(list, &chosen)
        };
        let tablet = screen("XPP Artist Ultra 16", "DP-3");
        let list = [screen("DEL U2720Q", "DP-1"), tablet.clone()];
        assert_eq!(find_in(&list, &tablet, false), Some(1));
        // The cable is in another socket, and another screen took the old one.
        let other = screen("DEL U2720Q", "DP-3");
        let moved = [other, screen("XPP Artist Ultra 16", "DP-1")];
        assert_eq!(find_in(&moved, &tablet, false), Some(1));
        assert_eq!(find_in(&list[..1], &tablet, false), None);
        // Two of the same model. If one is unplugged, the other must not be covered.
        let twins = [screen("DEL U2720Q", "DP-1"), screen("DEL U2720Q", "DP-2")];
        assert_eq!(find_in(&twins, &twins[1], true), Some(1));
        assert_eq!(find_in(&twins[..1], &twins[1], true), None);
        // Systems that only tell a connector.
        let unnamed = [screen("", "DISPLAY1"), screen("", "DISPLAY2")];
        assert_eq!(find_in(&unnamed, &unnamed[1], false), Some(1));
        assert_eq!(find_in(&unnamed, &screen("", "DISPLAY3"), false), None);
        assert_eq!(find(&list, &SecondScreen::default()), None);
    }

    #[test]
    fn the_source_is_saved_and_older_settings_follow_the_selection() {
        let older = r#"{"screen":{"name":"DEL U2720Q","connector":"DP-1"},"opens_with_app":true}"#;
        let mut settings: SecondScreen = serde_json::from_str(older).unwrap();
        assert_eq!(settings.source, SecondWindowSource::Selection);
        assert!(settings.opens_with_app);
        settings.source = SecondWindowSource::LatestCapture;
        let saved = serde_json::to_string(&settings).unwrap();
        assert_eq!(
            serde_json::from_str::<SecondScreen>(&saved).unwrap(),
            settings
        );
    }

    #[test]
    fn exact_english_for_the_second_screen_messages() {
        let localization = Localizer::bootstrap();
        // Raw names and connectors stay verbatim; only the presentation is
        // formatted. The Windows device prefix is trimmed as before.
        let named = ScreenName {
            name: "DEL U2720Q".into(),
            connector: r"\\.\DISPLAY1".into(),
        };
        assert_eq!(named.label(&localization), "DEL U2720Q (DISPLAY1)");
        let unnamed = ScreenName {
            name: String::new(),
            connector: "DP-3".into(),
        };
        assert_eq!(unnamed.label(&localization), "DP-3");

        let label = named.label(&localization);
        let args = MessageArgs::new().with("screen", label.as_str());
        assert_eq!(
            localization.format(MessageId::ScreensSecondScreenMissing, &args),
            "DEL U2720Q (DISPLAY1), not connected"
        );
        let width = 2560.to_string();
        let height = 1440.to_string();
        let args = MessageArgs::new()
            .with("screen", label.as_str())
            .with("width", width.as_str())
            .with("height", height.as_str());
        assert_eq!(
            localization.format(MessageId::ScreensSecondScreenSize, &args),
            "DEL U2720Q (DISPLAY1), 2560 × 1440"
        );
        for (id, expected) in [
            (
                MessageId::ScreensSecondScreenDesktop,
                "Where the desktop puts it",
            ),
            (
                MessageId::ScreensSecondScreenHint,
                "The window fills this screen when it opens",
            ),
            (
                MessageId::StatusSecondScreenDisconnected,
                "The screen of the second window was disconnected",
            ),
        ] {
            assert_eq!(localization.text(id), expected, "{id:?}");
        }
    }
}
