//! Image encoding to file.

use std::fs::{File, OpenOptions};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use image::codecs::jpeg::JpegEncoder;
use image::codecs::png::PngEncoder;
use image::{ImageEncoder, RgbImage};
use lumenark_core::ImageFormat;
use tracing::debug;

use crate::error::ImageError;
use crate::linear_image::LinearImage;
use crate::metadata::Metadata;

/// Bits per channel of a PNG file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BitDepth {
    /// Small files, enough for finished photos.
    Eight,
    /// For editing in another app.
    #[default]
    Sixteen,
}

/// How to write an image file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EncodeOptions {
    /// Quality of JPEG files, from 1 to 100.
    pub jpeg_quality: u8,
    /// Bits per channel of PNG files. JPEG files always have 8.
    pub png_depth: BitDepth,
}

/// Encode an image to a file, in sRGB.
///
/// The format is determined from the file extension. JPEG and PNG are
/// supported. The image is written to a temporary file in the same folder, which
/// replaces `path` only once it is complete. If anything fails, a file that was
/// already at `path` stays as it was.
///
/// # Arguments
/// * `image` - The image to encode
/// * `metadata` - Metadata to store in the file
/// * `path` - Destination file path (extension determines format)
/// * `options` - Quality and precision
pub fn encode_image(
    image: &LinearImage,
    metadata: &Metadata,
    path: &Path,
    options: EncodeOptions,
) -> Result<(), ImageError> {
    debug!(path = %path.display(), ?options, "Encoding image");

    let format = detect_format(path)?;
    if !format.is_exportable() {
        return Err(ImageError::UnsupportedFormat(format.to_string()));
    }

    let mut temporary = TemporaryFile::next_to(path)?;
    let mut writer = BufWriter::new(&mut temporary.file);
    write_image(image, metadata, format, options, &mut writer).map_err(|source| {
        ImageError::Encode {
            path: path.to_path_buf(),
            source,
        }
    })?;
    writer.flush()?;
    drop(writer);
    temporary.replace(path)?;

    debug!(path = %path.display(), "Image encoded successfully");
    Ok(())
}

fn write_image(
    image: &LinearImage,
    metadata: &Metadata,
    format: ImageFormat,
    options: EncodeOptions,
    writer: &mut impl Write,
) -> image::ImageResult<()> {
    match format {
        ImageFormat::Jpeg => {
            // JPEG has no alpha channel.
            let rgb: RgbImage = image::DynamicImage::ImageRgba8(image.to_rgba8()).into_rgb8();
            let mut encoder = JpegEncoder::new_with_quality(writer, options.jpeg_quality);
            add_metadata(&mut encoder, metadata.jpeg_exif(), metadata.icc_profile())?;
            rgb.write_with_encoder(encoder)
        }
        _ => {
            let mut encoder = PngEncoder::new(writer);
            add_metadata(&mut encoder, metadata.exif(), metadata.icc_profile())?;
            match options.png_depth {
                BitDepth::Eight => image.to_rgba8().write_with_encoder(encoder),
                BitDepth::Sixteen => image.to_rgba16().write_with_encoder(encoder),
            }
        }
    }
}

fn add_metadata(
    encoder: &mut impl ImageEncoder,
    exif: Option<Vec<u8>>,
    icc_profile: Option<Vec<u8>>,
) -> image::ImageResult<()> {
    if let Some(exif) = exif {
        encoder
            .set_exif_metadata(exif)
            .map_err(image::ImageError::Unsupported)?;
    }
    if let Some(icc_profile) = icc_profile {
        encoder
            .set_icc_profile(icc_profile)
            .map_err(image::ImageError::Unsupported)?;
    }
    Ok(())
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

    fn with_quality(jpeg_quality: u8) -> EncodeOptions {
        EncodeOptions {
            jpeg_quality,
            png_depth: BitDepth::Eight,
        }
    }
    use crate::linear_image::Rgba16Image;
    use image::{Rgba, RgbaImage};

    #[test]
    fn test_encode_jpeg() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("output.jpg");

        let img = RgbaImage::from_pixel(100, 100, Rgba([255, 0, 0, 255]));
        encode_image(
            &img.clone().into(),
            &Metadata::default(),
            &path,
            with_quality(90),
        )
        .unwrap();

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
        encode_image(
            &img.clone().into(),
            &Metadata::default(),
            &path,
            with_quality(90),
        )
        .unwrap();

        assert!(path.exists());
        let decoded = image::open(&path).unwrap();
        assert_eq!(decoded.width(), 50);
    }

    #[test]
    fn test_png_with_16_bits() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("fine.png");
        // Less than one step of an 8-bit image apart.
        let image =
            Rgba16Image::from_fn(4, 1, |x, _| Rgba([30000 + x as u16 * 40, 0, 65535, 65535]));
        let options = EncodeOptions {
            jpeg_quality: 90,
            png_depth: BitDepth::Sixteen,
        };
        encode_image(&image.into(), &Metadata::default(), &path, options).unwrap();

        let file = image::open(&path).unwrap();
        assert_eq!(file.color(), image::ColorType::Rgba16);
        let decoded = crate::decode_image(&path).unwrap().image;
        let red: Vec<f32> = (0..4).map(|x| decoded.get(x, 0)[0]).collect();
        assert!(red.is_sorted_by(|a, b| a < b), "{red:?}");
    }

    #[test]
    fn test_failed_encode_keeps_the_existing_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("output.jpg");
        std::fs::write(&path, b"previous export").unwrap();

        // JPEG is limited to 65,535 pixels per side.
        let too_wide = RgbaImage::new(70_000, 1);
        assert!(
            encode_image(
                &too_wide.clone().into(),
                &Metadata::default(),
                &path,
                with_quality(90)
            )
            .is_err()
        );

        assert_eq!(std::fs::read(&path).unwrap(), b"previous export");
        let files = std::fs::read_dir(dir.path()).unwrap().count();
        assert_eq!(files, 1, "temporary file was left behind");
    }

    #[test]
    fn test_encode_unsupported_format() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("output.bmp");

        let img = RgbaImage::from_pixel(10, 10, Rgba([0, 0, 0, 255]));
        let result = encode_image(
            &img.clone().into(),
            &Metadata::default(),
            &path,
            with_quality(90),
        );
        assert!(result.is_err());
    }

    #[test]
    fn test_encode_no_extension() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("output");

        let img = RgbaImage::from_pixel(10, 10, Rgba([0, 0, 0, 255]));
        let result = encode_image(
            &img.clone().into(),
            &Metadata::default(),
            &path,
            with_quality(90),
        );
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

        encode_image(
            &img.clone().into(),
            &Metadata::default(),
            &path_low,
            with_quality(10),
        )
        .unwrap();
        encode_image(
            &img.clone().into(),
            &Metadata::default(),
            &path_high,
            with_quality(95),
        )
        .unwrap();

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
        encode_image(
            &original.clone().into(),
            &Metadata::default(),
            &path,
            with_quality(95),
        )
        .unwrap();

        let decoded = crate::decode_image(&path).unwrap().image;
        assert_eq!(decoded.width(), 320);
        assert_eq!(decoded.height(), 240);
    }

    #[test]
    fn test_metadata_is_kept_except_orientation() {
        let dir = tempfile::tempdir().unwrap();
        let exif = |orientation| {
            let mut exif = b"II*\0\x08\0\0\0".to_vec();
            exif.extend([2, 0]); // Two entries
            exif.extend([0x0f, 0x01, 2, 0, 4, 0, 0, 0, b'C', b'a', b'm', 0]); // Maker
            exif.extend([0x12, 0x01, 3, 0, 1, 0, 0, 0, orientation, 0, 0, 0]);
            exif.extend([0, 0, 0, 0]);
            exif
        };
        let profile = |color_space: &[u8]| [&[0; 16], color_space, &[0; 120]].concat();

        for (color_space, is_kept) in [(b"RGB ", true), (b"CMYK", false)] {
            let original = dir.path().join("original.png");
            let mut encoder = PngEncoder::new(File::create(&original).unwrap());
            encoder.set_exif_metadata(exif(6)).unwrap();
            encoder.set_icc_profile(profile(color_space)).unwrap();
            RgbaImage::new(20, 10).write_with_encoder(encoder).unwrap();
            let decoded = crate::decode_image(&original).unwrap();

            for name in ["export.jpg", "export.png"] {
                let path = dir.path().join(name);
                encode_image(&decoded.image, &decoded.metadata, &path, with_quality(90)).unwrap();
                let export = crate::decode_image(&path).unwrap();
                assert_eq!(export.image.dimensions(), (10, 20), "{name}");
                assert_eq!(export.metadata.exif(), Some(exif(1)), "{name}");
                let expected = is_kept.then(|| profile(color_space));
                assert_eq!(export.metadata.icc_profile(), expected, "{name}");
            }
        }
    }
}
