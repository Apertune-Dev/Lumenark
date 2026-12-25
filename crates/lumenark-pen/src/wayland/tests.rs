//! A made-up desktop with a tablet, which talks to the reader in the real protocol.

use std::os::unix::net::UnixStream;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

use wayland_client::protocol::wl_compositor::WlCompositor as ClientCompositor;
use wayland_protocols::wp::tablet::zv2::server::zwp_tablet_manager_v2::{
    self as manager, ZwpTabletManagerV2,
};
use wayland_protocols::wp::tablet::zv2::server::zwp_tablet_pad_group_v2::ZwpTabletPadGroupV2;
use wayland_protocols::wp::tablet::zv2::server::zwp_tablet_pad_v2::ZwpTabletPadV2;
use wayland_protocols::wp::tablet::zv2::server::zwp_tablet_seat_v2::ZwpTabletSeatV2;
use wayland_protocols::wp::tablet::zv2::server::zwp_tablet_tool_v2::{
    ButtonState, Capability, Type, ZwpTabletToolV2,
};
use wayland_protocols::wp::tablet::zv2::server::zwp_tablet_v2::ZwpTabletV2;
use wayland_server::protocol::wl_compositor::{self, WlCompositor};
use wayland_server::protocol::wl_seat::WlSeat;
use wayland_server::protocol::wl_surface::WlSurface;
use wayland_server::{
    Client, DataInit, Dispatch, Display, DisplayHandle, GlobalDispatch, New, Resource,
};

use super::*;
use crate::PenAction;

const FULL: u32 = 65535;

/// The desktop.
#[derive(Default)]
struct Desktop {
    surfaces: Vec<WlSurface>,
    seat: Option<ZwpTabletSeatV2>,
}

macro_rules! offer {
    ($($interface:ty),*) => {$(
        impl GlobalDispatch<$interface, ()> for Desktop {
            fn bind(
                _: &mut Self,
                _: &DisplayHandle,
                _: &Client,
                resource: New<$interface>,
                (): &(),
                init: &mut DataInit<'_, Self>,
            ) {
                init.init(resource, ());
            }
        }
    )*};
}
offer!(WlCompositor, WlSeat, ZwpTabletManagerV2);

impl Dispatch<WlCompositor, ()> for Desktop {
    fn request(
        desktop: &mut Self,
        _: &Client,
        _: &WlCompositor,
        request: wl_compositor::Request,
        (): &(),
        _: &DisplayHandle,
        init: &mut DataInit<'_, Self>,
    ) {
        if let wl_compositor::Request::CreateSurface { id } = request {
            desktop.surfaces.push(init.init(id, ()));
        }
    }
}

impl Dispatch<ZwpTabletManagerV2, ()> for Desktop {
    fn request(
        desktop: &mut Self,
        _: &Client,
        _: &ZwpTabletManagerV2,
        request: manager::Request,
        (): &(),
        _: &DisplayHandle,
        init: &mut DataInit<'_, Self>,
    ) {
        if let manager::Request::GetTabletSeat { tablet_seat, .. } = request {
            desktop.seat = Some(init.init(tablet_seat, ()));
        }
    }
}

macro_rules! ignore {
    ($($interface:ty),*) => {$(
        impl Dispatch<$interface, ()> for Desktop {
            fn request(
                _: &mut Self,
                _: &Client,
                _: &$interface,
                _: <$interface as Resource>::Request,
                (): &(),
                _: &DisplayHandle,
                _: &mut DataInit<'_, Self>,
            ) {
            }
        }
    )*};
}
ignore!(
    WlSeat,
    WlSurface,
    ZwpTabletSeatV2,
    ZwpTabletV2,
    ZwpTabletToolV2
);
ignore!(ZwpTabletPadV2, ZwpTabletPadGroupV2);

/// The window library.
struct Windows;

wayland_client::delegate_noop!(Windows: ignore ClientCompositor);

impl wayland_client::Dispatch<WlRegistry, GlobalListContents> for Windows {
    fn event(
        _: &mut Self,
        _: &WlRegistry,
        _: wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &wayland_client::QueueHandle<Self>,
    ) {
    }
}

impl wayland_client::Dispatch<super::WlSurface, SurfaceData> for Windows {
    fn event(
        _: &mut Self,
        _: &super::WlSurface,
        _: wayland_client::protocol::wl_surface::Event,
        _: &SurfaceData,
        _: &Connection,
        _: &wayland_client::QueueHandle<Self>,
    ) {
    }
}

type Step = Box<dyn FnOnce(&mut Desktop, &Client, &DisplayHandle) + Send>;

/// Run the desktop on another thread, which does the steps that it gets.
fn start_desktop(socket: UnixStream) -> Sender<Step> {
    let (steps, next) = channel::<Step>();
    std::thread::spawn(move || {
        let mut display = Display::<Desktop>::new().unwrap();
        let mut handle = display.handle();
        handle.create_global::<Desktop, WlCompositor, _>(4, ());
        handle.create_global::<Desktop, WlSeat, _>(1, ());
        handle.create_global::<Desktop, ZwpTabletManagerV2, _>(1, ());
        let client = handle.insert_client(socket, Arc::new(())).unwrap();
        let mut desktop = Desktop::default();
        loop {
            match next.recv_timeout(Duration::from_millis(1)) {
                Ok(step) => step(&mut desktop, &client, &handle),
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
                Err(_) => break,
            }
            display.dispatch_clients(&mut desktop).unwrap();
            display.flush_clients().unwrap();
        }
    });
    steps
}

/// Create a tablet with its keys, and one end of a pen.
fn add_pen(
    desktop: &Desktop,
    client: &Client,
    handle: &DisplayHandle,
    end: Type,
) -> ZwpTabletToolV2 {
    let seat = desktop.seat.as_ref().unwrap();
    let tablet = client
        .create_resource::<ZwpTabletV2, _, Desktop>(handle, 1, ())
        .unwrap();
    seat.tablet_added(&tablet);
    tablet.name("Artist".to_string());
    tablet.done();
    let pad = client
        .create_resource::<ZwpTabletPadV2, _, Desktop>(handle, 1, ())
        .unwrap();
    seat.pad_added(&pad);
    let group = client
        .create_resource::<ZwpTabletPadGroupV2, _, Desktop>(handle, 1, ())
        .unwrap();
    pad.group(&group);
    let tool = client
        .create_resource::<ZwpTabletToolV2, _, Desktop>(handle, 1, ())
        .unwrap();
    seat.tool_added(&tool);
    tool._type(end);
    tool.capability(Capability::Pressure);
    tool.done();
    // Only needed for its arrival.
    tool.proximity_in(1, &tablet, &desktop.surfaces[0]);
    tool.motion(100.5, 20.0);
    tool.frame(0);
    tool
}

/// The next `count` events, in order.
fn next_events(reader: &Reader, woken: &Receiver<PenWindow>, count: usize) -> Vec<PenEvent> {
    let mut events = Vec::new();
    while events.len() < count {
        let window = woken.recv_timeout(Duration::from_secs(10)).unwrap();
        events.extend(reader.take(window));
    }
    assert_eq!(events.len(), count);
    events
}

#[test]
fn test_pen_in_a_window() {
    let (socket, other) = UnixStream::pair().unwrap();
    let steps = start_desktop(other);
    let connection = Connection::from_socket(socket).unwrap();
    let (globals, mut queue) = registry_queue_init::<Windows>(&connection).unwrap();
    let handle = queue.handle();
    let compositor: ClientCompositor = globals.bind(&handle, 1..=4, ()).unwrap();
    let main = compositor.create_surface(&handle, SurfaceData::new(None, 1));
    let title_bar = SurfaceData::new(Some(main.clone()), 1);
    let _title_bar = compositor.create_surface(&handle, title_bar);
    let _second = compositor.create_surface(&handle, SurfaceData::new(None, 1));
    queue.roundtrip(&mut Windows).unwrap();

    let (wake, woken) = channel();
    let wake = Box::new(move |window| wake.send(window).unwrap());
    let reader =
        Reader::with_connection(connection.clone(), main.id().as_ptr().addr(), wake).unwrap();
    // Ends when the desktop knows the reader.
    let is_ready = || {
        let (answer, is_ready) = channel();
        let step: Step =
            Box::new(move |desktop, _, _| answer.send(desktop.seat.is_some()).unwrap());
        steps.send(step).unwrap();
        is_ready.recv().unwrap()
    };
    while !is_ready() {}

    steps
        .send(Box::new(|desktop, client, handle| {
            let tool = add_pen(desktop, client, handle, Type::Eraser);
            tool.pressure(FULL / 4);
            tool.down(2);
            tool.frame(1);
            // Leaves for the title bar, which is no window, and then for the second window.
            for surface in &desktop.surfaces[1..] {
                tool.proximity_out();
                tool.frame(2);
                let tablet = client
                    .create_resource::<ZwpTabletV2, _, Desktop>(handle, 1, ())
                    .unwrap();
                desktop.seat.as_ref().unwrap().tablet_added(&tablet);
                tool.proximity_in(3, &tablet, surface);
                tool.button(4, BTN_STYLUS, ButtonState::Pressed);
                tool.frame(3);
            }
            tool.removed();
        }))
        .unwrap();
    let events = next_events(&reader, &woken, 11);

    let first = PenEvent {
        window: PenWindow::Main,
        position: [100.5, 20.0],
        action: PenAction::Moved,
        pressure: Some(0.0),
        tilt: None,
        is_eraser: true,
    };
    assert_eq!(events[0], first);
    assert!((events[2].pressure.unwrap() - 0.25).abs() < 1e-3);
    let actions: Vec<_> = events
        .iter()
        .filter(|event| event.action != PenAction::Moved)
        .map(|event| (event.window, event.action))
        .collect();
    let (tip, lower) = (PenButton::Tip, PenButton::Lower);
    let expected = [
        (PenWindow::Main, PenAction::Pressed(tip)),
        (PenWindow::Main, PenAction::Released(tip)),
        (PenWindow::Main, PenAction::Left),
        (PenWindow::Second, PenAction::Pressed(lower)),
        (PenWindow::Second, PenAction::Released(lower)),
        (PenWindow::Second, PenAction::Left),
    ];
    assert_eq!(actions, expected);
    // The window library still gets its own events, and nothing waits forever at the end.
    queue.roundtrip(&mut Windows).unwrap();
    drop(reader);
    queue.roundtrip(&mut Windows).unwrap();
}
