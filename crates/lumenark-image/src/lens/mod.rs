//! Lens correction: finding the lens of a photo, and what has to move where.

mod database;
mod embedded;
mod moved;
mod name;
mod warp;

pub use database::{Lens, LensDatabase, LensImportReport, MAX_IMPORT_NODES};
pub(crate) use embedded::embedded_profile;
pub use moved::LensMove;
pub(crate) use warp::Warp;
pub use warp::validate_lens_correction;

/// What a camera stored about itself and its lens.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Shot {
    pub camera_maker: Option<String>,
    pub camera: Option<String>,
    pub lens: Option<String>,
    /// In millimeters.
    pub focal_length: Option<f32>,
    /// The f-number.
    pub aperture: Option<f32>,
    /// The ISO sensitivity.
    pub iso: Option<f32>,
    /// The shutter speed in seconds.
    pub shutter_speed: Option<f32>,
    /// How much smaller the sensor is than 36 x 24 mm, according to the camera.
    pub crop_factor: Option<f32>,
}
