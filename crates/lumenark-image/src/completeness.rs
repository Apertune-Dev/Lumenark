//! Tells whether a photo file was written to its end, for files that another program may still copy.
//!
//! Files without an end can look fine: their size, camera, and preview are at the start. So this
//! looks for the data that the file says it has. That does not prove that the photo can be opened.

use std::io::Cursor;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;

use flashraw::{CorruptionPolicy, DecodeOptions, FlashRaw, OutputFormat};
use tiff::decoder::Decoder;
use tiff::tags::Tag;

use crate::decode::is_raw;
use crate::gain_map::{end_of_image, may_have_more_images};

/// Files that end with this many zeros may have got their size before their content. Some programs
/// do that, but dark photos without compression can end like this, too.
const EMPTY_END: usize = 4096;

/// Whether a file has all of its content.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Completeness {
    Complete,
    /// Something that the photo needs is missing at the end.
    Incomplete,
    /// The file does not tell.
    Unknown,
}

/// Find out whether a photo was written to its end. Reads the whole file, and unpacks RAW photos, but
/// does not develop them. Fails only if the file cannot be read.
pub fn completeness(path: &Path) -> std::io::Result<Completeness> {
    let file = std::fs::read(path)?;
    if is_raw(path) {
        return Ok(of_raw(&file));
    }
    Ok(match file.as_slice() {
        [0xff, 0xd8, 0xff, ..] => of_jpeg(&file),
        [0x89, b'P', b'N', b'G', b'\r', b'\n', 0x1a, b'\n', ..] => of_png(&file),
        [b'R', b'I', b'F', b'F', a, b, c, d, ..] => {
            let size = u32::from_le_bytes([*a, *b, *c, *d]);
            with_all(&file, u64::from(size) + 8)
        }
        [b'I', b'I', 42 | 43, 0, ..] | [b'M', b'M', 0, 42 | 43, ..] => of_tiff(&file),
        [_, _, _, _, b'f', b't', b'y', b'p', ..] | [0, 0, 0, 12, b'J', b'X', b'L', b' ', ..] => {
            of_boxes(&file)
        }
        _ => Completeness::Unknown,
    })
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
        Ok(match with_all(file, ends.max().unwrap_or(0)) {
            // The photo itself is there, and programs that change files can forget a preview.
            Completeness::Incomplete => Completeness::Unknown,
            found => found,
        })
    };
    // A panic in the decoder counts as a damaged file, like when opening it.
    match catch_unwind(AssertUnwindSafe(check)) {
        Ok(Ok(found)) => found,
        Ok(Err(e)) if e.truncation().is_some() => Completeness::Incomplete,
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
    /// More than any photo has. Damaged files must not take long.
    const MOST_IMAGES: usize = 64;

    let end = || -> tiff::TiffResult<Option<u64>> {
        let mut decoder = Decoder::new(Cursor::new(file))?;
        let mut end = 0;
        for _ in 0..MOST_IMAGES {
            for (starts, sizes) in [
                (Tag::StripOffsets, Tag::StripByteCounts),
                (Tag::TileOffsets, Tag::TileByteCounts),
            ] {
                let Some(starts) = decoder.find_tag_unsigned_vec::<u64>(starts)? else {
                    continue;
                };
                let Some(sizes) = decoder.find_tag_unsigned_vec::<u64>(sizes)? else {
                    return Ok(None);
                };
                let ends = starts.iter().zip(&sizes);
                let ends = ends.map(|(start, size)| start.saturating_add(*size));
                end = end.max(ends.max().unwrap_or(0));
            }
            if !decoder.more_images() {
                break;
            }
            decoder.next_image()?;
        }
        Ok((end > 0).then_some(end))
    };
    match end() {
        Ok(Some(end)) => with_all(file, end),
        _ => Completeness::Unknown,
    }
}

/// HEIC, AVIF, and JPEG XL files consist of boxes, each with its size and kind (ISO/IEC 14496-12).
fn of_boxes(file: &[u8]) -> Completeness {
    let mut position = 0_usize;
    let mut has_pixels = false;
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
        position = end as usize;
    }
    if has_pixels {
        with_all(file, 0)
    } else {
        // It could end exactly between two boxes.
        Completeness::Unknown
    }
}

#[cfg(test)]
mod tests {
    use image::{ImageFormat, Rgb, RgbImage};

    use super::*;
    use crate::test_support::sample_dng;

    fn check(name: &str, content: &[u8]) -> Completeness {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(name);
        std::fs::write(&path, content).unwrap();
        completeness(&path).unwrap()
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
        // The size and the camera are known already, so these could be imported. The TIFF file of the
        // test says at its end where its pixels are, so nothing can open a part of it.
        for (name, file) in files().into_iter().filter(|(name, _)| *name != "a.tif") {
            let part = &file[..file.len() * 9 / 10];
            assert_eq!(check(name, part), Completeness::Incomplete, "{name}");
        }
    }

    #[test]
    fn test_tiff_that_starts_with_its_directory() {
        let (width, height) = (64_u32, 48_u32);
        let size = width * height;
        let start = 8 + 2 + 9 * 12 + 4;
        let entries = [
            (256_u16, width),
            (257, height),
            (258, 8),
            (259, 1),
            (262, 1),
            (273, start),
            (277, 1),
            (278, height),
            (279, size),
        ];
        let mut file = b"II\x2a\0\x08\0\0\0\x09\0".to_vec();
        for (tag, value) in entries {
            file.extend(tag.to_le_bytes());
            file.extend([4, 0, 1, 0, 0, 0]);
            file.extend(value.to_le_bytes());
        }
        file.extend([0; 4]);
        file.resize((start + size) as usize, 100);
        assert_eq!(check("a.tif", &file), Completeness::Complete);
        file.pop();
        assert_eq!(check("a.tif", &file), Completeness::Incomplete);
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
    fn test_other_content_is_unknown() {
        let stream = include_bytes!("test_files/jxl-rgb.jxl");
        assert_eq!(check("a.jxl", stream), Completeness::Unknown);
        assert_eq!(check("a.jpg", b"text"), Completeness::Unknown);
        assert_eq!(check("a.nef", b"text"), Completeness::Unknown);
        assert!(completeness(Path::new("/missing/a.jpg")).is_err());
    }
}
