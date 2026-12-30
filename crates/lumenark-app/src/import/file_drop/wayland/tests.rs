//! A made-up desktop on which files are dragged into a window, in the real protocol.

use std::io::Write;
use std::os::unix::net::UnixStream;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

use smithay_clipboard::Clipboard;
use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::{wl_compositor as client_compositor, wl_registry, wl_surface};
use wayland_client::{Connection, Proxy, delegate_noop};
use wayland_server::protocol::wl_compositor::{self, WlCompositor};
use wayland_server::protocol::wl_data_device::WlDataDevice;
use wayland_server::protocol::wl_data_device_manager::{self as manager, WlDataDeviceManager};
use wayland_server::protocol::wl_data_offer::{self, WlDataOffer};
use wayland_server::protocol::wl_data_source::WlDataSource;
use wayland_server::protocol::wl_keyboard::WlKeyboard;
use wayland_server::protocol::wl_seat::{self, WlSeat};
use wayland_server::protocol::wl_surface::WlSurface;
use wayland_server::{
    Client, DataInit, Dispatch, Display, DisplayHandle, GlobalDispatch, New, Resource,
};

use super::*;

const FILES: &str = "file:///photos/a%20b.jpg\r\n";

/// The desktop, which is also the program with the files.
#[derive(Default)]
struct Desktop {
    surfaces: Vec<WlSurface>,
    device: Option<WlDataDevice>,
    accepted: Option<String>,
    actions: Option<manager::DndAction>,
    is_finished: bool,
}

macro_rules! global {
    ($interface:ty, $resource:ident => $start:expr) => {
        impl GlobalDispatch<$interface, ()> for Desktop {
            fn bind(
                _: &mut Self,
                _: &DisplayHandle,
                _: &Client,
                resource: New<$interface>,
                (): &(),
                init: &mut DataInit<'_, Self>,
            ) {
                let $resource = init.init(resource, ());
                $start
            }
        }
    };
}
global!(WlCompositor, _resource => ());
global!(WlDataDeviceManager, _resource => ());
global!(WlSeat, seat => seat.capabilities(wl_seat::Capability::Keyboard));

macro_rules! requests {
    ($interface:ty, |$desktop:ident, $request:ident, $init:ident| $answer:expr) => {
        impl Dispatch<$interface, ()> for Desktop {
            fn request(
                $desktop: &mut Self,
                _: &Client,
                _: &$interface,
                $request: <$interface as Resource>::Request,
                (): &(),
                _: &DisplayHandle,
                $init: &mut DataInit<'_, Self>,
            ) {
                $answer
            }
        }
    };
}
requests!(WlCompositor, |desktop, request, init| {
    if let wl_compositor::Request::CreateSurface { id } = request {
        desktop.surfaces.push(init.init(id, ()));
    }
});
requests!(WlSeat, |_desktop, request, init| {
    if let wl_seat::Request::GetKeyboard { id } = request {
        init.init(id, ());
    }
});
requests!(WlDataDeviceManager, |desktop, request, init| {
    if let manager::Request::GetDataDevice { id, .. } = request {
        desktop.device = Some(init.init(id, ()));
    }
});
requests!(WlDataOffer, |desktop, request, _init| match request {
    wl_data_offer::Request::Accept { mime_type, .. } => desktop.accepted = mime_type,
    wl_data_offer::Request::SetActions { dnd_actions, .. } => {
        desktop.actions = dnd_actions.into_result().ok();
    }
    wl_data_offer::Request::Receive { fd, .. } => {
        std::fs::File::from(fd).write_all(FILES.as_bytes()).unwrap();
    }
    wl_data_offer::Request::Finish => desktop.is_finished = true,
    _ => {}
});
requests!(WlSurface, |_desktop, _request, _init| ());
requests!(WlKeyboard, |_desktop, _request, _init| ());
requests!(WlDataDevice, |_desktop, _request, _init| ());
requests!(WlDataSource, |_desktop, _request, _init| ());

type Step = Box<dyn FnOnce(&mut Desktop, &Client, &DisplayHandle) + Send>;

/// Run the desktop on another thread, which does the steps that it gets.
fn start_desktop(socket: UnixStream) -> Sender<Step> {
    let (steps, next) = channel::<Step>();
    std::thread::spawn(move || {
        let mut display = Display::<Desktop>::new().unwrap();
        let mut handle = display.handle();
        handle.create_global::<Desktop, WlCompositor, _>(4, ());
        handle.create_global::<Desktop, WlSeat, _>(5, ());
        handle.create_global::<Desktop, WlDataDeviceManager, _>(3, ());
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

/// Ask the desktop until it has an answer.
fn wait_for<T: Send + 'static>(
    steps: &Sender<Step>,
    ask: impl Fn(&Desktop) -> Option<T> + Clone + Send + 'static,
) -> T {
    for _ in 0..5000 {
        let (answer, answered) = channel();
        let ask = ask.clone();
        let step: Step = Box::new(move |desktop, _, _| answer.send(ask(desktop)).unwrap());
        steps.send(step).unwrap();
        if let Some(answer) = answered.recv().unwrap() {
            return answer;
        }
    }
    panic!("The desktop still waits");
}

/// Drag something with this format above a window.
fn drag(steps: &Sender<Step>, format: &'static str, window: usize) {
    let step: Step = Box::new(move |desktop, client, handle| {
        let device = desktop.device.as_ref().unwrap();
        let offer = client
            .create_resource::<WlDataOffer, _, Desktop>(handle, 3, ())
            .unwrap();
        device.data_offer(&offer);
        offer.offer(format.into());
        offer.source_actions(manager::DndAction::all());
        device.enter(1, &desktop.surfaces[window], 10.0, 20.0, Some(&offer));
        offer.action(manager::DndAction::Copy);
    });
    steps.send(step).unwrap();
}

fn next_events(woken: &Receiver<()>, count: usize) -> Vec<DropEvent> {
    let mut events = Vec::new();
    while events.len() < count {
        woken.recv_timeout(Duration::from_secs(10)).unwrap();
        events.extend(drops::take());
    }
    assert_eq!(events.len(), count);
    events
}

/// The window library.
struct Windows;

delegate_noop!(Windows: ignore client_compositor::WlCompositor);
delegate_noop!(Windows: ignore wl_surface::WlSurface);

impl wayland_client::Dispatch<wl_registry::WlRegistry, GlobalListContents> for Windows {
    fn event(
        _: &mut Self,
        _: &wl_registry::WlRegistry,
        _: wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &wayland_client::QueueHandle<Self>,
    ) {
    }
}

#[test]
fn test_files_of_another_program() {
    let (socket, other) = UnixStream::pair().unwrap();
    let steps = start_desktop(other);
    let connection = Connection::from_socket(socket).unwrap();
    let (globals, mut queue) = registry_queue_init::<Windows>(&connection).unwrap();
    let handle = queue.handle();
    let compositor: client_compositor::WlCompositor = globals.bind(&handle, 1..=4, ()).unwrap();
    let main = compositor.create_surface(&handle, ());
    let _second = compositor.create_surface(&handle, ());
    queue.roundtrip(&mut Windows).unwrap();
    let (wake, woken) = channel();
    drops::accept(main.id().as_ptr().addr(), move || wake.send(()).unwrap());
    let clipboard = Clipboard::from_connection(connection);
    wait_for(&steps, |desktop| desktop.device.as_ref().map(|_| ()));

    // Text, and files above another window, are ignored. So the next event is from the files.
    let leave = || {
        let step: Step = Box::new(|desktop, _, _| desktop.device.as_ref().unwrap().leave());
        steps.send(step).unwrap();
    };
    drag(&steps, "text/plain", 0);
    leave();
    drag(&steps, "text/uri-list", 1);
    leave();

    drag(&steps, "text/uri-list", 0);
    leave();
    let events = next_events(&woken, 2);
    assert_eq!(events, [DropEvent::Moved([10.0, 20.0]), DropEvent::Left]);

    drag(&steps, "text/uri-list", 0);
    let actions = wait_for(&steps, |desktop| desktop.actions);
    assert_eq!(actions, manager::DndAction::Copy, "files are never moved");
    let accepted = wait_for(&steps, |desktop| desktop.accepted.clone());
    assert_eq!(accepted, "text/uri-list");
    let step: Step = Box::new(|desktop, _, _| {
        let device = desktop.device.as_ref().unwrap();
        device.motion(2, 30.0, 40.0);
        device.drop();
        device.leave();
    });
    steps.send(step).unwrap();
    let expected = [
        DropEvent::Moved([10.0, 20.0]),
        DropEvent::Moved([30.0, 40.0]),
        DropEvent::Dropped([30.0, 40.0], FILES.into()),
    ];
    assert_eq!(next_events(&woken, 3), expected);
    wait_for(&steps, |desktop| desktop.is_finished.then_some(()));
    drops::stop();
    drop(clipboard);
}

#[test]
fn test_input_of_the_window() {
    let mut plugin = DropPlugin::default();
    let mut input = RawInput::default();
    plugin.add(vec![DropEvent::Moved([30.0, 60.0])], 1.5, &mut input);
    assert_eq!(input.events, [Event::PointerMoved(pos2(20.0, 40.0))]);
    assert_eq!(input.hovered_files.len(), 1);
    // The files still are there in the next frame.
    let mut input = RawInput::default();
    plugin.add(vec![], 1.5, &mut input);
    assert_eq!(input.hovered_files.len(), 1);

    let mut input = RawInput::default();
    let dropped = DropEvent::Dropped([30.0, 60.0], FILES.into());
    plugin.add(vec![dropped], 1.5, &mut input);
    assert_eq!(input.events, [Event::PointerMoved(pos2(20.0, 40.0))]);
    assert!(input.hovered_files.is_empty());
    let path = input.dropped_files[0].path();
    assert_eq!(path, Path::new("/photos/a b.jpg"));

    let mut input = RawInput::default();
    plugin.add(vec![DropEvent::Left], 1.5, &mut input);
    assert_eq!(input.events, [Event::PointerGone]);
}

#[test]
fn test_addresses() {
    let list = b"# comment\r\nfile:///a.jpg\r\nfile://localhost/b%C3%A4r%25.jpg\nFILE:/c%zz%4\r\n\
        file://server/d.jpg\r\nhttps://example.com/e.jpg\r\nfile:f.jpg\r\nfile:///g%FF\0";
    let last = PathBuf::from(OsString::from_vec(b"/g\xff".to_vec()));
    let expected = ["/a.jpg", "/bär%.jpg", "/c%zz%4"].map(PathBuf::from);
    assert_eq!(paths(list)[..3], expected);
    assert_eq!(paths(list)[3..], [last]);
}
