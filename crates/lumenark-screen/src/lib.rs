//! How the system shows colors on a screen.
//!
//! If the system converts colors for the screen itself, it expects sRGB from the app. Colors
//! that the app already converted would be converted twice.
//!
//! All `unsafe` code is in the module `windows`.

#[cfg(windows)]
mod windows;

/// Whether the system expects sRGB and converts it for the screen that shows most of a window.
///
/// `window` is the `HWND` on Windows, and ignored elsewhere.
///
/// - macOS: always, because `wgpu` marks windows as sRGB
/// - Windows: if HDR or automatic color management is on for the screen
/// - Linux: unknown, so `false`. There is no common way to ask
///
/// This can take several milliseconds.
pub fn system_converts_colors(window: Option<isize>) -> bool {
    #[cfg(windows)]
    return window.is_some_and(windows::has_advanced_color);
    #[cfg(not(windows))]
    {
        let _ = window;
        cfg!(target_os = "macos")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_unknown_windows_do_not_fail() {
        let expected = cfg!(target_os = "macos");
        assert_eq!(system_converts_colors(None), expected);
        #[cfg(not(windows))]
        assert_eq!(system_converts_colors(Some(1)), expected);
        // The answer depends on the computer.
        #[cfg(windows)]
        system_converts_colors(Some(1));
    }
}
