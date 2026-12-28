//! Lens correction: finding the lens of a photo, and what has to move where.

use lumenark_core::Position;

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

/// Stands instead of a lens in photos that consist of others side by side. The lens was corrected already, also if the camera
/// has only one.
pub(crate) const PANORAMA_LENS: &str = "Panorama";

/// Shutter speed as cameras display it: a reciprocal below one second,
/// plain seconds at and above one second.
pub fn format_shutter_speed(seconds: f32) -> String {
    if seconds < 1.0 {
        format!("1/{} s", (1.0 / seconds).round() as u32)
    } else if seconds.fract() == 0.0 {
        format!("{} s", seconds as u32)
    } else {
        format!("{seconds:.1} s")
    }
}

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
    /// Where the photo was taken, from the GPS tags.
    pub position: Option<Position>,
}

#[cfg(test)]
mod shot_tests {
    use super::*;

    #[test]
    fn test_format_shutter_speed() {
        assert_eq!(format_shutter_speed(1.0 / 250.0), "1/250 s");
        assert_eq!(format_shutter_speed(0.5), "1/2 s");
        assert_eq!(format_shutter_speed(1.0), "1 s");
        assert_eq!(format_shutter_speed(2.0), "2 s");
        assert_eq!(format_shutter_speed(2.5), "2.5 s");
        assert_eq!(format_shutter_speed(30.0), "30 s");
    }
}
