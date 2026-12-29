//! Knows which screens show the windows, and their colors (ADR-035) and dynamic range (ADR-037).

use std::sync::Arc;
use std::time::{Duration, Instant};

use eframe::egui::{Context, ViewportId};
use lumenark_image::Display;
use lumenark_screen::{Place, Screen};
use wgpu::rwh::{HasWindowHandle, RawWindowHandle};

use crate::app::LumenarkApp;
use crate::background::Background;
use crate::localization::MessageId;
use crate::screens::settings::checked;
use crate::tasks::TaskError;

/// The user can change the settings of the system, or turn on HDR.
const TIME_BETWEEN_CHECKS: Duration = Duration::from_secs(2);
/// The same after a window was moved.
const TIME_WHILE_MOVING: Duration = Duration::from_millis(250);

/// The screen that shows most of a window.
pub struct WindowScreen {
    is_wayland: bool,
    screen: Screen,
    /// What the system said, without checking the profile.
    answer: Screen,
    /// Where the window was during the last check.
    place: Place,
    check: Option<Background<Screen>>,
    checked_at: Instant,
}

impl WindowScreen {
    /// Begins with the main screen, because windows have no place before they are shown.
    pub fn new(window: &impl HasWindowHandle) -> Self {
        let handle = window.window_handle().map(|handle| handle.as_raw());
        let is_wayland = matches!(handle, Ok(RawWindowHandle::Wayland(_)));
        let place = if is_wayland {
            Place::Wayland
        } else {
            Place::Desktop(None)
        };
        let answer = look_at(place, false);
        Self {
            is_wayland,
            screen: checked(answer.clone()),
            answer,
            place,
            check: None,
            checked_at: Instant::now(),
        }
    }

    /// For another window of the app.
    pub fn another(&self) -> Self {
        Self {
            is_wayland: self.is_wayland,
            screen: self.screen.clone(),
            answer: self.answer.clone(),
            place: self.place,
            check: None,
            checked_at: self.checked_at,
        }
    }

    pub fn is_wayland(&self) -> bool {
        self.is_wayland
    }

    pub fn screen(&self) -> &Screen {
        &self.screen
    }

    /// Check again from time to time while the window is drawn. `ctx` has to be that of the
    /// window. `is_hdr` tells whether a window of the app has a high dynamic range. Returns whether
    /// the answer changed.
    pub fn update(&mut self, ctx: &Context, is_hdr: bool) -> bool {
        // Both have the same answer for all screens.
        if self.is_wayland || cfg!(target_os = "macos") {
            return cfg!(target_os = "macos") && self.finish(Ok(look_at(self.place, is_hdr)));
        }
        if let Some(result) = self.check.as_ref().and_then(Background::result) {
            self.check = None;
            return self.finish(result);
        }
        if self.check.is_some() {
            return false;
        }
        let place = place_of(ctx).unwrap_or(self.place);
        let wait = if place == self.place {
            TIME_BETWEEN_CHECKS
        } else {
            TIME_WHILE_MOVING
        };
        let elapsed = self.checked_at.elapsed();
        if elapsed >= wait {
            self.checked_at = Instant::now();
            self.place = place;
            let check = move || Ok::<_, TaskError>(look_at(place, is_hdr));
            self.check = Some(Background::start(ctx, check));
        } else if place != self.place {
            ctx.request_repaint_after_for(wait - elapsed, ViewportId::ROOT);
        }
        false
    }

    fn finish(&mut self, result: Result<Screen, TaskError>) -> bool {
        match result {
            Ok(answer) if answer == self.answer => false,
            Ok(answer) => {
                self.screen = checked(answer.clone());
                self.answer = answer;
                true
            }
            Err(e) => {
                tracing::warn!(error = %e, "Failed to check the colors of the screen");
                false
            }
        }
    }
}

/// `None` while the window is minimized.
fn place_of(ctx: &Context) -> Option<Place> {
    ctx.input(|input| {
        let middle = input.viewport().outer_rect?.center() * input.pixels_per_point();
        Some(Place::Desktop(Some([middle.x as i32, middle.y as i32])))
    })
}

fn look_at(place: Place, is_hdr: bool) -> Screen {
    // Windows with a high dynamic range already contain all colors, and must not be marked.
    if !is_hdr && lumenark_screen::mark_windows_as_display_p3() {
        Screen::unknown("macos", lumenark_screen::Colors::FromDisplayP3)
    } else {
        Screen::at(place)
    }
}

impl LumenarkApp {
    /// Notice when the main window moved to another screen, or the settings of the system changed.
    pub(crate) fn follow_screen(&mut self, ctx: &Context) {
        let is_hdr = self.is_any_window_hdr();
        let has_new_colors = self.main_screen.update(ctx, is_hdr);
        if self.main_hdr.update(ctx, &self.settings.hdr) || has_new_colors {
            self.apply_screen();
        }
    }

    /// Show photos with the colors of the screens. The user can choose others than the system says.
    pub(crate) fn apply_screen(&mut self) {
        let screen = self.main_screen.screen().clone();
        let display = self.display_of(screen, self.main_hdr.headroom());
        self.renderer.set_display(display);
        self.apply_second_screen();
        self.invalidate_previews();
        self.compare_preview.invalidate();
        self.layer_thumbnails.invalidate();
        self.look_panel.count_new_screen();
        self.library.thumbnails.invalidate_all();
    }

    /// The same for the second window.
    pub(crate) fn apply_second_screen(&mut self) {
        let screen = self.second_window.screen.screen().clone();
        let headroom = self.second_window.hdr.headroom();
        let is_same = screen == *self.main_screen.screen() && headroom == self.main_hdr.headroom();
        let display = (!is_same).then(|| Arc::new(self.display_of(screen, headroom)));
        self.second_window.preview.set_display(display);
    }

    pub(crate) fn is_any_window_hdr(&self) -> bool {
        [&self.main_hdr, &self.second_window.hdr]
            .iter()
            .any(|hdr| hdr.headroom().is_some())
    }

    /// `headroom` is that of a window with a high dynamic range.
    fn display_of(&mut self, screen: Screen, headroom: Option<f32>) -> Display {
        if let Some(headroom) = headroom {
            return Display::bright(headroom);
        }
        self.settings.display_of(&screen).unwrap_or_else(|e| {
            self.show_message_error(MessageId::ErrorScreenColorProfile, &e);
            self.settings.choose_screen_colors(&screen, None);
            self.settings.display_of(&screen).unwrap_or_default()
        })
    }
}

#[cfg(test)]
mod tests {
    use lumenark_screen::Colors;

    use super::*;
    use crate::localization::{Localizer, MessageArgs, TECHNICAL_DETAILS};

    #[test]
    fn test_only_changes_are_reported() {
        let first = Screen::unknown("1", Colors::Unchanged(None));
        let second = Screen::unknown("2", Colors::Unchanged(None));
        let mut window = WindowScreen {
            is_wayland: false,
            screen: first.clone(),
            answer: first.clone(),
            place: Place::Desktop(None),
            check: None,
            checked_at: Instant::now(),
        };
        assert!(!window.finish(Ok(first)));
        assert!(window.finish(Ok(second.clone())));
        assert!(!window.finish(Err("no".into())));
        assert_eq!(*window.screen(), second);
        assert_eq!(*window.another().screen(), second);
    }

    #[test]
    fn exact_english_for_the_screen_color_profile_error() {
        let localization = Localizer::bootstrap();
        let args = MessageArgs::new().with(TECHNICAL_DETAILS, "disk failure");
        assert_eq!(
            localization.format(MessageId::ErrorScreenColorProfile, &args),
            "The color profile of the screen cannot be used: disk failure"
        );
    }
}
