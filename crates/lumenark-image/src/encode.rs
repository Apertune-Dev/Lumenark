//! Image encoding to file.

use std::fs::{File, OpenOptions};
use std::io::{BufWriter, Seek, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use image::codecs::avif::AvifEncoder;
use image::codecs::jpeg::JpegEncoder;
use image::codecs::png::PngEncoder;
use image::codecs::webp::WebPEncoder;
use image::error::EncodingError;
use image::{ImageEncoder, RgbImage};
use lumenark_core::{ColorSpace, ImageFormat};
use tracing::debug;

use crate::error::ImageError;
use crate::linear_image::LinearImage;
use crate::metadata::Metadata;
use crate::profile::{Encoder, icc_data};
use crate::tiff_file;

/// Bits per channel of PNG and TIFF files.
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
    /// Colors that the file does not contain are clipped.
    pub color_space: ColorSpace,
    /// Quality of JPEG and AVIF files, from 1 to 100.
    pub jpeg_quality: u8,
    /// Bits per channel of PNG and TIFF files. JPEG files always have 8.
    pub bit_depth: BitDepth,
}

/// Encode an image to a file.
///
/// The format is determined from the file extension. JPEG, PNG, TIFF, WebP
/// (lossless), and AVIF are supported. AVIF is 8-bit only and cannot embed an
/// ICC profile (accepted limitation, see docs/roadmap.md). DNG export is
/// handled separately in
/// `lumenark-services` as a file copy, not an encode. The image is written
/// to a temporary file in the same folder, which replaces `path` only once
/// it is complete. If anything fails, a file that was already at `path`
/// stays as it was.
///
/// # Arguments
/// * `image` - The image to encode
/// * `metadata` - Metadata to store in the file
/// * `path` - Destination file path (extension determines format)
/// * `options` - Colors, quality, and precision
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
    // DNG is a RAW container; exporting to DNG means copying the original
    // file, not encoding pixels. This is handled in lumenark-services.
    if format == ImageFormat::Dng {
        return Err(ImageError::UnsupportedFormat(
            "DNG export copies the original file; use export_image_with_policy".to_string(),
        ));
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
    writer: &mut (impl Write + Seek),
) -> image::ImageResult<()> {
    let metadata = metadata.with_color_space(options.color_space);
    let profile = icc_data(options.color_space);
    let encoder = Encoder::of(options.color_space);
    match format {
        ImageFormat::Jpeg => {
            // JPEG has no alpha channel.
            let rgb: RgbImage =
                image::DynamicImage::ImageRgba8(image.encode_8(&encoder)).into_rgb8();
            let mut jpeg = JpegEncoder::new_with_quality(writer, options.jpeg_quality);
            add_metadata(&mut jpeg, metadata.jpeg_exif(), profile)?;
            rgb.write_with_encoder(jpeg)
        }
        ImageFormat::Webp => {
            // The image crate's WebP encoder is lossless-only (VP8L).
            // Lossy WebP would need libwebp bindings; tracked as a future enhancement.
            let rgba = image.encode_8(&encoder);
            let mut webp = WebPEncoder::new_lossless(writer);
            add_metadata(&mut webp, metadata.exif(), profile)?;
            rgba.write_with_encoder(webp)
        }
        ImageFormat::Avif => {
            // Accepted limitation: the image crate's AVIF encoder is 8-bit only
            // and cannot embed an ICC profile. Viewers assume sRGB. EXIF is kept.
            // Tracking: docs/roadmap.md known gaps. A future change could use
            // libavif bindings for 16-bit and ICC support.
            // Speed 4 matches the `cavif` default: a reasonable size/time tradeoff.
            let rgba = image.encode_8(&encoder);
            let mut avif = AvifEncoder::new_with_speed_quality(writer, 4, options.jpeg_quality);
            if let Some(exif) = metadata.exif() {
                avif.set_exif_metadata(exif)
                    .map_err(image::ImageError::Unsupported)?;
            }
            rgba.write_with_encoder(avif)
        }
        ImageFormat::Tiff => tiff_file::write(
            image,
            &encoder,
            options.bit_depth,
            &metadata,
            profile,
            writer,
        )
        .map_err(|e| {
            let format = image::ImageFormat::Tiff.into();
            image::ImageError::Encoding(EncodingError::new(format, e))
        }),
        _ => {
            let mut png = PngEncoder::new(writer);
            add_metadata(&mut png, metadata.exif(), profile)?;
            match options.bit_depth {
                BitDepth::Eight => image.encode_8(&encoder).write_with_encoder(png),
                BitDepth::Sixteen => image.encode_16(&encoder).write_with_encoder(png),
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
            color_space: ColorSpace::Srgb,
            bit_depth: BitDepth::Eight,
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
    fn test_encode_webp() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("output.webp");

        let img = RgbaImage::from_pixel(50, 50, Rgba([0, 0, 255, 255]));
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
        assert_eq!(decoded.height(), 50);
        // WebP is lossless, so the pixel color should be preserved.
        let rgba = decoded.to_rgba8();
        let pixel = rgba.get_pixel(0, 0);
        assert_eq!(pixel[2], 255, "blue channel should be preserved");
    }

    #[test]
    fn test_encode_avif() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("output.avif");

        let img = RgbaImage::from_pixel(50, 50, Rgba([0, 0, 255, 255]));
        encode_image(
            &img.clone().into(),
            &Metadata::default(),
            &path,
            with_quality(80),
        )
        .unwrap();

        assert!(path.exists());
        // AVIF is lossy; just verify the file is non-trivial and has the AVIF signature.
        let bytes = std::fs::read(&path).unwrap();
        assert!(bytes.len() > 100, "AVIF file should not be empty");
        // ISOBMFF box: bytes 4..8 are "ftyp", bytes 8..12 are the brand.
        assert_eq!(&bytes[4..8], b"ftyp", "missing ftyp box");
        assert_eq!(&bytes[8..12], b"avif", "missing avif brand");
    }

    #[test]
    fn test_encode_dng_is_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("output.dng");

        let img = RgbaImage::from_pixel(10, 10, Rgba([0, 0, 0, 255]));
        let result = encode_image(
            &img.clone().into(),
            &Metadata::default(),
            &path,
            with_quality(90),
        );
        assert!(result.is_err(), "DNG encode should be rejected");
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
            color_space: ColorSpace::Srgb,
            bit_depth: BitDepth::Sixteen,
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

    /// Little-endian EXIF data with maker, orientation, and color space.
    fn exif(orientation: u8, color_space: u16) -> Vec<u8> {
        let [low, high] = color_space.to_le_bytes();
        let mut exif = b"II*\0\x08\0\0\0".to_vec();
        exif.extend([3, 0]); // Three entries
        exif.extend([0x0f, 0x01, 2, 0, 4, 0, 0, 0, b'C', b'a', b'm', 0]); // Maker
        exif.extend([0x12, 0x01, 3, 0, 1, 0, 0, 0, orientation, 0, 0, 0]);
        exif.extend([0x69, 0x87, 4, 0, 1, 0, 0, 0, 50, 0, 0, 0]); // EXIF directory
        exif.extend([0, 0, 0, 0]);
        exif.extend([2, 0]);
        exif.extend([0x27, 0x88, 3, 0, 1, 0, 0, 0, 200, 0, 0, 0]); // Sensitivity
        exif.extend([0x01, 0xa0, 3, 0, 1, 0, 0, 0, low, high, 0, 0]);
        exif.extend([0, 0, 0, 0]);
        exif
    }

    fn write_sample(path: &Path, color: [u8; 4], profile: Vec<u8>) {
        let mut encoder = PngEncoder::new(File::create(path).unwrap());
        encoder.set_exif_metadata(exif(6, 1)).unwrap();
        encoder.set_icc_profile(profile).unwrap();
        let image = RgbaImage::from_pixel(20, 10, Rgba(color));
        image.write_with_encoder(encoder).unwrap();
    }

    #[test]
    fn test_metadata_is_kept_except_orientation() {
        let dir = tempfile::tempdir().unwrap();
        let original = dir.path().join("original.png");
        write_sample(&original, [90, 90, 90, 255], b"damaged".to_vec());
        let decoded = crate::decode_image(&original).unwrap();
        assert_eq!(decoded.image.to_rgba8().get_pixel(0, 0)[0], 90);

        for (color_space, value) in [(ColorSpace::Srgb, 1), (ColorSpace::AdobeRgb, 0xffff)] {
            for name in ["export.jpg", "export.png"] {
                let path = dir.path().join(name);
                let options = EncodeOptions {
                    color_space,
                    ..with_quality(90)
                };
                encode_image(&decoded.image, &decoded.metadata, &path, options).unwrap();
                let export = crate::decode_image(&path).unwrap();
                assert_eq!(export.image.dimensions(), (10, 20), "{name}");
                assert_eq!(export.metadata.exif(), Some(exif(1, value)), "{name}");
            }
        }
    }

    #[test]
    fn test_colors_survive_every_color_space_that_contains_them() {
        let dir = tempfile::tempdir().unwrap();
        let original = dir.path().join("original.png");
        // Very saturated, outside of sRGB.
        let profile = icc_data(ColorSpace::AdobeRgb).unwrap();
        write_sample(&original, [40, 230, 60, 255], profile);
        let image = crate::decode_image(&original).unwrap().image;
        let expected = image.get(0, 0);

        for (color_space, is_kept) in [
            (ColorSpace::Srgb, false),
            (ColorSpace::AdobeRgb, true),
            (ColorSpace::ProPhotoRgb, true),
        ] {
            let path = dir.path().join("export.png");
            let options = EncodeOptions {
                color_space,
                jpeg_quality: 90,
                bit_depth: BitDepth::Sixteen,
            };
            encode_image(&image, &Metadata::default(), &path, options).unwrap();
            let actual = crate::decode_image(&path).unwrap().image.get(0, 0);
            let is_same = (0..3).all(|i| (actual[i] - expected[i]).abs() < 2e-3);
            assert_eq!(
                is_same, is_kept,
                "{color_space:?}: {actual:?}, {expected:?}"
            );
        }
    }

    #[test]
    fn test_tiff() {
        use tiff::decoder::{Decoder, DecodingResult};
        use tiff::tags::Tag;

        let dir = tempfile::tempdir().unwrap();
        let original = dir.path().join("original.png");
        write_sample(&original, [200, 100, 50, 255], b"damaged".to_vec());
        let decoded = crate::decode_image(&original).unwrap();
        let path = dir.path().join("export.tif");
        let options = EncodeOptions {
            color_space: ColorSpace::ProPhotoRgb,
            jpeg_quality: 90,
            bit_depth: BitDepth::Sixteen,
        };
        encode_image(&decoded.image, &decoded.metadata, &path, options).unwrap();

        let mut file = Decoder::new(File::open(&path).unwrap()).unwrap();
        assert_eq!(file.dimensions().unwrap(), (10, 20));
        assert_eq!(file.colortype().unwrap(), tiff::ColorType::RGB(16));
        let profile = file.get_tag_u8_vec(Tag::IccProfile).unwrap();
        assert_eq!(profile, icc_data(ColorSpace::ProPhotoRgb).unwrap());
        let expected = decoded
            .image
            .encode_16(&Encoder::of(ColorSpace::ProPhotoRgb));
        let DecodingResult::U16(pixels) = file.read_image().unwrap() else {
            panic!("not 16 bits");
        };
        assert_eq!(pixels.len(), 10 * 20 * 3);
        assert_eq!(pixels[..3], expected.get_pixel(0, 0).0[..3]);

        let mut reader = std::io::BufReader::new(File::open(&path).unwrap());
        let exif = exif::Reader::new()
            .read_from_container(&mut reader)
            .unwrap();
        let value = |tag| {
            let field = exif.get_field(tag, exif::In::PRIMARY).unwrap();
            field.value.display_as(tag).to_string()
        };
        assert_eq!(value(exif::Tag::Make), "\"Cam\"");
        assert_eq!(value(exif::Tag::PhotographicSensitivity), "200");
        assert_eq!(value(exif::Tag::ColorSpace), "uncalibrated");

        // Everything is still there after opening the TIFF file.
        let reopened = crate::decode_image(&path).unwrap().metadata;
        assert_eq!(reopened.shot(), decoded.metadata.shot());
        assert_eq!(reopened.shot().camera_maker.as_deref(), Some("Cam"));
        let has = |tag| reopened.fields().iter().any(|field| field.tag == tag);
        assert!(has(exif::Tag::PhotographicSensitivity));
        assert!(!has(exif::Tag::StripOffsets) && !has(exif::Tag::ImageWidth));

        // Transparent photos keep their alpha channel.
        let transparent = RgbaImage::from_pixel(2, 2, Rgba([10, 20, 30, 128]));
        let options = with_quality(90);
        encode_image(&transparent.into(), &Metadata::default(), &path, options).unwrap();
        let mut file = Decoder::new(File::open(&path).unwrap()).unwrap();
        assert_eq!(file.colortype().unwrap(), tiff::ColorType::RGBA(8));
        let DecodingResult::U8(pixels) = file.read_image().unwrap() else {
            panic!("not 8 bits");
        };
        assert_eq!(pixels[..4], [10, 20, 30, 128]);
    }
}
