//! What the file of a photo says about how and where it was taken, for a view of one photo.
//!
//! The catalog only has the camera and the lens, so that photos can be found by them.

use std::path::Path;

use lumenark_core::Position;
use lumenark_image::{Shot, photo_info};
use tracing::debug;

use crate::places::place_name;

/// How and where a photo was taken.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PhotoDetails {
    /// The camera, the lens, and the exposure.
    pub shot: Shot,
    /// The name of the place at the location in the catalog, which can differ from the file.
    pub place: Option<String>,
}

/// Read the details of a photo. This can take a while, because it reads whole RAW files.
///
/// `path` is `None` if the file is not on this computer. A file that cannot be read has no details,
/// because the Library shows missing files already.
pub fn photo_details(path: Option<&Path>, location: Option<[f64; 2]>) -> PhotoDetails {
    let shot = path.and_then(|path| match photo_info(path) {
        Ok(info) => Some(info.shot),
        Err(e) => {
            debug!(path = %path.display(), error = %e, "Failed to read the details of a photo");
            None
        }
    });
    let position = location.and_then(|[latitude, longitude]| Position::new(latitude, longitude));
    PhotoDetails {
        shot: shot.unwrap_or_default(),
        place: position.and_then(place_name),
    }
}

#[cfg(test)]
mod tests {
    use image::ImageEncoder;
    use image::codecs::jpeg::JpegEncoder;

    use super::*;

    /// EXIF data with an ISO value of 400 and nothing else.
    const EXIF: &[u8] = &[
        b'I', b'I', 42, 0, 8, 0, 0, 0, // The first directory starts at byte 8.
        1, 0, 0x69, 0x87, 4, 0, 1, 0, 0, 0, 26, 0, 0, 0, 0, 0, 0, 0, // The next one at 26.
        1, 0, 0x27, 0x88, 3, 0, 1, 0, 0, 0, 0x90, 1, 0, 0, 0, 0, 0, 0,
    ];

    #[test]
    fn test_details_of_a_file_and_its_location_in_the_catalog() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.jpg");
        let mut encoder = JpegEncoder::new(std::fs::File::create(&path).unwrap());
        encoder.set_exif_metadata(EXIF.to_vec()).unwrap();
        let pixels = image::RgbImage::new(6, 4);
        pixels.write_with_encoder(encoder).unwrap();

        let details = photo_details(Some(&path), Some([60.1699, 24.9384]));
        assert_eq!(details.shot.iso, Some(400.0));
        assert_eq!(details.shot.aperture, None);
        assert!(details.place.unwrap().contains("Helsinki"));
        assert_eq!(photo_details(Some(&path), None).place, None);
    }

    #[test]
    fn test_files_that_cannot_be_read() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.jpg");
        assert_eq!(photo_details(Some(&path), None), PhotoDetails::default());
        std::fs::write(&path, "no image").unwrap();
        assert_eq!(photo_details(Some(&path), None), PhotoDetails::default());
        // The place does not need the file.
        let details = photo_details(None, Some([60.1699, 24.9384]));
        assert!(details.place.is_some());
    }
}
