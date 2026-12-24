//! Controlling cameras that are connected by USB, with libgphoto2 (ADR-030).
//!
//! The library is under the LGPL. It is not linked but loaded when it is needed, so the app
//! also starts without it. It has no official version for Windows, so this crate is empty there.
//!
//! All `unsafe` code is in the modules `ffi` and `gphoto2`.
#![cfg(unix)]

mod camera;
mod ffi;
mod gphoto2;

pub use camera::{
    CameraFile, CameraInfo, Captured, Event, Setting, SettingKind, TetherCamera, TetherError,
};
pub use gphoto2::{FoundCamera, Gphoto2Camera, check_library, find_cameras};
