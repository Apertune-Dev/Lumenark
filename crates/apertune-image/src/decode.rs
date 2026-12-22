//! Image decoding from file.

use std::path::Path;

use image::RgbaImage;
use tracing::debug;

use crate::error::ImageError;

/// Decode an image file into an RGBA buffer.
///
/// Supports JPEG and PNG in Milestone 1.
/// Returns the decoded image and its dimensions.
pub fn decode_image(path: &Path) -> Result<RgbaImage, ImageError> {
    debug!(path = %path.display(), "Decoding image");

    let img = image::open(path).map_err(|source| ImageError::Decode {
        path: path.to_path_buf(),
        source,
    })?;

    let rgba = img.to_rgba8();
    debug!(
        width = rgba.width(),
        height = rgba.height(),
        "Image decoded"
    );

    Ok(rgba)
}

/// Get the dimensions of an image file without fully decoding it.
pub fn image_dimensions(path: &Path) -> Result<(u32, u32), ImageError> {
    let reader = image::ImageReader::open(path)?.with_guessed_format()?;
    let (width, height) = reader
        .into_dimensions()
        .map_err(|source| ImageError::Decode {
            path: path.to_path_buf(),
            source,
        })?;
    Ok((width, height))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    /// Create a minimal valid JPEG file for testing.
    fn create_test_jpeg(path: &Path, width: u32, height: u32) {
        // JPEG doesn't support alpha — convert to RGB first
        let rgba = RgbaImage::from_pixel(width, height, image::Rgba([255, 0, 0, 255]));
        let rgb = image::DynamicImage::ImageRgba8(rgba).to_rgb8();
        rgb.save(path).unwrap();
    }

    #[test]
    fn test_decode_jpeg() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.jpg");
        create_test_jpeg(&path, 100, 80);

        let img = decode_image(&path).unwrap();
        assert_eq!(img.width(), 100);
        assert_eq!(img.height(), 80);
    }

    #[test]
    fn test_decode_png() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.png");
        let img = RgbaImage::from_pixel(50, 50, image::Rgba([0, 255, 0, 255]));
        img.save(&path).unwrap();

        let decoded = decode_image(&path).unwrap();
        assert_eq!(decoded.width(), 50);
        assert_eq!(decoded.height(), 50);
    }

    #[test]
    fn test_decode_nonexistent() {
        let result = decode_image(Path::new("/nonexistent/image.jpg"));
        assert!(result.is_err());
    }

    #[test]
    fn test_decode_invalid_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("invalid.jpg");
        let mut f = std::fs::File::create(&path).unwrap();
        f.write_all(b"this is not a valid image").unwrap();

        let result = decode_image(&path);
        assert!(result.is_err());
    }

    #[test]
    fn test_image_dimensions() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("dimensions.jpg");
        create_test_jpeg(&path, 200, 150);

        let (w, h) = image_dimensions(&path).unwrap();
        assert_eq!(w, 200);
        assert_eq!(h, 150);
    }
}
