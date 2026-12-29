//! Photos that are brighter than white on screens with a high dynamic range (ADR-037).

use std::time::{Duration, Instant};

use eframe::egui::{self, Context};
use eframe::egui_wgpu::hdr::{HdrOutput, HdrSupport, HdrWindows};
use lumenark_screen::HdrScreen;
use serde::{Deserialize, Serialize};
use wgpu::rwh::{HasWindowHandle, RawWindowHandle};

use crate::app::LumenarkApp;
use crate::background::Background;
use crate::develop::tool_bar::{Icon, view_button};
use crate::localization::{Localizer, MessageArgs, MessageId};
use crate::toggle::ToggleUi;

/// The user can turn on HDR in the settings of the system.
const TIME_BETWEEN_CHECKS: Duration = Duration::from_secs(2);
/// How many times brighter than white the screen gets if nobody knows. 800 cd/m² for the usual
/// white, which most screens for HDR can show in a part of the picture.
const USUAL_HEADROOM: f32 = 4.0;
/// Less than this is not worth it.
const LEAST_HEADROOM: f32 = 1.05;
/// White in windows with the brightness of HDR10. Desktops convert this to their own white.
const PQ_WHITE: f32 = 203.0;
/// White in linear windows on Windows, in candela per square metre.
const LINEAR_WHITE: f32 = 80.0;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HdrSettings {
    pub is_on: bool,
    /// The highest brightness of the screen in candela per square metre. Only used on Wayland if
    /// the desktop does not know it.
    pub peak: Option<u32>,
}

/// How a window can be brighter than white.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Range {
    output: HdrOutput,
    headroom: f32,
}

/// The dynamic range of a window.
pub struct WindowHdr {
    windows: Option<HdrWindows>,
    is_wayland: bool,
    /// Only on Wayland, where the graphics library does not know the screen.
    screens: Vec<HdrScreen>,
    check: Option<Background<Vec<HdrScreen>>>,
    checked_at: Option<Instant>,
    /// `None` if the screen has none.
    possible: Option<Range>,
    is_on: bool,
}

impl WindowHdr {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let handle = cc.window_handle().map(|handle| handle.as_raw());
        let state = cc.wgpu_render_state.as_ref();
        Self::with(
            state.map(|state| state.hdr.clone()),
            matches!(handle, Ok(RawWindowHandle::Wayland(_))),
        )
    }

    fn with(windows: Option<HdrWindows>, is_wayland: bool) -> Self {
        Self {
            windows,
            is_wayland,
            screens: Vec::new(),
            check: None,
            checked_at: None,
            possible: None,
            is_on: false,
        }
    }

    /// For another window of the app.
    pub fn another(&self) -> Self {
        Self::with(self.windows.clone(), self.is_wayland)
    }

    /// How many times brighter than white photos can be. `None` if the window has the usual range.
    pub fn headroom(&self) -> Option<f32> {
        let range = self.possible.filter(|_| self.is_on)?;
        Some(range.headroom)
    }

    /// Check from time to time while the window is drawn, and change it. `ctx` has to be that of
    /// the window. Returns whether the headroom changed.
    pub fn update(&mut self, ctx: &Context, settings: &HdrSettings) -> bool {
        let Some(windows) = self.windows.clone() else {
            return false;
        };
        let before = self.headroom();
        if self.is_wayland {
            self.check_wayland(ctx);
        }
        let id = ctx.viewport_id();
        let possible = windows.support(id).and_then(|support| {
            if self.is_wayland {
                let screen = screen_of(&self.screens, size_of_screen(ctx))?;
                range_on_wayland(&support, screen, settings.peak)
            } else {
                range_of(&support)
            }
        });
        // It changes all the time on some screens, for example with the light in the room.
        let is_same = match (possible, self.possible) {
            (Some(new), Some(old)) => {
                new.output == old.output && (new.headroom / old.headroom - 1.0).abs() < 0.03
            }
            (new, old) => new == old,
        };
        if !is_same {
            self.possible = possible;
        }
        self.is_on = settings.is_on;
        let output = self.possible.filter(|_| self.is_on);
        windows.set(id, output.map(|range| range.output));
        self.headroom() != before
    }

    fn check_wayland(&mut self, ctx: &Context) {
        if let Some(result) = self.check.as_ref().and_then(Background::result) {
            self.check = None;
            self.screens = result.unwrap_or_else(|e| {
                tracing::warn!(error = %e, "Failed to check the dynamic range of the screens");
                Vec::new()
            });
        }
        let is_old = |time: Instant| time.elapsed() >= TIME_BETWEEN_CHECKS;
        if self.check.is_none() && self.checked_at.is_none_or(is_old) {
            self.checked_at = Some(Instant::now());
            let check = lumenark_screen::hdr_screens_on_wayland;
            self.check = Some(Background::start(ctx, check));
        }
    }

    /// Why there is no high dynamic range, as a stable key of
    /// [`MessageId::ScreensHdrProblem`], for the user.
    fn problem(&self) -> Option<&'static str> {
        if self.possible.is_some() {
            return None;
        }
        Some(if cfg!(target_os = "macos") {
            "no-brighter"
        } else if cfg!(windows) {
            "off-windows"
        } else if !self.is_wayland {
            "needs-wayland"
        } else if self.screens.is_empty() {
            "desktop-unsupported"
        } else if self.screens.iter().any(|screen| screen.is_on) {
            "driver-too-old"
        } else {
            "off-system"
        })
    }
}

/// The problem of a window without HDR, in the active catalog.
fn problem_text(localization: &Localizer, kind: &str) -> String {
    let args = MessageArgs::new().with("kind", kind);
    localization.format(MessageId::ScreensHdrProblem, &args)
}

/// Pixels of the screen that shows a window.
fn size_of_screen(ctx: &Context) -> Option<[u32; 2]> {
    ctx.input(|input| {
        let viewport = input.viewport();
        let size = viewport.monitor_size? * viewport.native_pixels_per_point?;
        Some([size.x.round() as u32, size.y.round() as u32])
    })
}

/// Wayland does not tell apps the names of screens in a way that both sides know, so this compares
/// the size. Of two with the same size, one with HDR is used: the desktop converts the content if
/// that is wrong.
fn screen_of(screens: &[HdrScreen], size: Option<[u32; 2]>) -> Option<&HdrScreen> {
    let has_size = |screen: &&HdrScreen| Some(screen.size) == size;
    let is_size_known = screens.iter().any(|screen| has_size(&screen));
    screens
        .iter()
        .filter(|screen| !is_size_known || has_size(screen))
        .find(|screen| screen.is_on)
}

fn range_on_wayland(support: &HdrSupport, screen: &HdrScreen, peak: Option<u32>) -> Option<Range> {
    let peak = screen.peak.or(peak);
    let headroom = peak.map_or(USUAL_HEADROOM, |peak| peak as f32 / screen.white as f32);
    let output = HdrOutput::Pq { white: PQ_WHITE };
    (support.pq && headroom > LEAST_HEADROOM).then_some(Range { output, headroom })
}

/// For Windows and macOS.
fn range_of(support: &HdrSupport) -> Option<Range> {
    let screen = &support.screen;
    let (white, headroom) = if let Some(headroom) = screen.headroom {
        // The current one is 1 until something bright is shown.
        (1.0, headroom.potential.or(headroom.current)?)
    } else {
        screen.coarse?.high_dynamic_range.filter(|is_on| *is_on)?;
        let light = screen.luminance?;
        let white = light.sdr_white_nits.filter(|white| *white > 0.0);
        let white = white.unwrap_or(LINEAR_WHITE);
        let headroom = light.max_nits.filter(|peak| *peak > 0.0);
        let headroom = headroom.map_or(USUAL_HEADROOM, |peak| peak / white);
        (white / LINEAR_WHITE, headroom)
    };
    let output = HdrOutput::Linear { white };
    (support.linear && headroom.is_finite() && headroom > LEAST_HEADROOM)
        .then_some(Range { output, headroom })
}

impl LumenarkApp {
    /// The window that is more likely to be on a screen with a high dynamic range.
    fn window_hdr(&self) -> &WindowHdr {
        let second = &self.second_window.hdr;
        if self.has_second_window() && self.main_hdr.possible.is_none() {
            second
        } else {
            &self.main_hdr
        }
    }

    pub(crate) fn ui_hdr_button(&mut self, ui: &mut egui::Ui) {
        let localization = self.localization.clone();
        let problem = self.window_hdr().problem();
        let is_on = self.settings.hdr.is_on && problem.is_none();
        ui.add_enabled_ui(problem.is_none(), |ui| {
            let name = localization.text(MessageId::ScreensHdrButtonName);
            let button = view_button(ui, (Icon::Hdr, name.as_str()), is_on, false)
                .on_hover_text(localization.text(MessageId::ScreensHdrShowHighlights))
                .on_disabled_hover_text(
                    problem.map_or_else(String::new, |kind| problem_text(&localization, kind)),
                );
            if button.clicked() {
                self.settings.hdr.is_on = !is_on;
                self.save_settings();
            }
        });
    }

    /// Returns whether the user changed something.
    pub(crate) fn ui_hdr_settings(&mut self, ui: &mut egui::Ui) -> bool {
        let localization = self.localization.clone();
        let window = self.window_hdr();
        let (problem, headroom) = (window.problem(), window.headroom());
        let is_unknown = window.is_wayland
            && problem.is_none()
            && window
                .screens
                .iter()
                .any(|screen| screen.is_on && screen.peak.is_none());
        let settings = &mut self.settings.hdr;
        let before = settings.clone();
        ui.add_enabled_ui(problem.is_none(), |ui| {
            ui.toggle(
                &mut settings.is_on,
                localization.text(MessageId::ScreensHdrShowHighlights),
            );
        });
        if let Some(problem) = problem {
            ui.weak(problem_text(&localization, problem));
        }
        if is_unknown && settings.is_on {
            ui.horizontal(|ui| {
                ui.label(localization.text(MessageId::ScreensHdrPeakLabel));
                let name = |peak: Option<u32>| match peak {
                    Some(peak) => {
                        let peak = peak.to_string();
                        let args = MessageArgs::new().with("peak", peak.as_str());
                        localization.format(MessageId::ScreensHdrPeakNits, &args)
                    }
                    None => localization.text(MessageId::ScreensHdrPeakUnknown),
                };
                egui::ComboBox::from_id_salt("peak")
                    .selected_text(name(settings.peak))
                    .show_ui(ui, |ui| {
                        for peak in [None, Some(400), Some(600), Some(1000), Some(1500)] {
                            ui.selectable_value(&mut settings.peak, peak, name(peak));
                        }
                    });
            });
            ui.weak(localization.text(MessageId::ScreensHdrPeakHint));
        }
        if let Some(headroom) = headroom {
            let headroom = format!("{headroom:.1}");
            let args = MessageArgs::new().with("headroom", headroom.as_str());
            ui.weak(localization.format(MessageId::ScreensHdrHeadroomNote, &args));
        }
        *settings != before
    }
}

#[cfg(test)]
mod tests {
    use wgpu::{DisplayCoarseRange, DisplayHdrInfo, DisplayHeadroom, DisplayLuminance};

    use super::*;

    fn screen(size: [u32; 2], is_on: bool, peak: Option<u32>) -> HdrScreen {
        HdrScreen {
            size,
            is_on,
            white: 200,
            peak,
        }
    }

    #[test]
    fn test_screen_of_a_window_on_wayland() {
        let screens = [
            screen([1920, 1080], false, None),
            screen([3840, 2160], true, None),
        ];
        assert_eq!(screen_of(&screens, Some([1920, 1080])), None);
        assert_eq!(screen_of(&screens, Some([3840, 2160])), Some(&screens[1]));
        // Another size, for example with a scale.
        assert_eq!(screen_of(&screens, Some([1, 1])), Some(&screens[1]));
        assert_eq!(screen_of(&screens[..1], None), None);
    }

    #[test]
    fn test_headroom_on_wayland() {
        let mut support = HdrSupport {
            pq: true,
            ..Default::default()
        };
        let headroom = |support: &HdrSupport, known, chosen| {
            let screen = screen([1, 1], true, known);
            range_on_wayland(support, &screen, chosen).map(|range| range.headroom)
        };
        assert_eq!(headroom(&support, None, None), Some(USUAL_HEADROOM));
        assert_eq!(headroom(&support, None, Some(600)), Some(3.0));
        assert_eq!(headroom(&support, Some(1000), Some(600)), Some(5.0));
        support.pq = false;
        assert_eq!(headroom(&support, Some(1000), None), None);
    }

    #[test]
    fn test_headroom_on_other_systems() {
        let range = |screen| {
            let support = HdrSupport {
                linear: true,
                screen,
                ..Default::default()
            };
            range_of(&support)
        };
        let windows = |is_on| DisplayHdrInfo {
            luminance: Some(DisplayLuminance {
                max_nits: Some(1000.0),
                sdr_white_nits: Some(200.0),
                ..Default::default()
            }),
            coarse: Some(DisplayCoarseRange {
                high_dynamic_range: Some(is_on),
                gamut: None,
            }),
            ..Default::default()
        };
        let output = HdrOutput::Linear { white: 2.5 };
        let headroom = 5.0;
        assert_eq!(range(windows(true)), Some(Range { output, headroom }));
        assert_eq!(range(windows(false)), None);

        let mac = |potential| DisplayHdrInfo {
            headroom: Some(DisplayHeadroom {
                current: Some(1.0),
                potential: Some(potential),
                reference: None,
            }),
            ..Default::default()
        };
        let output = HdrOutput::Linear { white: 1.0 };
        let headroom = 2.0;
        assert_eq!(range(mac(2.0)), Some(Range { output, headroom }));
        assert_eq!(range(mac(1.0)), None);
        assert_eq!(range(DisplayHdrInfo::default()), None);
    }

    #[test]
    fn problem_keys_follow_the_platform_and_the_screens() {
        // No window support at all: the platform decides the key.
        let window = WindowHdr::with(None, false);
        let expected = if cfg!(target_os = "macos") {
            "no-brighter"
        } else if cfg!(windows) {
            "off-windows"
        } else {
            "needs-wayland"
        };
        assert_eq!(window.problem(), Some(expected));
        if !cfg!(target_os = "macos") && !cfg!(windows) {
            let wayland = WindowHdr::with(None, true);
            assert_eq!(wayland.problem(), Some("desktop-unsupported"));
            let mut with_screens = WindowHdr::with(None, true);
            with_screens.screens = vec![screen([1, 1], true, None)];
            assert_eq!(with_screens.problem(), Some("driver-too-old"));
            with_screens.screens = vec![screen([1, 1], false, None)];
            assert_eq!(with_screens.problem(), Some("off-system"));
        }
        // A window that can show HDR has no problem.
        let mut capable = WindowHdr::with(None, false);
        capable.possible = Some(Range {
            output: HdrOutput::Linear { white: 1.0 },
            headroom: 2.0,
        });
        assert_eq!(capable.problem(), None);
    }

    #[test]
    fn exact_english_for_the_hdr_messages() {
        let localization = Localizer::bootstrap();
        for (kind, expected) in [
            (
                "no-brighter",
                "This screen does not show anything brighter than white.",
            ),
            (
                "off-windows",
                "This screen has no HDR, or it is off in the settings of Windows, under System > Display.",
            ),
            (
                "needs-wayland",
                "On Linux this needs a desktop with Wayland, for example GNOME 48 or KDE Plasma 6.3 and later.",
            ),
            (
                "desktop-unsupported",
                "Your desktop does not support this. It needs GNOME 48 or KDE Plasma 6.3 and later.",
            ),
            (
                "driver-too-old",
                "HDR is off for this screen, or the driver of the graphics card is too old. It needs Mesa 25.1 and later, or a recent one from NVIDIA.",
            ),
            (
                "off-system",
                "HDR is off in the settings of the system, under Displays, or the screen has none.",
            ),
        ] {
            assert_eq!(problem_text(&localization, kind), expected, "{kind}");
        }
        for (id, expected) in [
            (MessageId::ScreensHdrButtonName, "HDR"),
            (
                MessageId::ScreensHdrShowHighlights,
                "Show highlights brighter than white",
            ),
            (
                MessageId::ScreensHdrPeakLabel,
                "Brightest highlights of the screen",
            ),
            (MessageId::ScreensHdrPeakUnknown, "Unknown"),
            (
                MessageId::ScreensHdrPeakHint,
                "Your desktop does not tell this. It is in the technical data of the screen, for example 600 for DisplayHDR 600.",
            ),
        ] {
            assert_eq!(localization.text(id), expected, "{id:?}");
        }
        // Raw values keep their previous formatting, without locale grouping.
        let peak = 600.to_string();
        let args = MessageArgs::new().with("peak", peak.as_str());
        assert_eq!(
            localization.format(MessageId::ScreensHdrPeakNits, &args),
            "600 nits"
        );
        let headroom = format!("{:.1}", 2.5_f32);
        let args = MessageArgs::new().with("headroom", headroom.as_str());
        assert_eq!(
            localization.format(MessageId::ScreensHdrHeadroomNote, &args),
            "Highlights are up to 2.5 times as bright as white. Soft proofs, thumbnails, and files for ordinary screens have no brighter highlights."
        );
    }
}
