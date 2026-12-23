//! Decoding of RAW files from cameras (ADR-016).

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;

use flashraw::{DecodeOptions, Demosaic, FlashRaw, OutputFormat};
use image::RgbaImage;

use crate::decode::{DecodedImage, PhotoInfo};
use crate::error::ImageError;
use crate::metadata::{Metadata, capture_time};

/// Develop a RAW file with the white balance and brightness that the camera chose.
/// The result is upright and in sRGB.
///
/// With `is_reduced`, it has half the width and height, which is much faster.
pub(crate) fn decode_raw(path: &Path, is_reduced: bool) -> Result<DecodedImage, ImageError> {
    with_file(path, |raw| {
        let mut options = DecodeOptions::new(OutputFormat::Rgba8);
        // Cameras add new ways of compression. The preview is better than nothing.
        options.preview_fallback = true;
        if is_reduced {
            options.demosaic = Demosaic::HalfSize;
        }
        let frame = raw.decode(options).map_err(|e| e.to_string())?;
        let pixels = frame.as_u8().unwrap_or_default().to_vec();
        let image = RgbaImage::from_raw(frame.width, frame.height, pixels);
        Ok(DecodedImage {
            image: image.ok_or("The decoder returned an incomplete image")?,
            metadata: Metadata::of_raw(raw.exif_bytes().map(<[u8]>::to_vec)),
        })
    })
}

pub(crate) fn raw_info(path: &Path) -> Result<PhotoInfo, ImageError> {
    with_file(path, |raw| {
        let metadata = raw.metadata();
        let size = if metadata.orientation.swaps_dimensions() {
            (metadata.height, metadata.width)
        } else {
            (metadata.width, metadata.height)
        };
        let exif = raw.exif_bytes().map(<[u8]>::to_vec);
        Ok(PhotoInfo {
            size,
            captured_at: exif.and_then(capture_time),
        })
    })
}

/// Open a RAW file. Errors in the decoder must not affect other photos, so a panic
/// counts as a damaged file.
fn with_file<T>(
    path: &Path,
    read: impl FnOnce(&FlashRaw) -> Result<T, String>,
) -> Result<T, ImageError> {
    // Not mapped into memory, because that crashes when a drive is disconnected.
    let content = std::fs::read(path)?;
    let result = catch_unwind(AssertUnwindSafe(|| {
        let raw = FlashRaw::open(content).map_err(|e| e.to_string())?;
        read(&raw)
    }));
    result
        .unwrap_or_else(|_| Err("The decoder failed".to_string()))
        .map_err(|message| ImageError::Raw {
            path: path.to_path_buf(),
            message,
        })
}

#[cfg(test)]
mod tests {
    use crate::decode::{decode_image, decode_reduced, photo_info};
    use crate::encode::encode_image;
    use crate::test_support::sample_dng;

    const RED: [u16; 4] = [40000, 4000, 4000, 4000];

    #[test]
    fn test_decode_raw() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("photo.DNG");
        std::fs::write(&path, sample_dng(64, 48, 1, RED)).unwrap();

        let decoded = decode_image(&path).unwrap();
        assert_eq!(decoded.image.dimensions(), (64, 48));
        let [r, g, b, a] = decoded.image.get_pixel(30, 20).0;
        assert!(r > 150 && r > 2 * g && r > 2 * b, "{r} {g} {b}");
        assert_eq!(a, 255);

        let reduced = decode_reduced(&path).unwrap();
        assert_eq!(reduced.dimensions(), (32, 24));

        let info = photo_info(&path).unwrap();
        assert_eq!(info.size, (64, 48));
        let time = info.captured_at.unwrap().to_string();
        assert_eq!(time, "2025-03-14 19:12:05");
    }

    #[test]
    fn test_sideways_raw_is_turned_upright() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("portrait.dng");
        std::fs::write(&path, sample_dng(64, 48, 6, RED)).unwrap();
        let decoded = decode_image(&path).unwrap();
        assert_eq!(decoded.image.dimensions(), (48, 64));
        assert_eq!(photo_info(&path).unwrap().size, (48, 64));

        // Exports are upright already, but keep the date.
        let export = dir.path().join("export.jpg");
        encode_image(&decoded.image, &decoded.metadata, &export, 90).unwrap();
        let info = photo_info(&export).unwrap();
        assert_eq!(info.size, (48, 64));
        assert!(info.captured_at.is_some());
    }

    #[test]
    fn test_damaged_raw_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("damaged.dng");
        let content = sample_dng(64, 48, 1, RED);
        for length in [0, 4, 9, 60, 150] {
            std::fs::write(&path, &content[..length]).unwrap();
            assert!(decode_image(&path).is_err(), "{length}");
            assert!(photo_info(&path).is_err(), "{length}");
        }
    }

    /// Set `LUMENARK_RAW_FILES` to a folder to check it with real photos.
    #[test]
    fn test_real_raw_files() {
        let Ok(folder) = std::env::var("LUMENARK_RAW_FILES") else {
            return;
        };
        for entry in std::fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            let extension = path.extension().and_then(|e| e.to_str()).unwrap_or("");
            let format = lumenark_core::ImageFormat::from_extension(extension);
            if !format.is_some_and(|format| format.is_raw()) {
                continue;
            }
            let decoded = decode_image(&path);
            let decoded = decoded.unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            let info = photo_info(&path).unwrap();
            assert_eq!(decoded.image.dimensions(), info.size, "{}", path.display());
            assert!(info.captured_at.is_some(), "{}", path.display());
            assert!(decoded.metadata.jpeg_exif().is_some(), "{}", path.display());
        }
    }
}
