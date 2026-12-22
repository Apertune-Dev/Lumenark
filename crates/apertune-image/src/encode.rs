//! Image encoding to file.

use std::path::Path;

use image::{ImageFormat, RgbaImage};
use tracing::debug;

use crate::error::ImageError;

/// Encode an image to a file.
///
/// The format is determined from the file extension.
/// Supports JPEG and PNG in Milestone 1.
///
/// # Arguments
/// * `image` - The image to encode
/// * `path` - Destination file path (extension determines format)
/// * `quality` - JPEG quality (1-100), ignored for PNG
pub fn encode_image(image: &RgbaImage, path: &Path, quality: u8) -> Result<(), ImageError> {
    debug!(path = %path.display(), quality = quality, "Encoding image");

    let format = detect_format(path)?;

    match format {
        ImageFormat::Jpeg => {
            // Convert RGBA to RGB for JPEG (no alpha support)
            let rgb_img = image::DynamicImage::ImageRgba8(image.clone()).to_rgb8();
            let mut file = std::fs::File::create(path)?;
            let encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut file, quality);
            rgb_img
                .write_with_encoder(encoder)
                .map_err(|source| ImageError::Encode {
                    path: path.to_path_buf(),
                    source,
                })?;
        }
        ImageFormat::Png => {
            image
                .save_with_format(path, ImageFormat::Png)
                .map_err(|source| ImageError::Encode {
                    path: path.to_path_buf(),
                    source,
                })?;
        }
        _ => {
            return Err(ImageError::UnsupportedFormat(format!("{:?}", format)));
        }
    }

    debug!(path = %path.display(), "Image encoded successfully");
    Ok(())
}

/// Detect the image format from a file path extension.
fn detect_format(path: &Path) -> Result<ImageFormat, ImageError> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_lowercase())
        .unwrap_or_default();

    match ext.as_str() {
        "jpg" | "jpeg" => Ok(ImageFormat::Jpeg),
        "png" => Ok(ImageFormat::Png),
        _ => Err(ImageError::UnsupportedFormat(ext)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgba, RgbaImage};

    #[test]
    fn test_encode_jpeg() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("output.jpg");

        let img = RgbaImage::from_pixel(100, 100, Rgba([255, 0, 0, 255]));
        encode_image(&img, &path, 90).unwrap();

        assert!(path.exists());
        // Verify it can be decoded back
        let decoded = image::open(&path).unwrap();
        assert_eq!(decoded.width(), 100);
        assert_eq!(decoded.height(), 100);
    }

    #[test]
    fn test_encode_png() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("output.png");

        let img = RgbaImage::from_pixel(50, 50, Rgba([0, 255, 0, 128]));
        encode_image(&img, &path, 90).unwrap();

        assert!(path.exists());
        let decoded = image::open(&path).unwrap();
        assert_eq!(decoded.width(), 50);
    }

    #[test]
    fn test_encode_unsupported_format() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("output.bmp");

        let img = RgbaImage::from_pixel(10, 10, Rgba([0, 0, 0, 255]));
        let result = encode_image(&img, &path, 90);
        assert!(result.is_err());
    }

    #[test]
    fn test_encode_no_extension() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("output");

        let img = RgbaImage::from_pixel(10, 10, Rgba([0, 0, 0, 255]));
        let result = encode_image(&img, &path, 90);
        assert!(result.is_err());
    }

    #[test]
    fn test_jpeg_quality_affects_size() {
        let dir = tempfile::tempdir().unwrap();

        // Create a gradient image (compresses differently at different qualities)
        let mut img = RgbaImage::new(200, 200);
        for y in 0..200 {
            for x in 0..200 {
                img.put_pixel(x, y, Rgba([x as u8, y as u8, 128, 255]));
            }
        }

        let path_low = dir.path().join("low.jpg");
        let path_high = dir.path().join("high.jpg");

        encode_image(&img, &path_low, 10).unwrap();
        encode_image(&img, &path_high, 95).unwrap();

        let size_low = std::fs::metadata(&path_low).unwrap().len();
        let size_high = std::fs::metadata(&path_high).unwrap().len();

        // Higher quality should produce a larger file
        assert!(size_high > size_low);
    }

    #[test]
    fn test_roundtrip_preserves_dimensions() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("roundtrip.jpg");

        let original = RgbaImage::from_pixel(320, 240, Rgba([128, 64, 32, 255]));
        encode_image(&original, &path, 95).unwrap();

        let decoded = crate::decode_image(&path).unwrap();
        assert_eq!(decoded.width(), 320);
        assert_eq!(decoded.height(), 240);
    }
}
