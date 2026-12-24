//! What can be done with a camera, without the details of a library.

use std::fs::File;
use std::time::Duration;

use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum TetherError {
    #[error("libgphoto2 is not installed: {0}")]
    LibraryMissing(String),

    #[error("Another program uses the camera. Close programs that show its photos")]
    InUse,

    #[error("The connection to the camera was lost")]
    Disconnected,

    #[error("The camera is busy")]
    Busy,

    #[error("The camera does not support this")]
    NotSupported,

    /// What the library says about any other problem.
    #[error("{0}")]
    Other(String),
}

/// How a camera describes itself.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CameraInfo {
    pub model: String,
    pub firmware: Option<String>,
}

/// A setting of a camera that photographers change often.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SettingKind {
    ShutterSpeed,
    Aperture,
    Iso,
    ExposureCompensation,
    WhiteBalance,
    FocusMode,
    /// Whether photos are also kept on the memory card.
    Storage,
}

impl SettingKind {
    pub const ALL: [Self; 7] = [
        Self::ShutterSpeed,
        Self::Aperture,
        Self::Iso,
        Self::ExposureCompensation,
        Self::WhiteBalance,
        Self::FocusMode,
        Self::Storage,
    ];
}

/// The current state of a setting. The values are texts of the camera.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Setting {
    pub kind: SettingKind,
    pub value: String,
    pub choices: Vec<String>,
    /// For example the aperture, if the camera chooses it.
    pub is_fixed: bool,
}

/// A photo on a camera.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CameraFile {
    pub folder: String,
    pub name: String,
}

impl CameraFile {
    /// Whether the photo is only in the memory of the camera, not on a card. Then the name does
    /// not come from the camera, and is used again after the next connection.
    pub fn is_temporary(&self) -> bool {
        self.folder == "/" && self.name.starts_with("capt")
    }
}

/// What came of asking for a photo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Captured {
    /// An event will tell about the file.
    Soon,
    File(CameraFile),
}

/// What happened in a camera.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    /// Nothing until now.
    Nothing,
    NewFile(CameraFile),
    CaptureComplete,
    SettingChanged,
    Other,
}

/// A connected camera. The connection ends when it is dropped.
pub trait TetherCamera {
    fn info(&mut self) -> CameraInfo;

    /// The settings that this camera has.
    fn settings(&mut self) -> Vec<Setting>;

    /// Use one of the choices of a setting.
    fn change_setting(&mut self, kind: SettingKind, value: &str) -> Result<(), TetherError>;

    /// Take a photo.
    fn capture(&mut self) -> Result<Captured, TetherError>;

    /// Wait until something happens, but not longer than `timeout`.
    fn next_event(&mut self, timeout: Duration) -> Result<Event, TetherError>;

    /// Write a photo to an empty file.
    fn download(&mut self, photo: &CameraFile, file: &File) -> Result<(), TetherError>;

    /// What the camera sees now, as a JPEG.
    fn preview(&mut self) -> Result<Vec<u8>, TetherError>;

    /// Close the shutter after previews, which also saves battery.
    fn end_previews(&mut self);
}
