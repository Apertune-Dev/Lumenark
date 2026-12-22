//! Image encoding to file.

use std::fs::{File, OpenOptions};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use image::RgbaImage;
use image::codecs::jpeg::JpegEncoder;
use image::codecs::png::PngEncoder;
use lumenark_core::ImageFormat;
use tracing::debug;

use crate::error::ImageError;

/// Encode an image to a file.
///
/// The format is determined from the file extension. JPEG and PNG are
/// supported. The image is written to a temporary file in the same folder, which
/// replaces `path` only once it is complete. If anything fails, a file that was
/// already at `path` stays as it was.
///
/// # Arguments
/// * `image` - The image to encode
/// * `path` - Destination file path (extension determines format)
/// * `quality` - JPEG quality (1-100), ignored for PNG
pub fn encode_image(image: &RgbaImage, path: &Path, quality: u8) -> Result<(), ImageError> {
    debug!(path = %path.display(), quality = quality, "Encoding image");

    let format = detect_format(path)?;
    if !format.is_supported() {
        return Err(ImageError::UnsupportedFormat(format.to_string()));
    }

    let mut temporary = TemporaryFile::next_to(path)?;
    let mut writer = BufWriter::new(&mut temporary.file);
    write_image(image, format, quality, &mut writer).map_err(|source| ImageError::Encode {
        path: path.to_path_buf(),
        source,
    })?;
    writer.flush()?;
    drop(writer);
    temporary.replace(path)?;

    debug!(path = %path.display(), "Image encoded successfully");
    Ok(())
}

fn write_image(
    image: &RgbaImage,
    format: ImageFormat,
    quality: u8,
    writer: &mut impl Write,
) -> image::ImageResult<()> {
    match format {
        ImageFormat::Jpeg => {
            // JPEG has no alpha channel.
            let rgb = image::DynamicImage::ImageRgba8(image.clone()).to_rgb8();
            rgb.write_with_encoder(JpegEncoder::new_with_quality(writer, quality))
        }
        _ => image.write_with_encoder(PngEncoder::new(writer)),
    }
}

/// A file that is deleted again unless it replaces its destination.
struct TemporaryFile {
    file: File,
    path: PathBuf,
}

impl TemporaryFile {
    /// Create a hidden file in the folder of `destination`, so that it can be
    /// renamed without copying.
    fn next_to(destination: &Path) -> std::io::Result<Self> {
        static COUNTER: AtomicU32 = AtomicU32::new(0);

        let number = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = destination.with_file_name(format!(
            ".lumenark-export-{}-{number}.tmp",
            std::process::id()
        ));
        let file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)?;
        Ok(Self { file, path })
    }

    /// Finish writing and move the file to `destination`.
    fn replace(self, destination: &Path) -> std::io::Result<()> {
        self.file.sync_all()?;
        std::fs::rename(&self.path, destination)
    }
}

impl Drop for TemporaryFile {
    fn drop(&mut self) {
        // Fails when the file was already renamed, which is fine.
        let _ = std::fs::remove_file(&self.path);
    }
}

/// Detect the image format from a file path extension.
fn detect_format(path: &Path) -> Result<ImageFormat, ImageError> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default();
    ImageFormat::from_extension(ext).ok_or_else(|| ImageError::UnsupportedFormat(ext.to_string()))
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
    fn test_failed_encode_keeps_the_existing_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("output.jpg");
        std::fs::write(&path, b"previous export").unwrap();

        // JPEG is limited to 65,535 pixels per side.
        let too_wide = RgbaImage::new(70_000, 1);
        assert!(encode_image(&too_wide, &path, 90).is_err());

        assert_eq!(std::fs::read(&path).unwrap(), b"previous export");
        let files = std::fs::read_dir(dir.path()).unwrap().count();
        assert_eq!(files, 1, "temporary file was left behind");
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
