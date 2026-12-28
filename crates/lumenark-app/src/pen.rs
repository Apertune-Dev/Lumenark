//! Pens of drawing tablets work like a mouse everywhere in the app (ADR-043).
//!
//! [`fingers`] tells touches from pens, [`settings`] is the page of the settings, [`tablet_bar`] has
//! tools for tablets with a screen, and [`tablet_keys`] are the keys on a tablet.

use std::sync::Arc;
use std::time::Instant;

use eframe::egui::{
    self, Context, CursorIcon, Event, FullOutput, PointerButton, Pos2, RawInput, ViewportId, pos2,
};
use lumenark_pen::{
    Pad, PadEvent, PenAction, PenButton, PenCursor, PenDevice, PenEvent, PenReader, PenState,
    PenWindow,
};

use crate::pen::fingers::Fingers;

pub mod fingers;
pub mod settings;
pub mod tablet_bar;
pub mod tablet_keys;

/// Adds what pens do to the input of the windows.
struct PenPlugin {
    /// `None` after the app ended, and where pens work like a mouse already.
    reader: Option<PenReader>,
    mouse: PenMouse,
    /// Whether a pen is above a window, or touches it.
    is_near: bool,
    fingers: Fingers,
}

/// Which mouse button a pen holds.
#[derive(Default)]
struct PenMouse {
    held: Option<(PenButton, PointerButton)>,
}

/// Start to read pens, if they do not work like a mouse already, and to tell them from fingers.
pub(crate) fn install(cc: &eframe::CreationContext<'_>) {
    let ctx = cc.egui_ctx.clone();
    let wake = move |window| ctx.request_repaint_of(viewport_of(window));
    let reader = PenReader::start(cc, wake).unwrap_or_else(|e| {
        tracing::warn!(error = %e, "Failed to start reading pens");
        None
    });
    cc.egui_ctx.add_plugin(PenPlugin {
        reader,
        mouse: PenMouse::default(),
        is_near: false,
        fingers: Fingers::default(),
    });
}

/// Whether fingers do something in the current window, instead of a pen or a mouse.
pub(crate) fn is_finger(ctx: &Context) -> bool {
    let id = finger_id(ctx.viewport_id());
    ctx.data(|data| data.get_temp(id).unwrap_or(false))
}

/// Whether a pen was used in a window since the start of the app.
pub(crate) fn was_used_in(ctx: &Context, window: ViewportId) -> bool {
    ctx.data(|data| data.get_temp(used_id(window)).unwrap_or(false))
}

fn finger_id(window: ViewportId) -> egui::Id {
    egui::Id::unique(("finger_is_used", window))
}

fn used_id(window: ViewportId) -> egui::Id {
    egui::Id::unique(("pen_was_used", window))
}

/// What keys and dials of tablets did in the current window. Returns each event only once.
pub(crate) fn take_pad_events(ctx: &Context) -> Vec<PadEvent> {
    let id = pad_events_id(ctx.viewport_id());
    let events = ctx.data_mut(|data| data.remove_temp::<Arc<Vec<PadEvent>>>(id));
    events.map(Arc::unwrap_or_clone).unwrap_or_default()
}

/// The tablets whose keys and dials the desktop reports.
pub(crate) fn pads(ctx: &Context) -> Vec<Pad> {
    let plugin = ctx.plugin_opt::<PenPlugin>();
    let pads = plugin.map(|plugin| plugin.lock().reader.as_ref().map(PenReader::pads));
    pads.flatten().unwrap_or_default()
}

/// The pens and tablets that the desktop reports.
pub(crate) fn devices(ctx: &Context) -> Vec<PenDevice> {
    let plugin = ctx.plugin_opt::<PenPlugin>();
    let devices = plugin.map(|plugin| plugin.lock().reader.as_ref().map(PenReader::devices));
    devices.flatten().unwrap_or_default()
}

/// The current state of the pen, if one is near a window.
pub(crate) fn pen_state(ctx: &Context) -> PenState {
    let plugin = ctx.plugin_opt::<PenPlugin>();
    let state = plugin.map(|plugin| plugin.lock().reader.as_ref().map(PenReader::pen_state));
    state.flatten().unwrap_or_default()
}

fn pad_events_id(window: ViewportId) -> egui::Id {
    egui::Id::unique(("pad_events", window))
}

/// Whether the user turned the pen around, to use its eraser.
pub(crate) fn is_eraser(ctx: &Context) -> bool {
    ctx.data(|data| data.get_temp(eraser_id()).unwrap_or(false))
}

/// Windows reports this for touch screens that cannot measure pressure.
pub(crate) const NO_PRESSURE: f32 = 0.5;

/// Whether a pen with pressure was used since the start of the app.
pub(crate) fn was_pressure_seen(ctx: &Context) -> bool {
    ctx.data(|data| data.get_temp(pressure_seen_id()).unwrap_or(false))
}

/// The input of the current window, with the pressure from 0.0 to 1.0 for what a pen did.
///
/// On Windows, pens are touches with a force, and the same as a mouse follows each of them.
pub(crate) fn events_with_pressure(ctx: &Context) -> Vec<(Event, Option<f32>)> {
    let pressures: Option<PenPressures> =
        ctx.data(|data| data.get_temp(pressures_id(ctx.viewport_id())));
    let pressures = pressures.unwrap_or_default();
    let events = join_pressure(ctx.input(|i| i.events.clone()), &pressures);
    let is_seen = |(_, pressure): &(Event, Option<f32>)| pressure.is_some_and(|p| p != NO_PRESSURE);
    if events.iter().any(is_seen) {
        ctx.data_mut(|data| data.insert_temp(pressure_seen_id(), true));
    }
    events
}

/// What the pen did in this frame: where, and how hard it was pressed.
type PenPressures = Arc<Vec<(Pos2, Option<f32>)>>;

fn join_pressure(
    events: Vec<Event>,
    pressures: &[(Pos2, Option<f32>)],
) -> Vec<(Event, Option<f32>)> {
    let mut pen = pressures.iter().peekable();
    let mut touch = None;
    let join = |event: Event| {
        let pressure = match &event {
            Event::Touch { force, .. } => {
                touch = *force;
                None
            }
            Event::PointerMoved(pos) | Event::PointerButton { pos, .. } => pen
                .next_if(|(pen_pos, _)| pen_pos == pos)
                .map_or(touch, |(_, pressure)| *pressure),
            _ => None,
        };
        (event, pressure)
    };
    events.into_iter().map(join).collect()
}

fn pressure_seen_id() -> egui::Id {
    egui::Id::unique("pen_pressure_seen")
}

fn pressures_id(window: ViewportId) -> egui::Id {
    egui::Id::unique(("pen_pressures", window))
}

fn eraser_id() -> egui::Id {
    egui::Id::unique("pen_is_eraser")
}

fn viewport_of(window: PenWindow) -> ViewportId {
    match window {
        PenWindow::Main => ViewportId::ROOT,
        PenWindow::Second => crate::screens::second_window::viewport_id(),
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
        let window = if input.viewport_id == ViewportId::ROOT {
            PenWindow::Main
        } else {
            PenWindow::Second
        };
        let reader = self.reader.as_ref();
        let events = reader.map(|reader| reader.take(window)).unwrap_or_default();
        let pad_events = reader.map(|reader| reader.take_pad_events(window));
        if let Some(pad_events) = pad_events.filter(|events| !events.is_empty()) {
            let id = pad_events_id(input.viewport_id);
            ctx.data_mut(|data| data.insert_temp(id, Arc::new(pad_events)));
        }
        if let Some(last) = events.last() {
            self.is_near = last.action != PenAction::Left;
        }
        let is_noticed = self.is_near || !events.is_empty();
        let is_pen_touch = |event: &Event| matches!(event, Event::Touch { force: Some(force), .. } if *force != NO_PRESSURE);
        let is_used = !events.is_empty() || input.events.iter().any(is_pen_touch);
        let id = input.viewport_id;
        let is_finger = self
            .fingers
            .filter(id, is_noticed, Instant::now(), &mut input.events);
        ctx.data_mut(|data| {
            data.insert_temp(finger_id(id), is_finger);
            if is_used {
                data.insert_temp(used_id(id), true);
            }
        });
        let pressures_id = pressures_id(input.viewport_id);
        let Some(last) = events.last() else {
            ctx.data_mut(|data| data.remove::<PenPressures>(pressures_id));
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
        let mut pressures = Vec::new();
        for event in &events {
            let count = input.events.len();
            self.mouse.add(event, zoom, modifiers, &mut input.events);
            for added in &input.events[count..] {
                if let Event::PointerMoved(pos) | Event::PointerButton { pos, .. } = added {
                    pressures.push((*pos, event.pressure));
                }
            }
        }
        ctx.data_mut(|data| {
            data.insert_temp(eraser_id(), is_eraser);
            data.insert_temp::<PenPressures>(pressures_id, Arc::new(pressures));
        });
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
pub(crate) mod tests {
    use super::*;

    /// Pretend that fingers are used in the main window.
    pub(crate) fn use_fingers(ctx: &Context) {
        ctx.data_mut(|data| data.insert_temp(finger_id(ViewportId::ROOT), true));
    }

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
    fn test_pressure_belongs_to_pens() {
        let moved = |x| Event::PointerMoved(pos2(x, 0.0));
        let touch = |x, force| Event::Touch {
            device_id: egui::TouchDeviceId(1),
            id: egui::TouchId(1),
            phase: egui::TouchPhase::Move,
            pos: pos2(x, 0.0),
            force,
        };
        let pressures = |events, pen: &[(Pos2, Option<f32>)]| {
            let joined = join_pressure(events, pen).into_iter();
            joined.map(|(_, pressure)| pressure).collect::<Vec<_>>()
        };
        // A mouse, and then a pen on Wayland.
        let pen = [(pos2(2.0, 0.0), Some(0.3)), (pos2(3.0, 0.0), Some(0.4))];
        let events = vec![moved(1.0), moved(2.0), Event::PointerGone, moved(3.0)];
        assert_eq!(pressures(events, &pen), [None, Some(0.3), None, Some(0.4)]);
        // A pen on Windows, and a finger.
        let events = vec![
            touch(1.0, Some(0.7)),
            moved(1.0),
            touch(2.0, None),
            moved(2.0),
        ];
        assert_eq!(pressures(events, &[]), [None, Some(0.7), None, None]);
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
