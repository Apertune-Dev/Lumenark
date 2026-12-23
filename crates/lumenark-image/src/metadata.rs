//! Metadata that is copied from a photo to its exports.

use chrono::{NaiveDate, NaiveDateTime};
use image::ImageDecoder;
use image::metadata::Orientation;
use lumenark_core::ColorSpace;

/// The largest EXIF block that fits into a JPEG segment with its headers.
const MAX_JPEG_EXIF: usize = 65535 - 2 - 6;

/// Metadata of a photo that belongs into exported copies as well.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Metadata {
    /// Camera, lens, date, position, and more. Describes an upright photo
    /// without a preview image.
    exif: Option<Vec<u8>>,
}

impl Metadata {
    /// Read the metadata that `decoder` found. Damaged parts are left out,
    /// because they must not prevent opening the photo.
    pub(crate) fn read(decoder: &mut impl ImageDecoder) -> Self {
        let exif = decoder.exif_metadata().ok().flatten();
        Self {
            exif: exif.map(without_pixel_data),
        }
    }

    /// Metadata of a RAW file.
    pub(crate) fn of_raw(exif: Option<Vec<u8>>) -> Self {
        Self {
            exif: exif.map(without_pixel_data),
        }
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

    /// EXIF data as separate values. Empty if there is none, or if it is damaged.
    pub(crate) fn fields(&self) -> Vec<exif::Field> {
        self.exif
            .as_ref()
            .and_then(|exif| exif::Reader::new().read_raw(exif.clone()).ok())
            .map(|exif| exif.fields().cloned().collect())
            .unwrap_or_default()
    }
}

/// Remove what describes the stored pixels instead of the upright photo.
fn without_pixel_data(mut exif: Vec<u8>) -> Vec<u8> {
    let _ = Orientation::remove_from_exif_chunk(&mut exif);
    // It shows the photo without edits.
    remove_thumbnail(&mut exif);
    exif
}

/// Write EXIF data again without the maker note, which can be larger than all the rest.
fn without_maker_note(exif: &[u8]) -> Option<Vec<u8>> {
    let exif = exif::Reader::new().read_raw(exif.to_vec()).ok()?;
    let mut writer = exif::experimental::Writer::new();
    for field in exif.fields() {
        if field.tag != exif::Tag::MakerNote && field.ifd_num == exif::In::PRIMARY {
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

/// Replace the value that tells whether the colors are sRGB. `None` if there is none.
fn replace_color_space(exif: &mut [u8], value: u16) -> Option<()> {
    let value_of = |exif: &[u8], directory: usize, tag: u16| {
        let entries = number(exif, directory, 2)?;
        (0..entries)
            .map(|index| directory + 2 + index * 12)
            .find(|entry| number(exif, *entry, 2) == Some(tag.into()))
            .map(|entry| entry + 8)
    };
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
        let with_size = |size| Metadata {
            exif: Some(vec![0; size]),
        };
        assert!(with_size(MAX_JPEG_EXIF).jpeg_exif().is_some());
        assert!(with_size(MAX_JPEG_EXIF + 1).jpeg_exif().is_none());
        assert!(with_size(MAX_JPEG_EXIF + 1).exif().is_some());
    }
}
