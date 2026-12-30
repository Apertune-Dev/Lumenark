//! Lumenark: Files that are dragged into a window from another program.
//!
//! Desktops send them to the data device of the clipboard, and some to only one device of each
//! program. So they can only be received here. Each window has its own clipboard, but all of them
//! share what is in this module, because any of them can get the files.

use std::sync::{Mutex, MutexGuard, PoisonError};

use sctk::reexports::client::Proxy;
use sctk::reexports::client::protocol::wl_data_device::WlDataDevice;

/// The format in which programs offer files.
pub(crate) const URI_LIST: &str = "text/uri-list";

/// What happens to files that another program offers. Positions are seen from the top left corner of
/// the window, in units of the desktop.
#[derive(Debug, Clone, PartialEq)]
pub enum DropEvent {
    /// Files are above the window.
    Moved([f64; 2]),
    /// They are not above the window anymore, and were not dropped.
    Left,
    /// They were dropped. Contains their addresses in the format `text/uri-list`.
    Dropped([f64; 2], Vec<u8>),
}

struct Target {
    surface: usize,
    wake: Box<dyn Fn() + Send>,
}

struct Shared {
    target: Option<Target>,
    /// The device that receives the current drag. Some desktops tell all devices about it.
    device: Option<WlDataDevice>,
    events: Vec<DropEvent>,
}

static SHARED: Mutex<Shared> =
    Mutex::new(Shared { target: None, device: None, events: Vec::new() });

fn lock() -> MutexGuard<'static, Shared> {
    SHARED.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Shared {
    fn add(&mut self, event: DropEvent) {
        if let Some(target) = &self.target {
            self.events.push(event);
            (target.wake)();
        }
    }
}

/// Accept files in the window with the `wl_surface` at this address. `wake` is called on another
/// thread as soon as there is something to [`take`].
pub fn accept(surface: usize, wake: impl Fn() + Send + 'static) {
    lock().target = Some(Target { surface, wake: Box::new(wake) });
}

/// Do not accept files anymore.
pub fn stop() {
    let mut shared = lock();
    shared.target = None;
    shared.device = None;
    shared.events.clear();
}

/// What happened since the last call, in this order.
pub fn take() -> Vec<DropEvent> {
    std::mem::take(&mut lock().events)
}

/// Returns whether `device` has to receive the files.
pub(crate) fn enter(device: &WlDataDevice, surface: usize, position: [f64; 2]) -> bool {
    let mut shared = lock();
    let is_taken =
        shared.device.as_ref().is_some_and(|other| other != device && other.is_alive());
    let is_target = shared.target.as_ref().is_some_and(|target| target.surface == surface);
    if is_taken || !is_target {
        return false;
    }
    shared.device = Some(device.clone());
    shared.add(DropEvent::Moved(position));
    true
}

pub(crate) fn motion(device: &WlDataDevice, position: [f64; 2]) {
    let mut shared = lock();
    if shared.device.as_ref() == Some(device) {
        shared.add(DropEvent::Moved(position));
    }
}

pub(crate) fn leave(device: &WlDataDevice) {
    let mut shared = lock();
    if shared.device.take_if(|current| current == device).is_some() {
        shared.add(DropEvent::Left);
    }
}

/// Returns whether `device` has to read the files. Ends the drag, so nothing leaves afterwards.
pub(crate) fn drop_performed(device: &WlDataDevice) -> bool {
    lock().device.take_if(|current| current == device).is_some()
}

/// `None` if the files could not be read.
pub(crate) fn finish(position: [f64; 2], addresses: Option<Vec<u8>>) {
    lock().add(match addresses {
        Some(addresses) => DropEvent::Dropped(position, addresses),
        None => DropEvent::Left,
    });
}
