//! The size of the window when the app starts.

use eframe::egui::{Context, Vec2, ViewportCommand, vec2};

/// Wide enough for the tool bar of Develop in one row.
pub const START_SIZE: Vec2 = vec2(1360.0, 850.0);
/// Room for the title of the window and the bar of the desktop.
const DESKTOP_HEIGHT: f32 = 90.0;

/// Fills the screen once if the window would not fit.
#[derive(Default)]
pub struct StartSize {
    is_checked: bool,
}

impl StartSize {
    pub fn check(&mut self, ctx: &Context) {
        if self.is_checked {
            return;
        }
        // Some systems only know the screen after a few frames.
        let Some(monitor) = ctx.input(|i| i.viewport().monitor_size) else {
            return;
        };
        self.is_checked = true;
        if !fits(monitor) {
            ctx.send_viewport_cmd(ViewportCommand::Maximized(true));
        }
    }
}

/// `monitor` is in points, so it considers the scaling of the system.
fn fits(monitor: Vec2) -> bool {
    monitor.x >= START_SIZE.x && monitor.y >= START_SIZE.y + DESKTOP_HEIGHT
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_small_screens_are_filled() {
        let full_hd = vec2(1920.0, 1080.0);
        assert!(fits(full_hd));
        for scaling in [1.25, 1.5, 1.75] {
            assert!(!fits(full_hd / scaling), "{scaling}");
        }
        assert!(!fits(vec2(1366.0, 768.0)));
        assert!(fits(vec2(2560.0, 1440.0) / 1.5));
    }
}
