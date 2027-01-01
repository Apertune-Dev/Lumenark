//! Tells whether a photo file was written to its end, for files that another program may still copy.
//!
//! Files without an end can look fine: their size, camera, and preview are at the start. So this
//! looks for the data that the file says it has. That does not prove that the photo can be opened.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;

use flashraw::{CorruptionPolicy, DecodeOptions, FlashRaw, OutputFormat};

use crate::decode::is_raw;
use crate::gain_map::{end_of_image, may_have_more_images};

/// Files that end with this many zeros may have got their size before their content. Some programs
/// do that, but dark photos without compression can end like this, too. Shorter ends are common,
/// because cameras fill up the last block.
const EMPTY_END: usize = 512;

/// Whether a file has all of its content.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Completeness {
    Complete,
    /// Something that the photo needs is missing at the end.
    Incomplete,
    /// The file does not tell.
    Unknown,
}

/// Find out whether a photo was written to its end. `file` is the content of the file at `path`.
/// Unpacks RAW photos, but does not develop them.
pub fn completeness(path: &Path, file: &[u8]) -> Completeness {
    if is_raw(path) {
        return of_raw(file);
    }
    match file {
        [0xff, 0xd8, 0xff, ..] => of_jpeg(file),
        [0x89, b'P', b'N', b'G', b'\r', b'\n', 0x1a, b'\n', ..] => of_png(file),
        [b'R', b'I', b'F', b'F', a, b, c, d, ..] => {
            let size = u64::from(u32::from_le_bytes([*a, *b, *c, *d]));
            if size == file.len() as u64 {
                // Some programs count the first 8 bytes, which are not a part of the size.
                Completeness::Unknown
            } else {
                with_all(file, size + 8)
            }
        }
        [b'I', b'I', 42 | 43, 0, ..] | [b'M', b'M', 0, 42 | 43, ..] => of_tiff(file),
        [_, _, _, _, b'f', b't', b'y', b'p', ..] | [0, 0, 0, 12, b'J', b'X', b'L', b' ', ..] => {
            of_boxes(file)
        }
        _ => Completeness::Unknown,
    }
}

/// For a file that needs its first `end` bytes.
fn with_all(file: &[u8], end: u64) -> Completeness {
    if end > file.len() as u64 {
        Completeness::Incomplete
    } else if file
        .last_chunk::<EMPTY_END>()
        .is_some_and(|end| end.iter().all(|byte| *byte == 0))
    {
        Completeness::Unknown
    } else {
        Completeness::Complete
    }
}

fn of_raw(file: &[u8]) -> Completeness {
    let check = || -> flashraw::Result<Completeness> {
        let raw = FlashRaw::open(file)?;
        let mut options = DecodeOptions::new(OutputFormat::RawU16);
        // The decoder would fill what is missing with black otherwise.
        options.corruption_policy = CorruptionPolicy::Strict;
        raw.decode(options)?;
        let ends = raw.previews().iter();
        let ends = ends.map(|preview| preview.offset.saturating_add(preview.length));
        // The decoder leaves out previews of TIFF-based files that are cut off.
        let end = TiffEnds::read(file).map_or(0, |ends| ends.pixels.max(ends.other));
        Ok(match with_all(file, ends.max().unwrap_or(0).max(end)) {
            // The photo itself is there, and programs that change files can forget a preview.
            Completeness::Incomplete => Completeness::Unknown,
            found => found,
        })
    };
    // A panic in the decoder counts as a damaged file, like when opening it.
    match catch_unwind(AssertUnwindSafe(check)) {
        Ok(Ok(found)) => found,
        Ok(Err(e)) if e.truncation().is_some() => Completeness::Incomplete,
        // Such as a compression that the decoder does not know.
        _ if TiffEnds::read(file).is_some_and(|ends| ends.pixels > file.len() as u64) => {
            Completeness::Incomplete
        }
        _ => Completeness::Unknown,
    }
}

fn of_jpeg(file: &[u8]) -> Completeness {
    let Some(end) = end_of_image(file) else {
        return Completeness::Incomplete;
    };
    // Previews and gain maps are images of their own, and some cameras fill the end with zeros.
    let rest = &file[end..];
    let last = rest.iter().rposition(|byte| *byte != 0);
    let has_end = match last {
        Some(last) => rest[..=last].ends_with(&[0xff, 0xd9]),
        None => !may_have_more_images(file),
    };
    if has_end {
        Completeness::Complete
    } else {
        // Phones also put videos and other data there.
        Completeness::Unknown
    }
}

fn of_png(file: &[u8]) -> Completeness {
    let mut position = 8;
    loop {
        let Some(&[a, b, c, d, ref kind @ ..]) =
            file.get(position..).and_then(<[u8]>::first_chunk::<8>)
        else {
            return Completeness::Incomplete;
        };
        // With the size, the kind, and a checksum.
        let length = u32::from_be_bytes([a, b, c, d]) as usize;
        position = position.saturating_add(length).saturating_add(12);
        if position > file.len() {
            return Completeness::Incomplete;
        }
        if kind == b"IEND" {
            return Completeness::Complete;
        }
    }
}

fn of_tiff(file: &[u8]) -> Completeness {
    match TiffEnds::read(file) {
        Some(ends) if ends.pixels > 0 => match with_all(file, ends.pixels) {
            // The photo can be used without its metadata, and other programs can damage that.
            Completeness::Complete if ends.other > file.len() as u64 => Completeness::Unknown,
            found => found,
        },
        // The directory is missing, which says where the pixels are.
        Some(ends) if ends.other > file.len() as u64 => Completeness::Incomplete,
        _ => Completeness::Unknown,
    }
}

/// Where the parts of a TIFF file end, which can be after the end of the file.
#[derive(Default)]
struct TiffEnds {
    /// Strips and tiles of all images, also of previews.
    pixels: u64,
    /// Directories, metadata, and previews that are JPEG files.
    other: u64,
}

impl TiffEnds {
    /// `None` if the file is not a TIFF file, or has an empty directory, which may not be written yet.
    fn read(file: &[u8]) -> Option<Self> {
        /// More than any photo has. Damaged files must not take long.
        const MOST_DIRECTORIES: usize = 64;

        let reader = TiffReader::new(file)?;
        let word = reader.word;
        let mut ends = Self::default();
        let mut directories = vec![reader.number(if word == 8 { 8 } else { 4 }, word)?];
        let mut index = 0;
        while index < directories.len().min(MOST_DIRECTORIES) {
            let start = directories[index];
            index += 1;
            // The number of entries, each with a tag, a type, a count, and a value, and the next directory.
            let count_size = if word == 8 { 8 } else { 2 };
            let entry_size = 4 + 2 * word;
            let Some(count) = reader.number(start, count_size) else {
                ends.other = ends.other.max(start.saturating_add(count_size));
                continue;
            };
            if count == 0 {
                return None;
            }
            let first = start.saturating_add(count_size);
            let next = first.saturating_add(count.saturating_mul(entry_size));
            ends.other = ends.other.max(next.saturating_add(word));
            let (mut starts, mut sizes) = (Vec::new(), Vec::new());
            let mut jpeg = [0; 2];
            for entry in (0..count).map(|entry| first.saturating_add(entry * entry_size)) {
                let Some(tag) = reader.number(entry, 2) else {
                    break;
                };
                let Some((values, end)) = reader.values(entry) else {
                    continue;
                };
                ends.other = ends.other.max(end);
                match tag {
                    // Strips and tiles.
                    273 | 324 => starts.extend(values),
                    279 | 325 => sizes.extend(values),
                    513 => jpeg[0] = values.first().copied().unwrap_or(0),
                    514 => jpeg[1] = values.first().copied().unwrap_or(0),
                    // More images, EXIF data, and the location.
                    330 | 34665 | 34853 => {
                        // Some programs write 0 instead of leaving it out.
                        directories.extend(values.into_iter().filter(|start| *start != 0));
                    }
                    _ => {}
                }
            }
            let pixels = starts.iter().zip(&sizes);
            let pixels = pixels.map(|(start, size)| start.saturating_add(*size));
            ends.pixels = ends.pixels.max(pixels.max().unwrap_or(0));
            ends.other = ends.other.max(jpeg[0].saturating_add(jpeg[1]));
            if let Some(next) = reader.number(next, word).filter(|next| *next != 0)
                && !directories.contains(&next)
            {
                directories.push(next);
            }
        }
        Some(ends)
    }
}

/// Reads numbers of a TIFF file.
struct TiffReader<'a> {
    file: &'a [u8],
    is_little: bool,
    /// Bytes of a position. Files over 4 GB need 8.
    word: u64,
}

impl<'a> TiffReader<'a> {
    fn new(file: &'a [u8]) -> Option<Self> {
        let (is_little, word) = match file.first_chunk()? {
            b"II\x2a\0" => (true, 4),
            b"MM\0\x2a" => (false, 4),
            b"II\x2b\0" => (true, 8),
            b"MM\0\x2b" => (false, 8),
            _ => return None,
        };
        Some(Self {
            file,
            is_little,
            word,
        })
    }

    fn number(&self, start: u64, size: u64) -> Option<u64> {
        let start = usize::try_from(start).ok()?;
        let bytes = self.file.get(start..start.checked_add(size as usize)?)?;
        let add = |number: u64, byte: &u8| number << 8 | u64::from(*byte);
        Some(if self.is_little {
            bytes.iter().rev().fold(0, add)
        } else {
            bytes.iter().fold(0, add)
        })
    }

    /// The values of an entry if they can be positions or sizes, and where they end.
    fn values(&self, entry: u64) -> Option<(Vec<u64>, u64)> {
        let kind = self.number(entry + 2, 2)?;
        let count = self.number(entry + 4, self.word)?;
        let size = match kind {
            1 | 2 | 6 | 7 => 1,
            3 | 8 => 2,
            4 | 9 | 11 | 13 => 4,
            5 | 10 | 12 | 16..=18 => 8,
            _ => return None,
        };
        let inside = entry + 4 + self.word;
        let length = count.saturating_mul(size);
        let start = if length <= self.word {
            inside
        } else {
            self.number(inside, self.word)?
        };
        let end = start.saturating_add(length);
        let is_position = matches!(kind, 3 | 4 | 13 | 16 | 18);
        let values = if is_position && end <= self.file.len() as u64 {
            let places = (0..count).map(|index| start + index * size);
            places
                .filter_map(|place| self.number(place, size))
                .collect()
        } else {
            Vec::new()
        };
        Some((values, end))
    }
}

/// HEIC, AVIF, and JPEG XL files consist of boxes, each with its size and kind (ISO/IEC 14496-12).
fn of_boxes(file: &[u8]) -> Completeness {
    let mut position = 0_usize;
    let (mut has_pixels, mut has_description) = (false, false);
    while position < file.len() {
        let Some(&[a, b, c, d, ref kind @ ..]) = file[position..].first_chunk::<8>() else {
            return Completeness::Incomplete;
        };
        if !kind.iter().all(|byte| matches!(byte, b' '..=b'~')) {
            // Zeros, or something that another program added.
            return Completeness::Unknown;
        }
        let size = match u32::from_be_bytes([a, b, c, d]) {
            // Until the end of the file, wherever that is.
            0 => return Completeness::Unknown,
            1 => {
                let Some(size) = file[position + 8..].first_chunk() else {
                    return Completeness::Incomplete;
                };
                u64::from_be_bytes(*size)
            }
            size => size.into(),
        };
        if size < 8 {
            return Completeness::Unknown;
        }
        let end = (position as u64).saturating_add(size);
        if end > file.len() as u64 {
            return Completeness::Incomplete;
        }
        has_pixels |= matches!(kind, b"mdat" | b"jxlc" | b"jxlp");
        // Parts of JPEG XL describe themselves.
        has_description |= matches!(kind, b"meta" | b"moov" | b"jxlc" | b"jxlp");
        position = end as usize;
    }
    if has_pixels && has_description {
        with_all(file, 0)
    } else {
        // It could end exactly between two boxes.
        Completeness::Unknown
    }
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use image::{ImageFormat, Rgb, RgbImage};

    use super::*;
    use crate::test_support::sample_dng;

    fn check(name: &str, content: &[u8]) -> Completeness {
        completeness(Path::new(name), content)
    }

    /// A photo with details, so that its pixels need space.
    fn photo(format: ImageFormat) -> Vec<u8> {
        let image = RgbImage::from_fn(96, 64, |x, y| {
            let number = (x * 7919 + y * 104_729) % 251;
            Rgb([number as u8 | 1, (number / 2) as u8 | 1, 90])
        });
        let mut file = Cursor::new(Vec::new());
        image.write_to(&mut file, format).unwrap();
        file.into_inner()
    }

    /// One file of each kind. Those of JPEG XL without boxes do not tell.
    fn files() -> Vec<(&'static str, Vec<u8>)> {
        vec![
            ("a.jpg", photo(ImageFormat::Jpeg)),
            ("a.png", photo(ImageFormat::Png)),
            ("a.tif", photo(ImageFormat::Tiff)),
            ("a.dng", sample_dng(64, 48, 1, [4000; 4])),
            (
                "linear.dng",
                include_bytes!("test_files/linear_jpeg_xl.dng").to_vec(),
            ),
            (
                "a.webp",
                include_bytes!("test_files/webp-gradient.webp").to_vec(),
            ),
            ("a.heic", include_bytes!("test_files/phone.heic").to_vec()),
        ]
    }

    #[test]
    fn test_whole_files_are_complete() {
        for (name, file) in files() {
            assert_eq!(check(name, &file), Completeness::Complete, "{name}");
        }
    }

    #[test]
    fn test_no_part_of_a_file_is_complete() {
        for (name, file) in files() {
            for tenths in 1..10 {
                let part = &file[..file.len() * tenths / 10];
                let found = check(name, part);
                assert_ne!(found, Completeness::Complete, "{name}, {tenths} tenths");
            }
            assert_ne!(check(name, &[]), Completeness::Complete, "{name}");
        }
    }

    #[test]
    fn test_parts_that_look_like_photos_are_incomplete() {
        // The size and the camera of most are known already, so these could be imported.
        for (name, file) in files() {
            let part = &file[..file.len() * 9 / 10];
            assert_eq!(check(name, part), Completeness::Incomplete, "{name}");
        }
    }

    /// Numbers of a TIFF directory, which ends with the position of the next one.
    fn directory(entries: &[(u16, u16, u32, u32)], next: u32) -> Vec<u8> {
        let mut bytes = (entries.len() as u16).to_le_bytes().to_vec();
        for (tag, kind, count, value) in entries {
            bytes.extend(tag.to_le_bytes());
            bytes.extend(kind.to_le_bytes());
            bytes.extend(count.to_le_bytes());
            bytes.extend(value.to_le_bytes());
        }
        bytes.extend(next.to_le_bytes());
        bytes
    }

    #[test]
    fn test_parts_of_a_tiff_in_any_order() {
        const SIZE: u32 = 1000;
        // The first directory and its pixels, the second one and its pixels, and then a profile.
        let length = 2 + 3 * 12 + 4;
        let second = 8 + length + SIZE;
        let end = second + length + SIZE;
        let mut file = b"II\x2a\0\x08\0\0\0".to_vec();
        let first = [
            (273, 4, 1, 8 + length),
            (279, 4, 1, SIZE),
            (34675, 7, SIZE, end),
        ];
        file.extend(directory(&first, second));
        file.extend([100; SIZE as usize]);
        let other = [
            (273, 4, 1, second + length),
            (279, 4, 1, SIZE),
            (256, 4, 1, 9),
        ];
        file.extend(directory(&other, 0));
        file.extend([100; 2 * SIZE as usize]);
        assert_eq!(check("a.tif", &file), Completeness::Complete);
        for (part, expected) in [
            (20, Completeness::Incomplete),
            (600, Completeness::Incomplete),
            // The first image is there, but not the directory of the second one.
            (second as usize + 1, Completeness::Unknown),
            (end as usize - 9, Completeness::Incomplete),
            // Only a part of the profile is missing.
            (file.len() - 9, Completeness::Unknown),
        ] {
            assert_eq!(check("a.tif", &file[..part]), expected, "{part} bytes");
        }
        // No decoder knows what this is, but its pixels are missing.
        assert_eq!(check("a.nef", &file), Completeness::Unknown);
        assert_eq!(check("a.nef", &file[..600]), Completeness::Incomplete);
    }

    #[test]
    fn test_usable_photos_with_wrong_metadata_are_not_left_out() {
        for (tag, value, expected) in [
            (34665, 0, Completeness::Complete),
            (34853, 0, Completeness::Complete),
            (34665, 9000, Completeness::Unknown),
            (50000, 9000, Completeness::Unknown),
        ] {
            let count = if tag == 50000 { 100 } else { 1 };
            let entries = [(273, 4, 1, 50), (279, 4, 1, 1000), (tag, 4, count, value)];
            let mut file = b"II\x2a\0\x08\0\0\0".to_vec();
            file.extend(directory(&entries, 0));
            file.extend([100; 1000]);
            assert_eq!(check("a.tif", &file), expected, "{tag} with {value}");
        }
        let mut file = include_bytes!("test_files/webp-gradient.webp").to_vec();
        let length = file.len() as u32;
        file[4..8].copy_from_slice(&length.to_le_bytes());
        assert_eq!(check("a.webp", &file), Completeness::Unknown);
    }

    #[test]
    fn test_preview_after_the_pixels_of_a_raw_photo() {
        // The next directory has only a preview.
        let mut file = sample_dng(64, 48, 1, [4000; 4]);
        let count = u32::from(u16::from_le_bytes([file[8], file[9]]));
        let next = 10 + count as usize * 12;
        let start = file.len() as u32;
        file[next..next + 4].copy_from_slice(&start.to_le_bytes());
        let preview = photo(ImageFormat::Jpeg);
        let length = 2 + 3 * 12 + 4;
        let entries = [
            (254, 4, 1, 1),
            (513, 4, 1, start + length),
            (514, 4, 1, preview.len() as u32),
        ];
        file.extend(directory(&entries, 0));
        file.extend(&preview);
        assert_eq!(check("a.dng", &file), Completeness::Complete);
        let part = &file[..file.len() - preview.len() / 2];
        assert_eq!(check("a.dng", part), Completeness::Unknown);
    }

    #[test]
    fn test_space_that_was_reserved_is_not_content() {
        for (name, file) in files() {
            let mut reserved = file[..file.len() / 2].to_vec();
            reserved.resize(file.len().max(EMPTY_END * 3), 0);
            assert_ne!(check(name, &reserved), Completeness::Complete, "{name}");
        }
    }

    #[test]
    fn test_more_images_in_a_jpeg() {
        let image = photo(ImageFormat::Jpeg);
        // What cameras write if there is a second image.
        let mut first = vec![0xff, 0xd8, 0xff, 0xe2, 0, 8];
        first.extend(b"MPF\0II");
        first.extend(&image[2..]);
        assert_eq!(check("a.jpg", &first), Completeness::Unknown);
        let whole = [first.as_slice(), &image, &[0; 64]].concat();
        assert_eq!(check("a.jpg", &whole), Completeness::Complete);
        let part = &whole[..first.len() + image.len() / 2];
        assert_eq!(check("a.jpg", part), Completeness::Unknown);

        let filled = [image.as_slice(), &[0; 64]].concat();
        assert_eq!(check("a.jpg", &filled), Completeness::Complete);
    }

    #[test]
    fn test_heic_without_its_description() {
        let file = include_bytes!("test_files/phone.heic");
        let size = |start: usize| {
            let bytes = file[start..].first_chunk().unwrap();
            u32::from_be_bytes(*bytes) as usize
        };
        let start = size(0);
        assert_eq!(&file[start + 4..start + 8], b"meta");
        let rest = &file[start + size(start)..];
        let without = [&file[..start], rest].concat();
        assert_eq!(check("a.heic", &without), Completeness::Unknown);
    }

    #[test]
    fn test_other_content_is_unknown() {
        let stream = include_bytes!("test_files/jxl-rgb.jxl");
        assert_eq!(check("a.jxl", stream), Completeness::Unknown);
        assert_eq!(check("a.jpg", b"text"), Completeness::Unknown);
        assert_eq!(check("a.nef", b"text"), Completeness::Unknown);
    }
}
