//! The application icon shown by the window, taskbar and Dock.

use eframe::egui::IconData;

/// Links the window to `apertune.desktop`, which is how Wayland finds the icon.
pub const APP_ID: &str = "apertune";

#[cfg(target_os = "macos")]
const PNG: &[u8] = include_bytes!("../../../assets/icons/macos/apertune-512.png");
#[cfg(not(target_os = "macos"))]
const PNG: &[u8] = include_bytes!("../../../assets/icons/linux/hicolor/256x256/apps/apertune.png");

/// Decode the embedded icon. A broken icon is logged and never stops the app.
pub fn load() -> IconData {
    eframe::icon_data::from_png_bytes(PNG).unwrap_or_else(|error| {
        tracing::warn!("Could not decode the application icon: {error}");
        IconData::default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_icon_decodes() {
        let icon = eframe::icon_data::from_png_bytes(PNG).unwrap();
        assert_eq!(icon.width, icon.height);
        assert!(icon.width >= 256);
    }

    #[test]
    fn desktop_entry_matches_app_id() {
        let entry = include_str!("../../../assets/icons/linux/apertune.desktop");
        // Compare whole lines: Git may check the file out with CRLF on Windows.
        let has_line = |expected: String| entry.lines().any(|line| line == expected);
        assert!(has_line(format!("StartupWMClass={APP_ID}")));
        assert!(has_line(format!("Icon={APP_ID}")));
    }
}
