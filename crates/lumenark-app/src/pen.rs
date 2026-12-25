//! Pens of drawing tablets work like a mouse everywhere in the app (ADR-043).

use eframe::egui::{
    self, Context, CursorIcon, Event, FullOutput, PointerButton, RawInput, ViewportId, pos2,
};
use lumenark_pen::{PenAction, PenButton, PenCursor, PenEvent, PenReader, PenWindow};

/// Adds what pens do to the input of the windows.
struct PenPlugin {
    /// `None` after the app ended.
    reader: Option<PenReader>,
    mouse: PenMouse,
}

/// Which mouse button a pen holds.
#[derive(Default)]
struct PenMouse {
    held: Option<(PenButton, PointerButton)>,
}

/// Start to read pens, if they do not work like a mouse already.
pub(crate) fn install(cc: &eframe::CreationContext<'_>) {
    let ctx = cc.egui_ctx.clone();
    let wake = move |window| ctx.request_repaint_of(viewport_of(window));
    match PenReader::start(cc, wake) {
        Ok(Some(reader)) => cc.egui_ctx.add_plugin(PenPlugin {
            reader: Some(reader),
            mouse: PenMouse::default(),
        }),
        Ok(None) => {}
        Err(e) => tracing::warn!(error = %e, "Failed to start reading pens"),
    }
}

/// Whether the user turned the pen around, to use its eraser.
pub(crate) fn is_eraser(ctx: &Context) -> bool {
    ctx.data(|data| data.get_temp(eraser_id()).unwrap_or(false))
}

fn eraser_id() -> egui::Id {
    egui::Id::unique("pen_is_eraser")
}

fn viewport_of(window: PenWindow) -> ViewportId {
    match window {
        PenWindow::Main => ViewportId::ROOT,
        PenWindow::Second => crate::second_window::viewport_id(),
    }
}

impl egui::Plugin for PenPlugin {
    fn debug_name(&self) -> &'static str {
        "pen"
    }

    /// Reading has to stop before the connection to the desktop ends.
    fn on_exit(&mut self, _: &Context) {
        self.reader = None;
    }

    fn input_hook(&mut self, ctx: &Context, input: &mut RawInput) {
        let Some(reader) = &self.reader else {
            return;
        };
        let window = if input.viewport_id == ViewportId::ROOT {
            PenWindow::Main
        } else {
            PenWindow::Second
        };
        let events = reader.take(window);
        let Some(last) = events.last() else {
            return;
        };
        // The pen can only be turned around while it is away. So this belongs to all events, also if
        // it left already.
        let is_eraser = last.is_eraser;
        let zoom = ctx.zoom_factor();
        let changed = input.events.iter().rev().find_map(|event| match event {
            Event::ModifiersChanged(modifiers) => Some(*modifiers),
            _ => None,
        });
        let modifiers =
            changed.unwrap_or_else(|| ctx.input_for(input.viewport_id, |i| i.modifiers));
        for event in &events {
            self.mouse.add(event, zoom, modifiers, &mut input.events);
        }
        ctx.data_mut(|data| data.insert_temp(eraser_id(), is_eraser));
    }

    fn output_hook(&mut self, _: &Context, output: &mut FullOutput) {
        if let Some(reader) = &self.reader {
            reader.set_cursor(cursor(output.platform_output.cursor_icon));
        }
    }
}

impl PenMouse {
    /// Add the same that a mouse would do.
    ///
    /// The upper button is the right mouse button, and the lower one is the middle button, which
    /// moves the photo. Only one button counts at a time, so that touching the tablet while moving
    /// the photo does not paint, and pressing a button by accident does not end a stroke.
    fn add(
        &mut self,
        event: &PenEvent,
        zoom: f32,
        modifiers: egui::Modifiers,
        events: &mut Vec<Event>,
    ) {
        let pos = pos2(event.position[0], event.position[1]) / zoom;
        let press = |button, pressed| Event::PointerButton {
            pos,
            button,
            pressed,
            modifiers,
        };
        match event.action {
            PenAction::Moved => events.push(Event::PointerMoved(pos)),
            PenAction::Pressed(pen) if self.held.is_none() => {
                let button = match pen {
                    PenButton::Tip => PointerButton::Primary,
                    PenButton::Lower => PointerButton::Middle,
                    PenButton::Upper => PointerButton::Secondary,
                };
                self.held = Some((pen, button));
                events.push(press(button, true));
            }
            PenAction::Released(pen) => {
                if let Some((_, button)) = self.held.take_if(|(held, _)| *held == pen) {
                    events.push(press(button, false));
                }
            }
            PenAction::Pressed(_) => {}
            PenAction::Left => events.push(Event::PointerGone),
        }
    }
}

fn cursor(icon: CursorIcon) -> PenCursor {
    match icon {
        CursorIcon::PointingHand => PenCursor::Hand,
        CursorIcon::Crosshair => PenCursor::Crosshair,
        CursorIcon::Text => PenCursor::Text,
        CursorIcon::Grab => PenCursor::Grab,
        CursorIcon::Grabbing => PenCursor::Grabbing,
        CursorIcon::Move => PenCursor::Move,
        CursorIcon::ResizeHorizontal | CursorIcon::ResizeColumn => PenCursor::ResizeColumn,
        CursorIcon::ResizeVertical | CursorIcon::ResizeRow => PenCursor::ResizeRow,
        CursorIcon::NotAllowed | CursorIcon::NoDrop => PenCursor::NotAllowed,
        CursorIcon::Wait | CursorIcon::Progress => PenCursor::Wait,
        _ => PenCursor::Arrow,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn events(actions: &[PenAction]) -> Vec<(PointerButton, bool)> {
        let mut mouse = PenMouse::default();
        let mut events = Vec::new();
        for action in actions {
            let event = PenEvent {
                window: PenWindow::Main,
                position: [30.0, 60.0],
                action: *action,
                pressure: None,
                tilt: None,
                is_eraser: false,
            };
            mouse.add(&event, 1.5, egui::Modifiers::NONE, &mut events);
        }
        let buttons = events.iter().filter_map(|event| match event {
            Event::PointerButton {
                pos,
                button,
                pressed,
                ..
            } => {
                assert_eq!(*pos, pos2(20.0, 40.0), "zoom of the interface");
                Some((*button, *pressed))
            }
            _ => None,
        });
        buttons.collect()
    }

    #[test]
    fn test_only_one_button_counts() {
        use PenAction::{Pressed, Released};
        use PenButton::{Lower, Tip, Upper};
        // Moving the photo does not paint.
        let actions = [Pressed(Lower), Pressed(Tip), Released(Tip), Released(Lower)];
        let middle = PointerButton::Middle;
        assert_eq!(events(&actions), [(middle, true), (middle, false)]);
        // A stroke does not open a menu.
        let actions = [Pressed(Tip), Pressed(Upper), Released(Upper), Released(Tip)];
        let first = PointerButton::Primary;
        assert_eq!(events(&actions), [(first, true), (first, false)]);
        let second = PointerButton::Secondary;
        let actions = [Pressed(Upper), Released(Upper)];
        assert_eq!(events(&actions), [(second, true), (second, false)]);
    }
}
