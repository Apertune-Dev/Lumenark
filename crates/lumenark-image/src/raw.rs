//! Decoding of RAW files from cameras (ADR-016 and ADR-018).

use std::io::Cursor;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;
use std::sync::Arc;

use flashraw::{
    DecodeOptions, Demosaic, FlashRaw, Orientation, OutputFormat, RawFormat, RawFrame, SensorLayout,
};
use half::f16;
use half::slice::{HalfBitsSliceExt, HalfFloatSliceExt};
use image::{ImageDecoder, ImageReader, RgbaImage};
use lumenark_core::FocusInfo;

use crate::camera_profile::CameraResponse;
use crate::color::Rgb;
use crate::decode::{DecodedImage, PhotoInfo, size_and_focus, to_text};
use crate::error::ImageError;
use crate::highlights::CameraColors;
use crate::hot_pixels::HotPixels;
use crate::lens::{Shot, embedded_profile};
use crate::linear_image::LinearImage;
use crate::look::Look;
use crate::metadata::{ExifInfo, Metadata, complete_exif, replace_size};
use crate::parallel::{both, for_each_part};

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
        // The camera may have corrected its preview already.
        let mut is_preview = false;
        let (image, look) = match develop(raw, is_reduced) {
            // Cameras add new ways of compression. Interactive decoding can use the preview.
            Err(flashraw::Error::UnsupportedCompression { .. }) if allow_preview => {
                is_preview = true;
                (decode_preview(raw)?, None)
            }
            result => result.map_err(|e| e.to_string())?,
        };
        let (exif, _, focus) = read_camera_data(raw);
        let metadata = Metadata::new(
            exif,
            crate::metadata::Orientation::new(exif_number(raw.metadata().orientation)),
        )
        .with_focus(focus);
        let profile = embedded_profile(raw, &metadata.shot()).filter(|_| !is_preview);
        Ok(DecodedImage {
            image,
            look,
            metadata: metadata.with_lens_profile(profile),
            gain_map: None,
        })
    })
}

/// A developed RAW photo with what is needed to go back to the light on the sensor.
pub(crate) struct SensorPhoto {
    /// As from [`decode_raw`].
    pub image: LinearImage,
    pub camera: CameraResponse,
    /// By how many stops the image is brighter than the sensor measured.
    pub exposure: f32,
    pub metadata: Metadata,
}

/// Develop a RAW file for merging it with others. Fails if only a preview can be decoded, or if the sensor does not see
/// red, green, and blue.
pub(crate) fn decode_for_merging(path: &Path) -> Result<SensorPhoto, ImageError> {
    with_file(path, |raw| {
        let unknown = "The colors of this camera are not known";
        let (image, look) = develop(raw, false).map_err(|e| e.to_string())?;
        let camera = CameraResponse::new(raw.frame_info(), None)
            .filter(|camera| camera.from_xyz.is_some())
            .ok_or(unknown)?;
        look.ok_or(unknown)?;
        let exposure = raw.tone_exposure() as f32;
        let metadata = Metadata::new(
            camera_exif(raw),
            crate::metadata::Orientation::new(exif_number(raw.metadata().orientation)),
        );
        Ok(SensorPhoto {
            image,
            camera,
            exposure,
            metadata,
        })
    })
}

/// Which camera profiles a RAW photo can use, apart from those that always work.
#[derive(Debug, Clone, PartialEq)]
pub struct ProfileSupport {
    pub shot: Shot,
    /// Whether imported profiles for its camera work.
    pub can_use_files: bool,
    /// Whether the photo contains a profile.
    pub has_embedded: bool,
}

/// Find out which profiles a RAW photo can use, without developing it.
pub fn raw_profile_support(path: &Path) -> Result<ProfileSupport, ImageError> {
    with_file(path, |raw| {
        let camera = CameraResponse::new(raw.frame_info(), raw.embedded_camera_profile());
        let exif = camera_exif(raw);
        let orientation =
            crate::metadata::Orientation::new(exif_number(raw.metadata().orientation));
        Ok(ProfileSupport {
            shot: Metadata::new(exif, orientation).shot(),
            can_use_files: camera.is_some(),
            has_embedded: camera.is_some_and(|camera| camera.has_embedded()),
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
    // Half the size takes the colors from blocks of 2 x 2 pixels. Those of X-Trans sensors do not all have red and blue,
    // and the decoder then uses black for them, so the photo would be too green.
    let has_small_blocks = raw
        .frame_info()
        .cfa
        .is_none_or(|pattern| (pattern.width(), pattern.height()) == (2, 2));
    if is_reduced {
        options.demosaic = if has_small_blocks {
            Demosaic::HalfSize
        } else {
            Demosaic::Bilinear
        };
    }
    let halve = |(image, look): (LinearImage, Option<Look>)| {
        if !is_reduced || has_small_blocks {
            return (image, look);
        }
        let (width, height) = image.dimensions();
        (
            image.reduced_to((width / 2).max(1), (height / 2).max(1)),
            look,
        )
    };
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

    let Some(colors) = colors else {
        // Half the size is only for small pictures, where nobody sees single pixels.
        let frame = if is_reduced {
            raw.decode(options)?
        } else {
            let (hot_pixels, frame) = both(|| HotPixels::find(raw), || raw.decode(options));
            let mut frame = frame?;
            hot_pixels?.repair(&mut frame);
            frame
        };
        return Ok(halve(finish(raw, &frame, None, |color, _| color)));
    };
    if is_reduced {
        // Without interpolation, or with a simple one, the white balance makes no difference for decoding.
        let frame = raw.decode(unbalanced_options)?;
        let limits = highest_values(&frame, &colors);
        return Ok(halve(finish(raw, &frame, None, |color, _| {
            colors.balance(color, limits)
        })));
    }
    // Interpolation is better with a white balance, but cuts off highlights. Almost every photo
    // has some, so decode without it at the same time. A decoder cannot use all cores.
    let ((hot_pixels, unbalanced), frame) = both(
        || both(|| HotPixels::find(raw), || raw.decode(unbalanced_options)),
        || raw.decode(options),
    );
    let hot_pixels = hot_pixels?;
    let mut frame = frame?;
    hot_pixels.repair(&mut frame);
    if !has_highlights(&frame, &colors) {
        return Ok(finish(raw, &frame, None, |color, _| color));
    }
    let mut unbalanced = unbalanced?;
    hot_pixels.repair(&mut unbalanced);
    let limits = highest_values(&unbalanced, &colors);
    Ok(finish(
        raw,
        &frame,
        Some(&unbalanced),
        |color, unbalanced| colors.recover(color, unbalanced, limits),
    ))
}

/// Turn a frame upright and expose it like the camera. `change` gets the color of each pixel in
/// `frame` and in `other`.
fn finish(
    raw: &FlashRaw,
    frame: &RawFrame,
    other: Option<&RawFrame>,
    change: impl Fn(Rgb, Rgb) -> Rgb + Sync,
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
    let pixels = samples(frame);
    let other = other.map(samples);
    let stride = width as isize;
    image.for_each_row(|y, row, buffers: &mut [Vec<f32>; 3]| {
        // Where the row starts in the frame, and how far away the next pixel is.
        let (column, line, step) = match orientation {
            Orientation::Normal => (0, y, 1),
            Orientation::FlipH => (width - 1, y, -1),
            Orientation::Rotate180 => (width - 1, height - 1 - y, -1),
            Orientation::FlipV => (0, height - 1 - y, 1),
            Orientation::Transpose => (y, 0, stride),
            Orientation::Rotate90 => (y, height - 1, -stride),
            Orientation::Transverse => (width - 1 - y, height - 1, -stride),
            Orientation::Rotate270 => (width - 1 - y, 0, stride),
        };
        let line = Line {
            start: line as usize * width as usize + column as usize,
            step,
            length: row.len(),
        };
        let [colors, other_colors, result] = buffers;
        line.read(pixels, colors);
        match other {
            Some(other) => line.read(other, other_colors),
            None => other_colors.resize(colors.len(), 0.0),
        }
        result.resize(row.len() * 4, 1.0);
        let (colors, _) = colors.as_chunks::<3>();
        let (other_colors, _) = other_colors.as_chunks::<3>();
        let (results, _) = result.as_chunks_mut::<4>();
        for ((color, other), result) in colors.iter().zip(other_colors).zip(results) {
            let [r, g, b] = change(*color, *other).map(|light| light * exposure);
            *result = [r, g, b, 1.0];
        }
        row.as_flattened_mut().convert_from_f32_slice(result);
    });
    (image, look)
}

/// Pixels of a frame that are next to each other in the upright photo.
struct Line {
    /// Index of the first pixel.
    start: usize,
    /// How far away the next one is.
    step: isize,
    length: usize,
}

impl Line {
    /// Replace the content of `colors`. Many numbers together are converted much faster.
    fn read(&self, samples: &[f16], colors: &mut Vec<f32>) {
        colors.resize(self.length * 3, 0.0);
        if self.step == 1 {
            let samples = &samples[self.start * 3..][..colors.len()];
            return samples.convert_to_f32_slice(colors);
        }
        let (pixels, _) = samples.as_chunks::<3>();
        let (colors, _) = colors.as_chunks_mut::<3>();
        for (index, color) in (0..).zip(colors) {
            let pixel = pixels[self.start.wrapping_add_signed(index * self.step)];
            *color = pixel.map(f16::to_f32);
        }
    }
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

fn samples(frame: &RawFrame) -> &[f16] {
    let samples = frame.data.as_f16_bits().unwrap_or_default();
    debug_assert_eq!(
        samples.len(),
        frame.width as usize * frame.height as usize * 3
    );
    samples.reinterpret_cast()
}

/// Split a frame into one part per CPU core, and combine the colors of each.
fn combine_colors<T: Copy + Send + Sync>(
    frame: &RawFrame,
    start: T,
    combine: impl Fn(T, Rgb) -> T + Sync,
) -> Vec<T> {
    // Many numbers together are converted much faster.
    const BLOCK: usize = 512;

    let (pixels, _) = samples(frame).as_chunks::<3>();
    for_each_part(pixels, |part| {
        let mut colors = [[0.0; 3]; BLOCK];
        part.chunks(BLOCK).fold(start, |value, pixels| {
            let colors = &mut colors[..pixels.len()];
            let samples = pixels.as_flattened();
            samples.convert_to_f32_slice(colors.as_flattened_mut());
            colors.iter().copied().fold(value, &combine)
        })
    })
}

fn has_highlights(frame: &RawFrame, colors: &CameraColors) -> bool {
    let parts = combine_colors(frame, false, |has_highlights, color| {
        has_highlights || colors.is_nearly_white(color)
    });
    parts.contains(&true)
}

/// The highest value of each channel of the camera. Some channels never reach the limit
/// that the file states.
fn highest_values(frame: &RawFrame, colors: &CameraColors) -> Rgb {
    let higher = |a: Rgb, b: Rgb| std::array::from_fn(|i| a[i].max(b[i]));
    let parts = combine_colors(frame, [0.0; 3], |highest, color| {
        higher(highest, colors.camera_color(color))
    });
    // Interpolation can exceed the limit.
    parts
        .into_iter()
        .fold([0.0; 3], higher)
        .map(|value| value.min(1.0))
}

/// What the camera wrote about the photo.
fn camera_exif(raw: &FlashRaw) -> Option<Vec<u8>> {
    read_camera_data(raw).0
}

/// What the camera wrote about the photo, the size of the upright photo, and where the camera focused.
fn read_camera_data(raw: &FlashRaw) -> (Option<Vec<u8>>, (u32, u32), FocusInfo) {
    let metadata = raw.metadata();
    let orientation = crate::metadata::Orientation::new(exif_number(metadata.orientation));
    let mut exif = raw.exif_bytes().map(<[u8]>::to_vec);
    let mut in_preview = None;
    let is_panasonic = raw.format() == RawFormat::Rw2;
    if is_panasonic {
        // Panasonic stores the lens, where the camera focused, and sometimes the ISO value only in the preview.
        let preview = raw.preview().and_then(|preview| {
            let bytes = raw.preview_bytes(preview).ok()?;
            let reader = ImageReader::new(Cursor::new(bytes)).with_guessed_format();
            let mut decoder = reader.ok()?.into_decoder().ok()?;
            decoder.exif_metadata().ok().flatten()
        });
        exif = complete_exif(exif, preview.clone());
        in_preview = preview;
    }
    // Needs the size that the camera stored, because a preview can have another shape.
    let (width, height) = (metadata.width, metadata.height);
    let (size, mut focus) = size_and_focus((width, height), orientation, exif.as_deref());
    if focus.areas.is_empty() && in_preview.is_some() {
        focus = size_and_focus((width, height), orientation, in_preview.as_deref()).1;
    }
    if is_panasonic && let Some(exif) = &mut exif {
        replace_size(exif, [width, height]);
    }
    (exif, size, focus)
}

pub(crate) fn raw_info(path: &Path) -> Result<PhotoInfo, ImageError> {
    with_file(path, |raw| {
        let (exif, size, focus) = read_camera_data(raw);
        let orientation =
            crate::metadata::Orientation::new(exif_number(raw.metadata().orientation));
        let shot = Metadata::new(exif.clone(), orientation).shot();
        let lens_profile = embedded_profile(raw, &shot);
        Ok(PhotoInfo {
            size,
            exif: exif.map(ExifInfo::read).unwrap_or_default(),
            shot,
            focus,
            xmp: raw.xmp_bytes().map(<[u8]>::to_vec).and_then(to_text),
            // Some cameras also store finished colors in small RAW files, but not less noise.
            is_processed: raw.metadata().dng.is_some()
                && raw.frame_info().layout == SensorLayout::Linear,
            lens_profile,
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
    use crate::OutputColor;
    use crate::decode::{decode_image, decode_image_strict, decode_reduced, photo_info};
    use crate::encode::{BitDepth, EncodeOptions, encode_image};
    use crate::renderer::Renderer;
    use crate::test_support::{graph, sample_dng, sample_dng_with_balance, sample_x_trans_dng};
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
    fn test_small_x_trans_photos_have_the_same_colors() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("photo.dng");
        std::fs::write(&path, sample_x_trans_dng(96, 72, [9000, 12000, 15000])).unwrap();

        let full = decode_image(&path).unwrap();
        let small = decode_reduced(&path).unwrap();
        assert_eq!(small.image.dimensions(), (48, 36));
        let expected = full.image.get(48, 36);
        for (x, y) in (4..44).flat_map(|x| (4..32).map(move |y| (x, y))) {
            let color = small.image.get(x, y);
            let is_same = color
                .iter()
                .zip(expected)
                .all(|(a, b)| (a - b).abs() < 0.01);
            assert!(is_same, "{color:?} instead of {expected:?} at {x}, {y}");
        }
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
            color: OutputColor::Standard(ColorSpace::Srgb),
            bit_depth: BitDepth::Eight,
            is_lossless: false,
            is_hdr: false,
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
    fn test_all_orientations_show_the_same_pixels() {
        const WIDTH: u32 = 24;
        const HEIGHT: u32 = 16;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.dng");
        // Every pixel is different, and some are cut off.
        let decode = |orientation: u32| {
            let mut file = sample_dng_with_balance(WIDTH, HEIGHT, orientation, RED, [2, 1, 2]);
            let pixels = file.len() - (WIDTH * HEIGHT * 2) as usize;
            let (values, _) = file[pixels..].as_chunks_mut::<2>();
            for (index, value) in (1_u16..).zip(values) {
                *value = index.saturating_mul(200).to_le_bytes();
            }
            std::fs::write(&path, file).unwrap();
            decode_image(&path).unwrap().image
        };
        let stored = decode(1);
        assert_ne!(stored.get(3, 3), stored.get(4, 3));
        let [right, bottom] = [WIDTH - 1, HEIGHT - 1];
        let position = |orientation, x, y| match orientation {
            2 => (right - x, y),
            3 => (right - x, bottom - y),
            4 => (x, bottom - y),
            5 => (y, x),
            6 => (y, bottom - x),
            7 => (right - y, bottom - x),
            _ => (right - y, x),
        };
        for orientation in 2..=8 {
            let upright = decode(orientation);
            let is_turned = orientation >= 5;
            assert_eq!(upright.width() == HEIGHT, is_turned);
            for y in 0..upright.height() {
                for x in 0..upright.width() {
                    let (column, line) = position(orientation, x, y);
                    let expected = stored.get(column, line);
                    assert_eq!(upright.get(x, y), expected, "{orientation}: {x}, {y}");
                }
            }
        }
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

    /// Apple ProRAW: finished colors for each pixel, compressed with JPEG XL. Red on the left, and
    /// blue at the bottom, before turning it to the right.
    #[test]
    fn test_linear_photos_with_jpeg_xl() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.dng");
        std::fs::write(&path, include_bytes!("test_files/linear_jpeg_xl.dng")).unwrap();
        let info = photo_info(&path).unwrap();
        assert_eq!(info.size, (48, 64));
        assert!(info.is_processed);
        let decoded = decode_image_strict(&path, &CameraProfile::Standard).unwrap();
        assert_eq!(decoded.image.dimensions(), (48, 64));
        for (x, y, expected) in [(40, 5, [40000, 12000, 4000]), (5, 50, [6000, 12000, 30000])] {
            let actual = decoded.image.get(x, y);
            for i in 0..3 {
                let expected = expected[i] as f32 / 65535.0;
                assert!((actual[i] - expected).abs() < 0.01, "{actual:?}");
            }
        }
        assert_eq!(decode_reduced(&path).unwrap().image.dimensions(), (24, 32));

        // Ordinary RAW photos are not processed.
        std::fs::write(&path, sample_dng(64, 48, 1, RED)).unwrap();
        assert!(!photo_info(&path).unwrap().is_processed);
    }
}
