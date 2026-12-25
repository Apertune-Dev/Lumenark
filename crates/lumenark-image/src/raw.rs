//! Decoding of RAW files from cameras (ADR-016 and ADR-018).

use std::io::Cursor;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;
use std::sync::Arc;

use flashraw::{DecodeOptions, Demosaic, FlashRaw, Orientation, OutputFormat, RawFrame};
use half::f16;
use image::{ImageDecoder, ImageReader, RgbaImage};
use lumenark_core::FocusInfo;

use crate::camera_profile::CameraResponse;
use crate::color::Rgb;
use crate::decode::{DecodedImage, PhotoInfo, size_and_focus, to_text};
use crate::error::ImageError;
use crate::highlights::CameraColors;
use crate::hot_pixels::HotPixels;
use crate::linear_image::LinearImage;
use crate::look::Look;
use crate::metadata::{ExifInfo, Metadata};
use crate::parallel::for_each_part;

/// Develop a RAW file with the white balance that the camera chose. The result is upright
/// and has the light of the scene, including light above white.
///
/// With `is_reduced`, it has half the width and height, which is much faster.
pub(crate) fn decode_raw(path: &Path, is_reduced: bool) -> Result<DecodedImage, ImageError> {
    decode_raw_impl(path, is_reduced, true)
}

/// Decode a full RAW without substituting an embedded preview for unsupported sensor data.
pub(crate) fn decode_raw_strict(path: &Path) -> Result<DecodedImage, ImageError> {
    decode_raw_impl(path, false, false)
}

fn decode_raw_impl(
    path: &Path,
    is_reduced: bool,
    allow_preview: bool,
) -> Result<DecodedImage, ImageError> {
    with_file(path, |raw| {
        let (image, look) = match develop(raw, is_reduced) {
            // Cameras add new ways of compression. Interactive decoding can use the preview.
            Err(flashraw::Error::UnsupportedCompression { .. }) if allow_preview => {
                (decode_preview(raw)?, None)
            }
            result => result.map_err(|e| e.to_string())?,
        };
        Ok(DecodedImage {
            image,
            look,
            metadata: Metadata::new(
                raw.exif_bytes().map(<[u8]>::to_vec),
                crate::metadata::Orientation::new(exif_number(raw.metadata().orientation)),
            )
            .with_focus(raw_size_and_focus(raw).1),
        })
    })
}

fn exif_number(orientation: Orientation) -> u8 {
    match orientation {
        Orientation::Normal => 1,
        Orientation::FlipH => 2,
        Orientation::Rotate180 => 3,
        Orientation::FlipV => 4,
        Orientation::Transpose => 5,
        Orientation::Rotate90 => 6,
        Orientation::Transverse => 7,
        Orientation::Rotate270 => 8,
    }
}

fn develop(raw: &FlashRaw, is_reduced: bool) -> flashraw::Result<(LinearImage, Option<Look>)> {
    let mut options = DecodeOptions::new(OutputFormat::LinearRgbF16);
    if is_reduced {
        options.demosaic = Demosaic::HalfSize;
    }
    let has_gain_map = raw
        .metadata()
        .dng
        .as_ref()
        .is_some_and(|dng| dng.gain_table_map.is_some());
    options.apply_gain_table_map = has_gain_map;
    // Gain maps expect balanced colors.
    let colors = CameraColors::new(raw.frame_info()).filter(|_| !has_gain_map);
    let mut unbalanced_options = options.clone();
    unbalanced_options.white_balance_multipliers = Some([1.0; 3]);

    // Half the size is only for small pictures, where nobody sees single pixels.
    let hot_pixels = (!is_reduced).then(|| HotPixels::find(raw)).transpose()?;
    let decode = |options| -> flashraw::Result<RawFrame> {
        let mut frame = raw.decode(options)?;
        if let Some(hot_pixels) = &hot_pixels {
            hot_pixels.repair(&mut frame);
        }
        Ok(frame)
    };

    let Some(colors) = colors else {
        let frame = decode(options)?;
        return Ok(finish(raw, &frame, |_, color| color));
    };
    if is_reduced {
        // Without interpolation, the white balance makes no difference for decoding.
        let frame = raw.decode(unbalanced_options)?;
        let limits = highest_values(&frame, &colors);
        return Ok(finish(raw, &frame, |_, color| {
            colors.balance(color, limits)
        }));
    }
    // Interpolation is better with a white balance, but cuts off highlights. Decoding again
    // without it takes as long as the first time, so only do it if there are any.
    let frame = decode(options)?;
    if !has_highlights(&frame, &colors) {
        return Ok(finish(raw, &frame, |_, color| color));
    }
    let unbalanced = decode(unbalanced_options)?;
    let limits = highest_values(&unbalanced, &colors);
    let (unbalanced, _) = samples(&unbalanced).as_chunks::<3>();
    Ok(finish(raw, &frame, |index, color| {
        colors.recover(color, to_color(unbalanced[index]), limits)
    }))
}

/// Turn a frame upright and expose it like the camera. `change` gets the index and color
/// of each pixel.
fn finish(
    raw: &FlashRaw,
    frame: &RawFrame,
    change: impl Fn(usize, Rgb) -> Rgb + Sync,
) -> (LinearImage, Option<Look>) {
    let hint = frame.tone_hint.as_ref();
    let exposure = hint.map_or(0.0, |hint| hint.exposure as f32).exp2();
    let look = hint
        .and_then(|hint| Look::new(&hint.curve))
        .map(|mut look| {
            let camera = CameraResponse::new(raw.frame_info(), raw.embedded_camera_profile());
            look.camera = camera.map(Arc::new);
            look
        });

    let (width, height) = (frame.width, frame.height);
    let orientation = raw.metadata().orientation;
    let mut image = if orientation.swaps_dimensions() {
        LinearImage::new(height, width)
    } else {
        LinearImage::new(width, height)
    };
    let (colors, _) = samples(frame).as_chunks::<3>();
    image.for_each_row(|y, row, _: &mut ()| {
        for (x, pixel) in (0..).zip(row) {
            let (column, line) = match orientation {
                Orientation::Normal => (x, y),
                Orientation::FlipH => (width - 1 - x, y),
                Orientation::Rotate180 => (width - 1 - x, height - 1 - y),
                Orientation::FlipV => (x, height - 1 - y),
                Orientation::Transpose => (y, x),
                Orientation::Rotate90 => (y, height - 1 - x),
                Orientation::Transverse => (width - 1 - y, height - 1 - x),
                Orientation::Rotate270 => (width - 1 - y, x),
            };
            let index = line as usize * width as usize + column as usize;
            let [r, g, b] =
                change(index, to_color(colors[index])).map(|light| f16::from_f32(light * exposure));
            *pixel = [r, g, b, f16::ONE];
        }
    });
    (image, look)
}

fn decode_preview(raw: &FlashRaw) -> Result<LinearImage, String> {
    let mut options = DecodeOptions::new(OutputFormat::Rgba8);
    options.preview_fallback = true;
    let frame = raw.decode(options).map_err(|e| e.to_string())?;
    let pixels = frame.as_u8().unwrap_or_default().to_vec();
    let image = RgbaImage::from_raw(frame.width, frame.height, pixels);
    Ok(image
        .ok_or("The decoder returned an incomplete image")?
        .into())
}

fn samples(frame: &RawFrame) -> &[u16] {
    let samples = frame.data.as_f16_bits().unwrap_or_default();
    debug_assert_eq!(
        samples.len(),
        frame.width as usize * frame.height as usize * 3
    );
    samples
}

fn to_color(pixel: [u16; 3]) -> Rgb {
    pixel.map(|bits| f16::from_bits(bits).to_f32())
}

fn has_highlights(frame: &RawFrame, colors: &CameraColors) -> bool {
    let (pixels, _) = samples(frame).as_chunks::<3>();
    let parts = for_each_part(pixels, |part| {
        part.iter()
            .any(|pixel| colors.is_nearly_white(to_color(*pixel)))
    });
    parts.contains(&true)
}

/// The highest value of each channel of the camera. Some channels never reach the limit
/// that the file states.
fn highest_values(frame: &RawFrame, colors: &CameraColors) -> Rgb {
    let higher = |a: Rgb, b: Rgb| std::array::from_fn(|i| a[i].max(b[i]));
    let (pixels, _) = samples(frame).as_chunks::<3>();
    let parts = for_each_part(pixels, |part| {
        part.iter()
            .map(|pixel| colors.camera_color(to_color(*pixel)))
            .fold([0.0; 3], higher)
    });
    // Interpolation can exceed the limit.
    parts
        .into_iter()
        .fold([0.0; 3], higher)
        .map(|value| value.min(1.0))
}

fn raw_size_and_focus(raw: &FlashRaw) -> ((u32, u32), FocusInfo) {
    let metadata = raw.metadata();
    let orientation = crate::metadata::Orientation::new(exif_number(metadata.orientation));
    let size = (metadata.width, metadata.height);
    let (upright, focus) = size_and_focus(size, orientation, raw.exif_bytes());
    if !focus.areas.is_empty() {
        return (upright, focus);
    }
    // Panasonic stores its notes only in the preview.
    let exif = raw.preview().and_then(|preview| {
        let bytes = raw.preview_bytes(preview).ok()?;
        let reader = ImageReader::new(Cursor::new(bytes)).with_guessed_format();
        let mut decoder = reader.ok()?.into_decoder().ok()?;
        decoder.exif_metadata().ok().flatten()
    });
    match exif {
        Some(exif) => size_and_focus(size, orientation, Some(&exif)),
        None => (upright, focus),
    }
}

pub(crate) fn raw_info(path: &Path) -> Result<PhotoInfo, ImageError> {
    with_file(path, |raw| {
        let (size, focus) = raw_size_and_focus(raw);
        let exif = raw.exif_bytes().map(<[u8]>::to_vec);
        Ok(PhotoInfo {
            size,
            focus,
            exif: exif.map(ExifInfo::read).unwrap_or_default(),
            xmp: raw.xmp_bytes().map(<[u8]>::to_vec).and_then(to_text),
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
    use crate::decode::{decode_image, decode_image_strict, decode_reduced, photo_info};
    use crate::encode::{BitDepth, EncodeOptions, encode_image};
    use crate::renderer::Renderer;
    use crate::test_support::{graph, sample_dng, sample_dng_with_balance};
    use lumenark_core::{CameraProfile, ColorSpace};

    use super::*;

    const RED: [u16; 4] = [40000, 4000, 4000, 4000];

    fn tiff_entry(file: &[u8], tag: u16) -> usize {
        let count = u16::from_le_bytes([file[8], file[9]]) as usize;
        (0..count)
            .map(|index| 10 + index * 12)
            .find(|offset| u16::from_le_bytes([file[*offset], file[*offset + 1]]) == tag)
            .unwrap()
    }

    /// A DNG whose sensor samples are unsupported but which has a full-size RGB preview.
    fn sample_dng_with_preview() -> Vec<u8> {
        const SHORT: u16 = 3;
        const LONG: u16 = 4;
        let (width, height) = (64, 48);
        let mut file = sample_dng(width, height, 1, RED);
        let bits = tiff_entry(&file, 258);
        file[bits + 8..bits + 10].copy_from_slice(&32u16.to_le_bytes());
        if !file.len().is_multiple_of(2) {
            file.push(0);
        }

        let preview_offset = file.len() as u32;
        let ifd_count = u16::from_le_bytes([file[8], file[9]]) as usize;
        let next = 10 + ifd_count * 12;
        file[next..next + 4].copy_from_slice(&preview_offset.to_le_bytes());

        let numbers = |values: &[u32]| {
            values
                .iter()
                .flat_map(|value| value.to_le_bytes())
                .collect::<Vec<_>>()
        };
        let count = 10u16;
        let data_start = preview_offset as usize + 2 + count as usize * 12 + 4;
        let pixel_offset = (data_start + 6) as u32;
        let pixel_bytes = width * height * 3;
        let entries: Vec<(u16, u16, u32, Vec<u8>)> = vec![
            (256, LONG, 1, numbers(&[width])),
            (257, LONG, 1, numbers(&[height])),
            (258, SHORT, 3, vec![8, 0, 8, 0, 8, 0]),
            (259, SHORT, 1, numbers(&[1])),
            (262, SHORT, 1, numbers(&[2])),
            (273, LONG, 1, numbers(&[pixel_offset])),
            (277, SHORT, 1, numbers(&[3])),
            (278, LONG, 1, numbers(&[height])),
            (279, LONG, 1, numbers(&[pixel_bytes])),
            (284, SHORT, 1, numbers(&[1])),
        ];
        let mut preview = count.to_le_bytes().to_vec();
        let mut data = Vec::new();
        for (tag, kind, count, mut value) in entries {
            preview.extend([tag.to_le_bytes(), kind.to_le_bytes()].concat());
            preview.extend(count.to_le_bytes());
            if value.len() <= 4 {
                value.resize(4, 0);
                preview.extend(value);
            } else {
                preview.extend(((data_start + data.len()) as u32).to_le_bytes());
                data.extend(value);
            }
        }
        preview.extend([0; 4]);
        debug_assert_eq!(preview_offset as usize + preview.len(), data_start);
        preview.extend(data);
        debug_assert_eq!(
            preview_offset as usize + preview.len(),
            pixel_offset as usize
        );
        preview.extend(
            (0..pixel_bytes)
                .map(|index| (index.wrapping_mul(37) % 256) as u8)
                .collect::<Vec<_>>(),
        );
        file.extend(preview);
        file
    }

    #[test]
    fn test_decode_raw() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("photo.DNG");
        std::fs::write(&path, sample_dng(64, 48, 1, RED)).unwrap();

        let decoded = decode_image(&path).unwrap();
        assert_eq!(decoded.image.dimensions(), (64, 48));
        let [r, g, b, a] = decoded.image.get(30, 20);
        assert!(r > 0.5 && r > 2.0 * g && r > 2.0 * b, "{r} {g} {b}");
        assert_eq!(a, 1.0);
        for profile in CameraProfile::BUILT_IN {
            let strict = decode_image_strict(&path, &profile).unwrap();
            assert!(strict.look.is_some(), "{profile:?}");
            assert_eq!(strict.image.dimensions(), (64, 48));
        }

        let reduced = decode_reduced(&path).unwrap();
        assert_eq!(reduced.image.dimensions(), (32, 24));

        let info = photo_info(&path).unwrap();
        assert_eq!(info.size, (64, 48));
        let time = info.exif.captured_at.unwrap().to_string();
        assert_eq!(time, "2025-03-14 19:12:05");
    }

    #[test]
    fn test_strict_raw_rejects_embedded_preview_fallback() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("preview.dng");
        std::fs::write(&path, sample_dng_with_preview()).unwrap();

        let lenient = decode_image(&path).unwrap();
        assert!(lenient.look.is_none());
        assert_eq!(lenient.image.dimensions(), (64, 48));
        for profile in [
            CameraProfile::Standard,
            CameraProfile::Neutral,
            CameraProfile::Flat,
            CameraProfile::Embedded,
            CameraProfile::Linear,
            CameraProfile::File {
                name: "Custom".to_string(),
                file: "missing".to_string(),
            },
        ] {
            assert!(
                decode_image_strict(&path, &profile).is_err(),
                "{profile:?} must not use the embedded preview"
            );
        }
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
        let options = EncodeOptions {
            jpeg_quality: 90,
            color_space: ColorSpace::Srgb,
            bit_depth: BitDepth::Eight,
        };
        encode_image(&decoded.image, &decoded.metadata, &export, options).unwrap();
        let info = photo_info(&export).unwrap();
        assert_eq!(info.size, (48, 64));
        assert!(info.exif.captured_at.is_some());
    }

    /// The color of a RAW file whose colors are balanced with 2, 1, and 4/3. Also checks
    /// that both ways of decoding agree.
    fn balanced_color(red: f32, green: f32, blue: f32) -> Rgb {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("photo.dng");
        let [red, green, blue] = [red, green, blue].map(|v| (v * 65535.0) as u16);
        let mosaic = [red, green, green, blue];
        let mut content = sample_dng_with_balance(64, 48, 1, mosaic, [6, 3, 4]);
        // One dark pixel, so that the photo is not a single color.
        let end = content.len();
        content[end - 2..].fill(0);
        std::fs::write(&path, content).unwrap();
        let full = decode_image(&path).unwrap().image.get(30, 20);
        let reduced = decode_reduced(&path).unwrap().image.get(15, 10);
        for (full, reduced) in full.iter().zip(reduced) {
            assert!((full - reduced).abs() < 0.02, "{full} and {reduced}");
        }
        [full[0], full[1], full[2]]
    }

    #[test]
    fn test_highlights_above_white_are_kept() {
        let assert_close = |actual: Rgb, expected: Rgb| {
            let is_close = (0..3).all(|i| (actual[i] - expected[i]).abs() < 0.02);
            assert!(is_close, "{actual:?} instead of {expected:?}");
        };
        assert_close(balanced_color(0.2, 0.4, 0.3), [0.4; 3]);
        assert_close(balanced_color(0.8, 0.9, 0.7), [1.6, 0.9, 0.93]);
        // Green is at its limit, so this would be pink.
        assert_close(balanced_color(0.8, 1.0, 1.0), [1.6, 1.46, 1.33]);
        assert_close(balanced_color(1.0, 1.0, 1.0), [2.0; 3]);
    }

    #[test]
    fn test_lower_exposure_shows_details_in_highlights() {
        let render = |light: f32, exposure: f32| {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().join("photo.dng");
            let red = (light * 65535.0) as u16;
            let mosaic = [red, 60000, 60000, 60000];
            let content = sample_dng_with_balance(64, 48, 1, mosaic, [2, 1, 1]);
            std::fs::write(&path, content).unwrap();
            let decoded = decode_image(&path).unwrap();
            let renderer = Renderer::cpu();
            let photo = renderer.prepare(decoded.image, decoded.look);
            let mut graph = graph(vec![]);
            graph.base.light.exposure = exposure;
            let image = renderer.render_full(&photo, &graph).unwrap();
            image.to_rgba8().get_pixel(30, 20)[0]
        };
        assert_eq!(render(0.6, 0.0).abs_diff(render(0.9, 0.0)), 0);
        assert!(render(0.6, -2.0) + 20 < render(0.9, -2.0));
    }

    /// Without edits, photos look like the decoder shows them.
    #[test]
    fn test_look_matches_the_decoder() {
        let mosaic = [20000, 12000, 12000, 5000];
        let content = sample_dng(64, 48, 1, mosaic);
        let raw = FlashRaw::open(content.clone()).unwrap();
        let frame = raw.decode(DecodeOptions::new(OutputFormat::Rgba8)).unwrap();
        let expected = &frame.as_u8().unwrap()[..3];

        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("photo.dng");
        std::fs::write(&path, content).unwrap();
        let decoded = decode_image(&path).unwrap();
        let renderer = Renderer::cpu();
        let photo = renderer.prepare(decoded.image, decoded.look);
        let image = renderer.render_full(&photo, &graph(vec![])).unwrap();
        let actual = image.to_rgba8().get_pixel(0, 0).0;
        for (actual, expected) in actual.iter().zip(expected) {
            assert!(actual.abs_diff(*expected) <= 1, "{actual} and {expected}");
        }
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
            assert!(info.exif.captured_at.is_some(), "{}", path.display());
            assert!(decoded.metadata.jpeg_exif().is_some(), "{}", path.display());
        }
    }
}
