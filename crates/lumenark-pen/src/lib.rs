//! Reads the pens and keys of drawing tablets (ADR-043).
//!
//! Desktops on Wayland send pens only to programs that ask for tablets, which the window library
//! does not do. So without this crate, a pen moves the cursor there, but cannot click. On other
//! systems, a pen already works like a mouse, and nothing is read yet.
//!
//! All `unsafe` code is in the module for Wayland.

mod pad;
#[cfg(target_os = "linux")]
mod tool;
#[cfg(target_os = "linux")]
mod wayland;

use raw_window_handle::{HasDisplayHandle, HasWindowHandle};

pub use pad::{DialKind, Pad, PadAction, PadEvent};

/// The window that a pen points to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PenWindow {
    Main,
    /// Any other window of the app. There is only one at the moment.
    Second,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PenButton {
    /// The pen touches the tablet.
    Tip,
    /// The button next to the tip.
    Lower,
    Upper,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PenAction {
    /// The pen moved, or its pressure or tilt changed.
    Moved,
    Pressed(PenButton),
    Released(PenButton),
    /// The pen is too far away from the tablet, or points to something else. It was released before.
    Left,
}

/// Something that a pen did.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PenEvent {
    pub window: PenWindow,
    /// Seen from the top left corner of the window, in units of the desktop (not pixels).
    pub position: [f32; 2],
    pub action: PenAction,
    /// From 0 to 1. `None` if the pen cannot measure it.
    pub pressure: Option<f32>,
    /// To the right and to the user, in degrees. `None` if the pen cannot measure it.
    pub tilt: Option<[f32; 2]>,
    /// Whether this is the eraser at the other end of the pen.
    pub is_eraser: bool,
}

/// What the cursor of a pen looks like.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PenCursor {
    #[default]
    Arrow,
    Hand,
    Crosshair,
    Text,
    Grab,
    Grabbing,
    Move,
    ResizeColumn,
    ResizeRow,
    NotAllowed,
    Wait,
}

type PenError = Box<dyn std::error::Error + Send + Sync>;

/// Collects what pens do in the windows of this app, until it is dropped.
pub struct PenReader {
    #[cfg(target_os = "linux")]
    reader: wayland::Reader,
}

impl PenReader {
    /// `wake` is called on another thread as soon as there is something to [`take`](Self::take).
    ///
    /// Returns `None` if pens already work like a mouse, or if the desktop does not support tablets.
    ///
    /// The reader must be dropped before the connection of the window to the desktop ends.
    pub fn start(
        main_window: &(impl HasWindowHandle + HasDisplayHandle),
        wake: impl Fn(PenWindow) + Send + 'static,
    ) -> Result<Option<Self>, PenError> {
        #[cfg(target_os = "linux")]
        {
            let reader = wayland::Reader::start(main_window, Box::new(wake))?;
            Ok(reader.map(|reader| Self { reader }))
        }
        #[cfg(not(target_os = "linux"))]
        {
            let _ = (main_window, wake);
            Ok(None)
        }
    }

    /// What happened in a window since the last call, in this order.
    pub fn take(&self, window: PenWindow) -> Vec<PenEvent> {
        #[cfg(target_os = "linux")]
        return self.reader.take(window);
        #[cfg(not(target_os = "linux"))]
        {
            let _ = window;
            Vec::new()
        }
    }

    /// What keys and dials did for a window since the last call, in this order.
    pub fn take_pad_events(&self, window: PenWindow) -> Vec<PadEvent> {
        #[cfg(target_os = "linux")]
        return self.reader.take_pad_events(window);
        #[cfg(not(target_os = "linux"))]
        {
            let _ = window;
            Vec::new()
        }
    }

    /// The tablets with keys or dials. Known as soon as a window of this app has the keyboard.
    pub fn pads(&self) -> Vec<Pad> {
        #[cfg(target_os = "linux")]
        return self.reader.pads();
        #[cfg(not(target_os = "linux"))]
        Vec::new()
    }

    /// Change the cursor of the pen. Not all desktops can do this.
    pub fn set_cursor(&self, cursor: PenCursor) {
        #[cfg(target_os = "linux")]
        self.reader.set_cursor(cursor);
        #[cfg(not(target_os = "linux"))]
        let _ = cursor;
    }
}
