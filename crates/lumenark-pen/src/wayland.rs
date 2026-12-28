//! Pens and keys of tablets on Wayland, with the protocol for tablets.
//!
//! The desktop reports positions inside the windows of a connection only to this connection. So it
//! is shared with the window library, but with an own queue that a thread waits for.
//!
//! <https://wayland.app/protocols/tablet-v2>

use std::collections::HashMap;
use std::os::fd::AsFd;
use std::os::unix::net::UnixStream;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;

use raw_window_handle::{
    HasDisplayHandle, HasWindowHandle, RawDisplayHandle, RawWindowHandle, WaylandDisplayHandle,
};
use rustix::event::{PollFd, PollFlags, poll};
use smithay_client_toolkit::compositor::SurfaceData;
use wayland_client::backend::{Backend, ObjectId, WaylandError};
use wayland_client::globals::{GlobalList, GlobalListContents, registry_queue_init};
use wayland_client::protocol::wl_registry::{self, WlRegistry};
use wayland_client::protocol::wl_seat::WlSeat;
use wayland_client::protocol::wl_surface::WlSurface;
use wayland_client::{
    Connection, Dispatch, EventQueue, Proxy, QueueHandle, WEnum, delegate_noop, event_created_child,
};
use wayland_protocols::wp::cursor_shape::v1::client::wp_cursor_shape_device_v1::{
    Shape, WpCursorShapeDeviceV1,
};
use wayland_protocols::wp::cursor_shape::v1::client::wp_cursor_shape_manager_v1::WpCursorShapeManagerV1;
use wayland_protocols::wp::tablet::zv2::client::zwp_tablet_manager_v2::ZwpTabletManagerV2;
use wayland_protocols::wp::tablet::zv2::client::zwp_tablet_pad_v2::ZwpTabletPadV2;
use wayland_protocols::wp::tablet::zv2::client::zwp_tablet_seat_v2::{self, ZwpTabletSeatV2};
use wayland_protocols::wp::tablet::zv2::client::zwp_tablet_tool_v2::{
    self, ButtonState, Capability, Type, ZwpTabletToolV2,
};
use wayland_protocols::wp::tablet::zv2::client::zwp_tablet_v2::{self, ZwpTabletV2};

mod pads;

use self::pads::PadState;
use crate::tool::Tool;
use crate::{
    Pad, PadEvent, PenAction, PenButton, PenCursor, PenDevice, PenError, PenEvent, PenState,
    PenWindow,
};

/// Numbers of buttons in Linux.
const BTN_STYLUS: u32 = 0x14b;
const BTN_STYLUS2: u32 = 0x14c;
/// The desktop sends pressure as a part of this.
const FULL_PRESSURE: f32 = 65535.0;

/// What both threads use.
#[derive(Default)]
struct Shared {
    events: Vec<PenEvent>,
    pad_events: Vec<PadEvent>,
    pads: Vec<Pad>,
    devices: Vec<PenDevice>,
    pen_state: PenState,
    cursor: PenCursor,
    /// Changes the cursor of the pen that is near. Needs the number of its arrival.
    device: Option<(WpCursorShapeDeviceV1, u32)>,
}

impl Shared {
    fn show_cursor(&self) {
        if let Some((device, serial)) = &self.device {
            device.set_shape(*serial, shape(self.cursor));
        }
    }
}

fn lock(shared: &Mutex<Shared>) -> MutexGuard<'_, Shared> {
    shared.lock().unwrap_or_else(PoisonError::into_inner)
}

fn shape(cursor: PenCursor) -> Shape {
    match cursor {
        PenCursor::Arrow => Shape::Default,
        PenCursor::Hand => Shape::Pointer,
        PenCursor::Crosshair => Shape::Crosshair,
        PenCursor::Text => Shape::Text,
        PenCursor::Grab => Shape::Grab,
        PenCursor::Grabbing => Shape::Grabbing,
        PenCursor::Move => Shape::Move,
        PenCursor::ResizeColumn => Shape::ColResize,
        PenCursor::ResizeRow => Shape::RowResize,
        PenCursor::NotAllowed => Shape::NotAllowed,
        PenCursor::Wait => Shape::Wait,
    }
}

type Wake = Box<dyn Fn(PenWindow) + Send>;

pub(crate) struct Reader {
    shared: Arc<Mutex<Shared>>,
    connection: Connection,
    /// The thread ends when this is closed.
    stop: Option<UnixStream>,
    thread: Option<JoinHandle<()>>,
}

impl Reader {
    pub fn start(
        window: &(impl HasWindowHandle + HasDisplayHandle),
        wake: Wake,
    ) -> Result<Option<Self>, PenError> {
        let RawDisplayHandle::Wayland(display) = window.display_handle()?.as_raw() else {
            return Ok(None);
        };
        let RawWindowHandle::Wayland(main) = window.window_handle()?.as_raw() else {
            return Ok(None);
        };
        let connection = share_connection(display);
        Self::with_connection(connection, main.surface.as_ptr().addr(), wake).map(Some)
    }

    fn with_connection(
        connection: Connection,
        main_surface: usize,
        wake: Wake,
    ) -> Result<Self, PenError> {
        let shared = Arc::<Mutex<Shared>>::default();
        let (stop, stopped) = UnixStream::pair()?;
        let mut state = State {
            main_surface,
            shared: Arc::clone(&shared),
            manager: None,
            cursors: None,
            tools: HashMap::new(),
            tablets: HashMap::new(),
            pads: HashMap::new(),
            wake,
        };
        let connection_of_thread = connection.clone();
        let run = move || {
            // Waiting for the answer of the desktop would delay the start of the app.
            let result = connect(&connection_of_thread, &mut state)
                .and_then(|queue| queue.map_or(Ok(()), |queue| state.run(queue, &stopped)));
            if let Err(e) = result {
                tracing::warn!(error = %e, "Failed to read pens");
            }
        };
        let thread = std::thread::Builder::new().name("pens".into()).spawn(run)?;
        Ok(Self {
            shared,
            connection,
            stop: Some(stop),
            thread: Some(thread),
        })
    }

    pub fn take(&self, window: PenWindow) -> Vec<PenEvent> {
        let events = &mut lock(&self.shared).events;
        events
            .extract_if(.., |event| event.window == window)
            .collect()
    }

    pub fn take_pad_events(&self, window: PenWindow) -> Vec<PadEvent> {
        let events = &mut lock(&self.shared).pad_events;
        events
            .extract_if(.., |event| event.window == window)
            .collect()
    }

    pub fn pads(&self) -> Vec<Pad> {
        lock(&self.shared).pads.clone()
    }

    pub fn devices(&self) -> Vec<PenDevice> {
        lock(&self.shared).devices.clone()
    }

    pub fn pen_state(&self) -> PenState {
        lock(&self.shared).pen_state.clone()
    }

    pub fn set_cursor(&self, cursor: PenCursor) {
        let mut shared = lock(&self.shared);
        if shared.cursor != cursor {
            shared.cursor = cursor;
            shared.show_cursor();
            // Fails if the connection is lost, which ends the app anyway.
            let _ = self.connection.flush();
        }
    }
}

impl Drop for Reader {
    fn drop(&mut self) {
        // The connection must not end while the thread waits for it.
        self.stop = None;
        if let Some(thread) = self.thread.take()
            && thread.join().is_err()
        {
            tracing::error!("Reading pens has crashed");
        }
    }
}

#[expect(unsafe_code)]
fn share_connection(display: WaylandDisplayHandle) -> Connection {
    let display = display.display.as_ptr().cast();
    // SAFETY: The handle is valid, because the window lends it. The documentation of `PenReader`
    // asks to drop it before the connection ends, and dropping it waits for the thread.
    let backend = unsafe { Backend::from_foreign_display(display) };
    Connection::from_backend(backend)
}

/// Ask for tablets. `None` if the desktop does not support them.
fn connect(
    connection: &Connection,
    state: &mut State,
) -> Result<Option<EventQueue<State>>, PenError> {
    let (globals, queue): (GlobalList, _) = registry_queue_init(connection)?;
    let handle = queue.handle();
    let Ok(manager) = globals.bind::<ZwpTabletManagerV2, _, _>(&handle, 1..=2, ()) else {
        tracing::info!("The desktop does not support pens of tablets");
        return Ok(None);
    };
    state.manager = Some(manager);
    state.cursors = globals.bind(&handle, 1..=1, ()).ok();
    for global in globals.contents().clone_list() {
        state.add_seat(globals.registry(), &handle, global.name, &global.interface);
    }
    Ok(Some(queue))
}

struct State {
    /// Address of the surface of the main window.
    main_surface: usize,
    shared: Arc<Mutex<Shared>>,
    manager: Option<ZwpTabletManagerV2>,
    cursors: Option<WpCursorShapeManagerV1>,
    tools: HashMap<ObjectId, (Tool, Option<WpCursorShapeDeviceV1>)>,
    /// The names of tablets.
    tablets: HashMap<ObjectId, String>,
    pads: HashMap<ObjectId, PadState>,
    wake: Wake,
}

impl State {
    /// Wait for events until `stopped` is closed.
    fn run(&mut self, mut queue: EventQueue<Self>, stopped: &UnixStream) -> Result<(), PenError> {
        loop {
            queue.dispatch_pending(self)?;
            // If the connection is busy, the window library sends the rest.
            match queue.flush() {
                Err(WaylandError::Io(e)) if e.kind() == std::io::ErrorKind::WouldBlock => {}
                result => result?,
            }
            let Some(guard) = queue.prepare_read() else {
                continue;
            };
            let mut sources = [
                PollFd::from_borrowed_fd(guard.connection_fd(), PollFlags::IN),
                PollFd::from_borrowed_fd(stopped.as_fd(), PollFlags::IN),
            ];
            match poll(&mut sources, None) {
                Err(rustix::io::Errno::INTR) => continue,
                result => result?,
            };
            let [has_events, has_stopped] = sources.map(|source| !source.revents().is_empty());
            if has_stopped {
                return Ok(());
            }
            if has_events {
                match guard.read() {
                    // The window library has read them.
                    Err(WaylandError::Io(e)) if e.kind() == std::io::ErrorKind::WouldBlock => {}
                    result => drop(result?),
                }
            }
        }
    }

    fn add_seat(
        &self,
        registry: &WlRegistry,
        handle: &QueueHandle<Self>,
        name: u32,
        interface: &str,
    ) {
        if interface == WlSeat::interface().name
            && let Some(manager) = &self.manager
        {
            let seat = registry.bind::<WlSeat, _, _>(name, 1, handle, ());
            manager.get_tablet_seat(&seat, handle, ());
        }
    }

    /// `None` for closed windows, and for title bars, which the window library draws on some desktops.
    fn window(&self, surface: &WlSurface) -> Option<PenWindow> {
        if surface.id().is_null() {
            // It was closed just now.
            return None;
        }
        if surface.id().as_ptr().addr() == self.main_surface {
            return Some(PenWindow::Main);
        }
        let data = surface.data::<SurfaceData>();
        let is_part = data.is_some_and(|data| data.parent_surface().is_some());
        (!is_part).then_some(PenWindow::Second)
    }

    /// Pass on what a pen did.
    fn finish(&mut self, id: &ObjectId) {
        let Some((tool, _)) = self.tools.get_mut(id) else {
            return;
        };
        let events = tool.finish();
        let Some(first) = events.first() else {
            return;
        };
        let window = first.window;
        let is_eraser = first.is_eraser;
        let is_leaving = events.iter().any(|e| e.action == PenAction::Left);
        let mut shared = lock(&self.shared);
        shared.events.extend(events);
        // Update the current pen state from the latest event.
        if is_leaving {
            shared.pen_state.is_near = false;
            shared.pen_state.buttons.clear();
        } else {
            shared.pen_state.is_near = true;
            shared.pen_state.is_eraser = is_eraser;
        }
        drop(shared);
        (self.wake)(window);
    }

    /// Rebuild the list of devices in the shared state from the current tools and tablets.
    fn sync_devices(&mut self) {
        let mut devices = Vec::new();
        // Add tablets by name.
        for name in self.tablets.values() {
            devices.push(PenDevice {
                name: name.clone(),
                has_pressure: false,
                has_tilt: false,
                is_eraser: false,
            });
        }
        // Add pen tools with their capabilities.
        for (tool, _) in self.tools.values() {
            devices.push(PenDevice {
                name: if tool.is_eraser {
                    "Pen (eraser)".into()
                } else {
                    "Pen".into()
                },
                has_pressure: tool.has_pressure,
                has_tilt: tool.has_tilt,
                is_eraser: tool.is_eraser,
            });
        }
        lock(&self.shared).devices = devices;
    }

    /// Update the pen state from a tool's current held buttons.
    fn sync_pen_state(&mut self, id: &ObjectId) {
        let Some((tool, _)) = self.tools.get(id) else {
            return;
        };
        let mut shared = lock(&self.shared);
        shared.pen_state.is_eraser = tool.is_eraser;
        shared.pen_state.buttons = tool.held_buttons();
    }
}

impl Dispatch<ZwpTabletToolV2, ()> for State {
    fn event(
        state: &mut Self,
        proxy: &ZwpTabletToolV2,
        event: zwp_tablet_tool_v2::Event,
        (): &(),
        _: &Connection,
        handle: &QueueHandle<Self>,
    ) {
        use zwp_tablet_tool_v2::Event;
        let id = proxy.id();
        let window = match &event {
            Event::ProximityIn { surface, .. } => state.window(surface),
            _ => None,
        };
        let cursors = &state.cursors;
        let (tool, device) = state.tools.entry(id.clone()).or_insert_with(|| {
            let device = cursors
                .as_ref()
                .map(|cursors| cursors.get_tablet_tool_v2(proxy, handle, ()));
            (Tool::default(), device)
        });
        match event {
            Event::Type { tool_type } => {
                tool.is_eraser = tool_type == WEnum::Value(Type::Eraser);
            }
            Event::Capability { capability } => match capability {
                WEnum::Value(Capability::Pressure) => tool.has_pressure = true,
                WEnum::Value(Capability::Tilt) => tool.has_tilt = true,
                _ => {}
            },
            Event::Done => {
                tracing::info!(
                    pressure = tool.has_pressure,
                    tilt = tool.has_tilt,
                    eraser = tool.is_eraser,
                    "Found a pen"
                );
                state.sync_devices();
            }
            Event::ProximityIn { serial, .. } => {
                tool.enter(window);
                let mut shared = lock(&state.shared);
                // The window library takes care of the cursor on title bars only for the mouse.
                shared.device = device.clone().map(|device| (device, serial));
                shared.pen_state.is_near = true;
                shared.pen_state.is_eraser = tool.is_eraser;
                shared.show_cursor();
            }
            Event::ProximityOut => {
                tool.leave();
                let mut shared = lock(&state.shared);
                shared.device = None;
                shared.pen_state.is_near = false;
                shared.pen_state.buttons.clear();
            }
            Event::Motion { x, y } => tool.position = [x as f32, y as f32],
            Event::Pressure { pressure } => tool.pressure = pressure as f32 / FULL_PRESSURE,
            Event::Tilt { tilt_x, tilt_y } => tool.tilt = [tilt_x as f32, tilt_y as f32],
            Event::Down { .. } => {
                tool.press(PenButton::Tip);
                state.sync_pen_state(&id);
            }
            Event::Up => {
                tool.release(PenButton::Tip);
                state.sync_pen_state(&id);
            }
            Event::Button {
                button,
                state: button_state,
                ..
            } => {
                let button = match button {
                    BTN_STYLUS => PenButton::Lower,
                    BTN_STYLUS2 => PenButton::Upper,
                    _ => return,
                };
                if button_state == WEnum::Value(ButtonState::Pressed) {
                    tool.press(button);
                } else {
                    tool.release(button);
                }
                state.sync_pen_state(&id);
            }
            Event::Frame { .. } => state.finish(&id),
            Event::Removed => {
                tool.leave();
                let device = device.take();
                state.finish(&id);
                state.tools.remove(&id);
                state.sync_devices();
                if let Some(device) = device {
                    let mut shared = lock(&state.shared);
                    shared.device.take_if(|(shown, _)| *shown == device);
                    device.destroy();
                }
                proxy.destroy();
            }
            _ => {}
        }
    }
}

impl Dispatch<WlRegistry, GlobalListContents> for State {
    fn event(
        state: &mut Self,
        registry: &WlRegistry,
        event: wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        handle: &QueueHandle<Self>,
    ) {
        if let wl_registry::Event::Global {
            name, interface, ..
        } = event
        {
            state.add_seat(registry, handle, name, &interface);
        }
    }
}

impl Dispatch<ZwpTabletSeatV2, ()> for State {
    fn event(
        _: &mut Self,
        _: &ZwpTabletSeatV2,
        _: zwp_tablet_seat_v2::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }

    event_created_child!(State, ZwpTabletSeatV2, [
        zwp_tablet_seat_v2::EVT_TABLET_ADDED_OPCODE => (ZwpTabletV2, ()),
        zwp_tablet_seat_v2::EVT_TOOL_ADDED_OPCODE => (ZwpTabletToolV2, ()),
        zwp_tablet_seat_v2::EVT_PAD_ADDED_OPCODE => (ZwpTabletPadV2, ()),
    ]);
}

impl Dispatch<ZwpTabletV2, ()> for State {
    fn event(
        state: &mut Self,
        tablet: &ZwpTabletV2,
        event: zwp_tablet_v2::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            zwp_tablet_v2::Event::Name { name } => {
                tracing::info!(name, "Found a tablet");
                state.tablets.insert(tablet.id(), name);
                state.sync_devices();
            }
            zwp_tablet_v2::Event::Removed => {
                state.tablets.remove(&tablet.id());
                state.sync_devices();
                tablet.destroy();
            }
            _ => {}
        }
    }
}

delegate_noop!(State: ignore WlSeat);
delegate_noop!(State: ZwpTabletManagerV2);
delegate_noop!(State: WpCursorShapeManagerV1);
delegate_noop!(State: WpCursorShapeDeviceV1);

#[cfg(test)]
mod tests;
