//! How the system shows colors on a screen (ADR-035).
//!
//! Some systems convert colors for the screen themselves and expect a certain color space from
//! the app. Others leave that to the app, and only tell it the ICC profile of the screen.
//!
//! All `unsafe` code is in the modules for Windows and macOS.

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "linux")]
mod wayland;
#[cfg(target_os = "linux")]
mod wayland_names;
#[cfg(windows)]
mod windows;
#[cfg(target_os = "linux")]
mod x11;

/// A connected screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Screen {
    /// Stays the same after a restart.
    pub id: String,
    /// For the user. Empty if it is unknown.
    pub name: String,
    pub colors: Colors,
}

/// What the app has to do to show the right colors.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Colors {
    /// The system expects sRGB and converts it.
    FromSrgb,
    /// The system expects Display P3 and converts it.
    FromDisplayP3,
    /// Desktops on Wayland usually expect sRGB and convert it, but not all of them.
    ProbablyFromSrgb,
    /// The app has to convert colors. Contains the ICC profile that is set in the system, if there
    /// is one.
    Unchanged(Option<Vec<u8>>),
    /// Like `Unchanged`, but the app cannot use the profile. Only the app itself finds this out.
    Unusable,
}

/// What the desktop says about the dynamic range of a screen on Wayland (ADR-037).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HdrScreen {
    /// In pixels.
    pub size: [u32; 2],
    /// Whether the user turned on HDR in the settings of the system.
    pub is_on: bool,
    /// Brightness of ordinary white, in candela per square metre.
    pub white: u32,
    /// The highest brightness, in the same unit. `None` if the desktop does not know it.
    pub peak: Option<u32>,
}

type ScreenError = Box<dyn std::error::Error + Send + Sync>;

/// All screens on Wayland. Empty if the desktop does not support color management, and on other
/// systems, where the graphics library knows the screen of a window.
///
/// This waits for the desktop, so it must not be called for every frame.
pub fn hdr_screens_on_wayland() -> Result<Vec<HdrScreen>, ScreenError> {
    #[cfg(target_os = "linux")]
    return wayland::hdr_screens();
    #[cfg(not(target_os = "linux"))]
    Ok(Vec::new())
}

/// The name of a screen, to recognize it later.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NamedScreen {
    /// Where it is connected, such as `DP-1`.
    pub connector: String,
    /// Manufacturer and model. Empty if the desktop does not know them.
    pub name: String,
    /// In pixels.
    pub size: [u32; 2],
}

/// All screens on Wayland, in the order in which they were connected. Empty on other systems.
///
/// This waits for the desktop, so it must not be called for every frame.
pub fn named_screens_on_wayland() -> Result<Vec<NamedScreen>, ScreenError> {
    #[cfg(target_os = "linux")]
    return wayland_names::named_screens();
    #[cfg(not(target_os = "linux"))]
    Ok(Vec::new())
}

/// Where a window is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    /// Wayland does not tell.
    Wayland,
    /// The middle of the window in pixels of the whole desktop. `None` if it is not visible yet.
    Desktop(Option<[i32; 2]>),
}

impl Screen {
    /// The screen that shows a window. The main screen if the place is unknown.
    ///
    /// This can take several milliseconds.
    pub fn at(place: Place) -> Self {
        match place {
            Place::Wayland => Self::unknown("wayland", Colors::ProbablyFromSrgb),
            #[cfg(target_os = "linux")]
            Place::Desktop(middle) => x11::screen_at(middle)
                .inspect_err(|e| tracing::warn!(error = %e, "Failed to ask for the screens"))
                .unwrap_or_else(|_| Self::unknown("unknown", Colors::Unchanged(None))),
            #[cfg(windows)]
            Place::Desktop(middle) => windows::screen_at(middle),
            #[cfg(not(any(windows, target_os = "linux")))]
            // `wgpu` marks windows as sRGB on macOS.
            Place::Desktop(_) => Self::unknown("unknown", Colors::FromSrgb),
        }
    }

    /// For systems that convert colors for every screen, so that they need no names.
    pub fn unknown(id: &str, colors: Colors) -> Self {
        Self {
            id: id.to_string(),
            name: String::new(),
            colors,
        }
    }
}

/// Tell macOS that all windows of the app contain Display P3 instead of sRGB. Returns whether
/// that worked. Always `false` on other systems.
///
/// `wgpu` changes it back whenever the size of a window changes, so this has to be called for every
/// frame. It only works on the main thread.
pub fn mark_windows_as_display_p3() -> bool {
    #[cfg(target_os = "macos")]
    return macos::mark_windows_as_display_p3();
    #[cfg(not(target_os = "macos"))]
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_there_is_always_an_answer() {
        assert_eq!(Screen::at(Place::Wayland).colors, Colors::ProbablyFromSrgb);
        // The answer depends on the computer. It must not fail without a screen.
        for middle in [None, Some([0, 0]), Some([-32_000, i32::MAX])] {
            assert!(!Screen::at(Place::Desktop(middle)).id.is_empty());
        }
        // There are no windows, and tests are not on the main thread.
        assert!(!mark_windows_as_display_p3());
    }
}
