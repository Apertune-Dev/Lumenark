//! Turns the single values that Wayland sends for a pen into complete events.

use crate::{PenAction, PenButton, PenEvent, PenWindow};

/// A pen, or one end of it. Changes are collected until the desktop says that they are complete.
#[derive(Debug, Default)]
pub(crate) struct Tool {
    pub is_eraser: bool,
    pub has_pressure: bool,
    pub has_tilt: bool,
    /// `None` while the pen is away, or points to something that is not a window.
    window: Option<PenWindow>,
    pub position: [f32; 2],
    /// From 0 to 1.
    pub pressure: f32,
    pub tilt: [f32; 2],
    held: Vec<PenButton>,
    /// What happened since the last complete event.
    actions: Vec<PenAction>,
    is_leaving: bool,
}

impl Tool {
    pub fn enter(&mut self, window: Option<PenWindow>) {
        self.window = window;
        self.is_leaving = false;
        self.pressure = 0.0;
    }

    pub fn leave(&mut self) {
        self.is_leaving = true;
    }

    pub fn press(&mut self, button: PenButton) {
        if !self.held.contains(&button) {
            self.held.push(button);
            self.actions.push(PenAction::Pressed(button));
        }
    }

    pub fn release(&mut self, button: PenButton) {
        if let Some(index) = self.held.iter().position(|held| *held == button) {
            self.held.remove(index);
            self.actions.push(PenAction::Released(button));
        }
    }

    /// The buttons that are currently held down.
    pub fn held_buttons(&self) -> Vec<PenButton> {
        self.held.clone()
    }

    /// The changes are complete. Returns what happened.
    pub fn finish(&mut self) -> Vec<PenEvent> {
        if self.is_leaving {
            for button in self.held.clone() {
                self.release(button);
            }
        }
        let actions = std::mem::take(&mut self.actions);
        let Some(window) = self.window else {
            return Vec::new();
        };
        // The new position belongs to the buttons as well.
        let mut all = vec![PenAction::Moved];
        all.extend(actions);
        if std::mem::take(&mut self.is_leaving) {
            all.push(PenAction::Left);
            self.window = None;
        }
        let event = |action| PenEvent {
            window,
            position: self.position,
            action,
            pressure: self.has_pressure.then_some(self.pressure),
            tilt: self.has_tilt.then_some(self.tilt),
            is_eraser: self.is_eraser,
        };
        all.into_iter().map(event).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn actions(tool: &mut Tool) -> Vec<PenAction> {
        tool.finish().iter().map(|event| event.action).collect()
    }

    #[test]
    fn test_buttons_are_released_when_the_pen_leaves() {
        let mut tool = Tool::default();
        tool.enter(Some(PenWindow::Second));
        tool.press(PenButton::Tip);
        // Some desktops repeat it.
        tool.press(PenButton::Tip);
        let tip = PenButton::Tip;
        let expected = [PenAction::Moved, PenAction::Pressed(tip)];
        assert_eq!(actions(&mut tool), expected);
        tool.leave();
        let expected = [PenAction::Moved, PenAction::Released(tip), PenAction::Left];
        assert_eq!(actions(&mut tool), expected);
        tool.release(tip);
        assert!(actions(&mut tool).is_empty());
    }

    #[test]
    fn test_title_bars_are_not_windows() {
        let mut tool = Tool::default();
        tool.enter(None);
        tool.press(PenButton::Tip);
        assert!(actions(&mut tool).is_empty());
        tool.leave();
        assert!(actions(&mut tool).is_empty());
        // Nothing is held any more.
        tool.enter(Some(PenWindow::Main));
        assert_eq!(actions(&mut tool), [PenAction::Moved]);
    }

    #[test]
    fn test_unknown_values_are_missing() {
        let mut tool = Tool {
            has_pressure: true,
            ..Tool::default()
        };
        tool.enter(Some(PenWindow::Main));
        tool.pressure = 0.25;
        let event = tool.finish()[0];
        assert_eq!((event.pressure, event.tilt), (Some(0.25), None));
    }
}
