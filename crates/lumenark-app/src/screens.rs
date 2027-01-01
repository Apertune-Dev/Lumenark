//! Screens: their colors, and the second window.
//!
//! [`colors`] knows which screen shows which window, and its color profile (ADR-035). [`hdr`] shows
//! photos brighter than white (ADR-037), and [`settings`] is where the user changes both.
//! [`second_window`] shows the photo on another screen, which [`second_screen`] finds, and can
//! follow the [`latest_capture`]. [`map`] tells where a photo lies on the screen.

pub mod colors;
pub mod hdr;
pub mod latest_capture;
pub mod map;
pub mod second_screen;
pub mod second_window;
pub mod settings;
pub mod start_size;
