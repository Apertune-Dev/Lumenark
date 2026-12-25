//! Notices whether the system converts the colors for the screen itself (ADR-034).

use std::time::{Duration, Instant};

use eframe::egui::Context;
use wgpu::rwh::{HasWindowHandle, RawWindowHandle};

use crate::background::Background;
use crate::tasks::TaskError;

/// The user can turn on HDR, or move the window to another screen.
const TIME_BETWEEN_CHECKS: Duration = Duration::from_secs(2);

/// Whether the system expects sRGB from the app.
pub struct ScreenColors {
    are_converted: bool,
    check: Option<Background<bool>>,
    checked_at: Instant,
}

impl ScreenColors {
    pub fn new(window: &impl HasWindowHandle) -> Self {
        Self {
            are_converted: lumenark_screen::system_converts_colors(id(window)),
            check: None,
            checked_at: Instant::now(),
        }
    }

    pub fn are_converted(&self) -> bool {
        self.are_converted
    }

    /// Check again from time to time while the window is drawn. Returns whether the answer
    /// changed.
    pub fn update(&mut self, ctx: &Context, window: &impl HasWindowHandle) -> bool {
        // It never changes elsewhere.
        if !cfg!(windows) {
            return false;
        }
        if let Some(result) = self.check.as_ref().and_then(Background::result) {
            self.check = None;
            return self.finish(result);
        }
        if self.check.is_none() && self.checked_at.elapsed() >= TIME_BETWEEN_CHECKS {
            self.checked_at = Instant::now();
            let window = id(window);
            self.check = Some(Background::start(ctx, move || {
                Ok::<_, TaskError>(lumenark_screen::system_converts_colors(window))
            }));
        }
        false
    }

    fn finish(&mut self, result: Result<bool, TaskError>) -> bool {
        match result {
            Ok(are_converted) => {
                std::mem::replace(&mut self.are_converted, are_converted) != are_converted
            }
            Err(e) => {
                tracing::warn!(error = %e, "Failed to check the colors of the screen");
                false
            }
        }
    }
}

/// The `HWND` on Windows.
fn id(window: &impl HasWindowHandle) -> Option<isize> {
    match window.window_handle().ok()?.as_raw() {
        RawWindowHandle::Win32(handle) => Some(handle.hwnd.get()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_only_changes_are_reported() {
        let mut colors = ScreenColors {
            are_converted: false,
            check: None,
            checked_at: Instant::now(),
        };
        assert!(!colors.finish(Ok(false)));
        assert!(colors.finish(Ok(true)) && colors.are_converted());
        assert!(!colors.finish(Ok(true)));
        assert!(!colors.finish(Err("no".into())) && colors.are_converted());
        assert!(colors.finish(Ok(false)) && !colors.are_converted());
    }
}
