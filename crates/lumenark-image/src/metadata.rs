//! Metadata that is copied from a photo to its exports.

use std::fs::File;
use std::io::{BufReader, Read, Seek};
use std::path::Path;

use chrono::{NaiveDate, NaiveDateTime};
use image::ImageDecoder;
use image::metadata::Orientation as FileOrientation;
use lumenark_core::ColorSpace;

use crate::lens::Shot;

/// The largest EXIF block that fits into a JPEG segment with its headers.
const MAX_JPEG_EXIF: usize = 65535 - 2 - 6;

/// Metadata of a photo that belongs into exported copies as well.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Metadata {
    /// Camera, lens, date, position, and more. Describes an upright photo
    /// without a preview image.
    exif: Option<Vec<u8>>,
    orientation: Orientation,
}

/// How the camera was held, as the number that EXIF data uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Orientation(u8);

impl Default for Orientation {
    fn default() -> Self {
        Self::UPRIGHT
    }
}

impl Orientation {
    const UPRIGHT: Self = Self(1);

    pub(crate) fn new(exif: u8) -> Self {
        if (1..=8).contains(&exif) {
            Self(exif)
        } else {
            Self::UPRIGHT
        }
    }

    /// Whether width and height of the sensor are those of the photo.
    pub fn keeps_sides(self) -> bool {
        self.0 < 5
    }

    /// Where a position in the upright photo is on the sensor. Both are fractions of the size.
    pub fn to_sensor(self, [x, y]: [f32; 2]) -> [f32; 2] {
        match self.0 {
            2 => [1.0 - x, y],
            3 => [1.0 - x, 1.0 - y],
            4 => [x, 1.0 - y],
            5 => [y, x],
            6 => [y, 1.0 - x],
            7 => [1.0 - y, 1.0 - x],
            8 => [1.0 - y, x],
            _ => [x, y],
        }
    }

    /// The reverse of [`to_sensor`](Self::to_sensor).
    pub fn from_sensor(self, position: [f32; 2]) -> [f32; 2] {
        // All others are their own reverse.
        let reverse = match self.0 {
            6 => 8,
            8 => 6,
            other => other,
        };
        Self(reverse).to_sensor(position)
    }
}

impl Metadata {
    /// Metadata of a file. The parts that describe its pixels are left out.
    pub(crate) fn new(exif: Option<Vec<u8>>, orientation: Orientation) -> Self {
        Self {
            exif: exif.map(without_pixel_data),
            orientation,
        }
    }

    /// How the camera was held.
    pub fn orientation(&self) -> Orientation {
        self.orientation
    }

    /// EXIF data for a JPEG file. If it does not fit into one, the internal data of the
    /// camera manufacturer is left out. `None` if it is still too large.
    pub(crate) fn jpeg_exif(&self) -> Option<Vec<u8>> {
        let exif = self.exif.as_ref()?;
        if exif.len() <= MAX_JPEG_EXIF {
            return Some(exif.clone());
        }
        without_maker_note(exif).filter(|exif| exif.len() <= MAX_JPEG_EXIF)
    }

    pub(crate) fn exif(&self) -> Option<Vec<u8>> {
        self.exif.clone()
    }

    /// State whether the colors are sRGB. Anything else is only described by a profile.
    pub(crate) fn with_color_space(&self, color_space: ColorSpace) -> Self {
        let mut result = self.clone();
        if let Some(exif) = &mut result.exif {
            let value = if color_space == ColorSpace::Srgb {
                1
            } else {
                u16::MAX
            };
            // The value is missing in many files, and optional.
            let _ = replace_color_space(exif, value);
        }
        result
    }

    /// The camera and the lens.
    pub fn shot(&self) -> Shot {
        let fields = self.fields();
        let find = |tag| fields.iter().find(|field| field.tag == tag);
        let text = |tag| {
            let exif::Value::Ascii(texts) = &find(tag)?.value else {
                return None;
            };
            let text = String::from_utf8_lossy(texts.first()?);
            let text = text.trim_matches(|c: char| c.is_whitespace() || c == '\0');
            // Cameras write dashes for a lens they do not know.
            let is_name = text.contains(|c: char| c.is_alphanumeric());
            is_name.then(|| text.to_string())
        };
        // Zero stands for an unknown value.
        let number = |tag| {
            let value = match &find(tag)?.value {
                exif::Value::Rational(values) => values.first()?.to_f32(),
                value => value.get_uint(0)? as f32,
            };
            (value.is_finite() && value > 0.0).then_some(value)
        };
        let focal_length = number(exif::Tag::FocalLength);
        let equivalent = number(exif::Tag::FocalLengthIn35mmFilm);
        Shot {
            camera_maker: text(exif::Tag::Make),
            camera: text(exif::Tag::Model),
            lens: text(exif::Tag::LensModel).or_else(|| self.maker_note_lens()),
            focal_length,
            aperture: number(exif::Tag::FNumber),
            iso: number(exif::Tag::PhotographicSensitivity),
            shutter_speed: number(exif::Tag::ExposureTime),
            crop_factor: equivalent.zip(focal_length).map(|(e, focal)| e / focal),
        }
    }

    /// The lens in the internal data of Canon and Nikon, whose older cameras store it only
    /// there. `None` if there is none, or if it is damaged.
    fn maker_note_lens(&self) -> Option<String> {
        const CANON_LENS: u16 = 0x95;
        const NIKON_LENS: u16 = 0x84;
        const NIKON_HEADER: usize = 10;

        let exif = self.exif.as_ref()?;
        let details = number(exif, entry(exif, number(exif, 4, 4)?, 0x8769)? + 8, 4)?;
        let note = entry(exif, details, exif::Tag::MakerNote.number())?;
        let start = number(exif, note + 8, 4)?;
        if exif.get(start..)?.starts_with(b"Nikon\0") {
            // Contains a complete block of its own. The lens has four fractions: shortest
            // and longest focal length, and the aperture at both.
            let block = exif.get(start + NIKON_HEADER..)?;
            let lens = entry(block, number(block, 4, 4)?, NIKON_LENS)?;
            let values = number(block, lens + 8, 4)?;
            let value = |index: usize| {
                let above = number(block, values + index * 8, 4)? as f32;
                let below = number(block, values + index * 8 + 4, 4)? as f32;
                let value = above / below;
                (value.is_finite() && value > 0.0).then_some(value)
            };
            let [short, long, first, second] = [value(0)?, value(1)?, value(2)?, value(3)?];
            let range = |from: f32, to: f32| {
                if from == to {
                    from.to_string()
                } else {
                    format!("{from}-{to}")
                }
            };
            let (focal, aperture) = (range(short, long), range(first, second));
            return Some(format!("{focal} mm f/{aperture}"));
        }
        let lens = entry(exif, start, CANON_LENS)?;
        let length = number(exif, lens + 4, 4)?;
        let text = number(exif, lens + 8, 4)?;
        let text = exif.get(text..text.checked_add(length)?)?;
        let text = String::from_utf8_lossy(text.split(|byte| *byte == 0).next()?);
        let text = text.trim();
        // Other manufacturers can use the same number for something else.
        text.contains("mm").then(|| text.to_string())
    }

    /// EXIF data as separate values. Empty if there is none, or if it is damaged.
    pub(crate) fn fields(&self) -> Vec<exif::Field> {
        self.exif
            .as_ref()
            .and_then(|exif| exif::Reader::new().read_raw(exif.clone()).ok())
            .map(|exif| exif.fields().cloned().collect())
            .unwrap_or_default()
    }
}

/// Read EXIF data of the file at `path`, which `decoder` has opened. Damaged data counts as
/// missing, because it must not prevent opening the photo.
pub(crate) fn read_exif(decoder: &mut impl ImageDecoder, path: &Path) -> Option<Vec<u8>> {
    let exif = decoder.exif_metadata().ok().flatten();
    exif.or_else(|| tiff_exif(path))
}

/// EXIF data of a TIFF file, which the decoder does not return. `None` for other files.
///
/// It is spread over the file, so it is written again. This would damage the maker note.
fn tiff_exif(path: &Path) -> Option<Vec<u8>> {
    const DESCRIPTIONS: [exif::Tag; 7] = [
        exif::Tag::ImageDescription,
        exif::Tag::Make,
        exif::Tag::Model,
        exif::Tag::Software,
        exif::Tag::DateTime,
        exif::Tag::Artist,
        exif::Tag::Copyright,
    ];

    let mut file = File::open(path).ok()?;
    let mut start = [0; 4];
    file.read_exact(&mut start).ok()?;
    if !matches!(&start, b"II\x2a\0" | b"MM\0\x2a") {
        return None;
    }
    file.rewind().ok()?;
    let mut file = BufReader::new(file);
    let exif = exif::Reader::new().read_from_container(&mut file).ok()?;
    rewrite(&exif, |tag| match tag.context() {
        // The other fields describe how the pixels are stored.
        exif::Context::Tiff => DESCRIPTIONS.contains(&tag),
        exif::Context::Exif => tag != exif::Tag::MakerNote,
        context => context == exif::Context::Gps,
    })
}

/// Remove what describes the stored pixels instead of the upright photo.
fn without_pixel_data(mut exif: Vec<u8>) -> Vec<u8> {
    let _ = FileOrientation::remove_from_exif_chunk(&mut exif);
    // It shows the photo without edits.
    remove_thumbnail(&mut exif);
    exif
}

/// Write EXIF data again without the maker note, which can be larger than all the rest.
fn without_maker_note(exif: &[u8]) -> Option<Vec<u8>> {
    let exif = exif::Reader::new().read_raw(exif.to_vec()).ok()?;
    rewrite(&exif, |tag| tag != exif::Tag::MakerNote)
}

/// Write the fields of the main image again that `is_kept` selects.
fn rewrite(exif: &exif::Exif, is_kept: impl Fn(exif::Tag) -> bool) -> Option<Vec<u8>> {
    let mut writer = exif::experimental::Writer::new();
    for field in exif.fields() {
        if is_kept(field.tag) && field.ifd_num == exif::In::PRIMARY {
            writer.push_field(field);
        }
    }
    let mut content = std::io::Cursor::new(Vec::new());
    writer.write(&mut content, exif.little_endian()).ok()?;
    Some(content.into_inner())
}

/// When a photo was taken, according to its EXIF data. `None` if this is missing or
/// not a real date, as with a camera whose clock was never set.
pub(crate) fn capture_time(exif: Vec<u8>) -> Option<NaiveDateTime> {
    let exif = exif::Reader::new().read_raw(exif).ok()?;
    let read =
        |tag| {
            let field = exif.get_field(tag, exif::In::PRIMARY)?;
            let exif::Value::Ascii(texts) = &field.value else {
                return None;
            };
            let time = exif::DateTime::from_ascii(texts.first()?).ok()?;
            NaiveDate::from_ymd_opt(time.year.into(), time.month.into(), time.day.into())?
                .and_hms_opt(time.hour.into(), time.minute.into(), time.second.into())
        };
    read(exif::Tag::DateTimeOriginal).or_else(|| read(exif::Tag::DateTime))
}

/// Read a number that is stored in the byte order of `exif`.
fn number(exif: &[u8], start: usize, length: usize) -> Option<usize> {
    let bytes = exif.get(start..start.checked_add(length)?)?;
    let value = |sum: usize, byte: &u8| (sum << 8) | usize::from(*byte);
    Some(if exif.starts_with(b"II") {
        bytes.iter().rev().fold(0, value)
    } else {
        bytes.iter().fold(0, value)
    })
}

/// Unlink the second directory, which describes the preview image. Its data stays,
/// since moving the rest would break references inside of it.
///
/// Returns `None` if the data is damaged.
fn remove_thumbnail(exif: &mut [u8]) -> Option<()> {
    let directory = number(exif, 4, 4)?;
    let entries = number(exif, directory, 2)?;
    let next_directory = directory + 2 + entries * 12;
    exif.get_mut(next_directory..next_directory + 4)?.fill(0);
    Some(())
}

/// Position of the entry with a tag in a directory.
fn entry(exif: &[u8], directory: usize, tag: u16) -> Option<usize> {
    let entries = number(exif, directory, 2)?;
    (0..entries)
        .map(|index| directory + 2 + index * 12)
        .find(|entry| number(exif, *entry, 2) == Some(tag.into()))
}

/// Replace the value that tells whether the colors are sRGB. `None` if there is none.
fn replace_color_space(exif: &mut [u8], value: u16) -> Option<()> {
    let value_of = |exif: &[u8], directory, tag| Some(entry(exif, directory, tag)? + 8);
    let pointer = value_of(exif, number(exif, 4, 4)?, 0x8769)?;
    let position = value_of(
        exif,
        number(exif, pointer, 4)?,
        exif::Tag::ColorSpace.number(),
    )?;
    let bytes = if exif.starts_with(b"II") {
        value.to_le_bytes()
    } else {
        value.to_be_bytes()
    };
    exif.get_mut(position..position + 2)?
        .copy_from_slice(&bytes);
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;

    impl Metadata {
        fn with_exif(exif: Option<Vec<u8>>) -> Self {
            Self {
                exif,
                ..Self::default()
            }
        }
    }

    #[test]
    fn test_orientations_can_be_reversed() {
        for number in 0..10 {
            let orientation = Orientation::new(number);
            let position = [0.125, 0.25];
            let sensor = orientation.to_sensor(position);
            assert_eq!(orientation.from_sensor(sensor), position, "{number}");
        }
        // Held upright, the top left of the photo was at the bottom left of the sensor.
        assert_eq!(Orientation::new(6).to_sensor([0.0, 0.0]), [0.0, 1.0]);
    }

    #[test]
    fn test_remove_thumbnail() {
        let directory = [
            0, 1, // One entry of 12 bytes
            1, 18, 0, 3, 0, 0, 0, 1, 0, 6, 0, 0, //
            0, 0, 0, 99, // Next directory
            7,  // Other data
        ];
        let mut exif = b"MM\0\x2a\0\0\0\x08".to_vec();
        exif.extend(directory);
        let mut expected = exif.clone();
        expected[25] = 0;
        remove_thumbnail(&mut exif).unwrap();
        assert_eq!(exif, expected);
    }

    /// A block with a directory that has one entry, followed by other data.
    fn block(tag: u16, count: u32, value: u32, rest: &[u8]) -> Vec<u8> {
        let mut block = b"MM\0\x2a\0\0\0\x08\0\x01".to_vec();
        block.extend(tag.to_be_bytes());
        block.extend([0, 7]);
        block.extend(count.to_be_bytes());
        block.extend(value.to_be_bytes());
        block.extend([0; 4]);
        block.extend(rest);
        block
    }

    #[test]
    fn test_lens_in_maker_note() {
        let lens_of = |note: &[u8]| {
            // The details follow the first directory, and the note follows them.
            let details = block(exif::Tag::MakerNote.number(), 1, 44, &[]);
            let exif = block(0x8769, 1, 26, &[&details[8..], note].concat());
            Metadata::with_exif(Some(exif)).maker_note_lens()
        };
        let canon = block(0x95, 20, 62, b"EF50mm f/1.2L USM\0ye");
        let lens = lens_of(&canon[8..]);
        assert_eq!(lens.as_deref(), Some("EF50mm f/1.2L USM"));

        let values = [240, 10, 700, 10, 28, 10, 28, 10u32];
        let nikon = block(0x84, 4, 26, &values.map(u32::to_be_bytes).concat());
        let lens = lens_of(&[b"Nikon\0\x02\x10\0\0".as_slice(), &nikon].concat());
        assert_eq!(lens.as_deref(), Some("24-70 mm f/2.8"));

        for damaged in [&b""[..], b"Nikon\0", b"Nikon\0\x02\x10\0\0MM", &[255; 40]] {
            assert_eq!(lens_of(damaged), None);
        }
    }

    #[test]
    fn test_capture_time() {
        let with_date = |date: &[u8; 20]| {
            // One directory with one entry: DateTime, 20 characters at offset 26.
            let mut exif = b"MM\0\x2a\0\0\0\x08\0\x01".to_vec();
            exif.extend([0x01, 0x32, 0, 2, 0, 0, 0, 20, 0, 0, 0, 26, 0, 0, 0, 0]);
            exif.extend(date);
            capture_time(exif)
        };
        let expected = NaiveDate::from_ymd_opt(2025, 3, 14).and_then(|d| d.and_hms_opt(19, 12, 5));
        assert_eq!(with_date(b"2025:03:14 19:12:05\0"), expected);
        assert_eq!(with_date(b"0000:00:00 00:00:00\0"), None);
        assert_eq!(with_date(b"                   \0"), None);
        assert_eq!(capture_time(Vec::new()), None);
    }

    #[test]
    fn test_damaged_exif_does_not_panic() {
        let damaged: [&[u8]; 5] = [
            b"",
            b"II",
            b"II\x2a\0\xff\xff\xff\xff",
            b"MM\0\x2a\0\0\0\x08",
            b"MM\0\x2a\0\0\0\x08\xff\xff\0",
        ];
        for exif in damaged {
            assert_eq!(remove_thumbnail(&mut exif.to_vec()), None);
        }
    }

    #[test]
    fn test_exif_that_does_not_fit_into_jpeg() {
        let with_size = |size| Metadata::with_exif(Some(vec![0; size]));
        assert!(with_size(MAX_JPEG_EXIF).jpeg_exif().is_some());
        assert!(with_size(MAX_JPEG_EXIF + 1).jpeg_exif().is_none());
        assert!(with_size(MAX_JPEG_EXIF + 1).exif().is_some());
    }

    #[test]
    fn test_shot_iso_and_shutter_speed() {
        // A TIFF header, an IFD0 with the EXIF pointer, and an EXIF sub-IFD
        // with ExposureTime (1/250 s, rational at offset 56) and
        // PhotographicSensitivity (400, short inline).
        let mut exif = b"MM\0\x2a\0\0\0\x08".to_vec();
        exif.extend([0, 1]); // One entry in IFD0.
        exif.extend([0x87, 0x69, 0, 4, 0, 0, 0, 1, 0, 0, 0, 26]); // Sub-IFD at 26.
        exif.extend([0, 0, 0, 0]); // No next IFD.
        exif.extend([0, 2]); // Two entries in the sub-IFD.
        exif.extend([0x82, 0x9a, 0, 5, 0, 0, 0, 1, 0, 0, 0, 56]); // ExposureTime.
        exif.extend([0x88, 0x27, 0, 3, 0, 0, 0, 1, 0x01, 0x90, 0, 0]); // ISO 400.
        exif.extend([0, 0, 0, 0]); // No next IFD.
        exif.extend([0, 0, 0, 1, 0, 0, 0, 250]); // 1/250 s at offset 56.

        let shot = Metadata::with_exif(Some(exif)).shot();
        assert_eq!(shot.iso, Some(400.0));
        assert!((shot.shutter_speed.unwrap() - 1.0 / 250.0).abs() < 1e-6);

        // Without the tags, the values are missing.
        let shot = Metadata::with_exif(None).shot();
        assert_eq!(shot.iso, None);
        assert_eq!(shot.shutter_speed, None);
    }
}
