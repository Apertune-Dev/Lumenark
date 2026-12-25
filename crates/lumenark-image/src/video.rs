//! Facts about videos. Lumenark keeps them next to photos, but does not decode them.
//!
//! MP4 and MOV files have the same structure (ISO/IEC 14496-12), and other formats are not read.
//! Only small parts of a file are read, because videos are large.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::ops::Range;
use std::path::Path;

use chrono::{DateTime, Local, NaiveDateTime, TimeDelta};
use lumenark_core::FocusInfo;

use crate::PhotoInfo;
use crate::error::ImageError;
use crate::lens::Shot;
use crate::metadata::ExifInfo;

/// More than any camera writes. Damaged files must not use much time or memory.
const MOST_BOXES: usize = 4096;
const LONGEST_TEXT: u64 = 1024;
/// How exactly the start, the length, and the last change of a video fit together.
const TIME_TOLERANCE_SECONDS: i64 = 300;

type Kind = [u8; 4];

/// What is known about a video. The size is 0 if it is not known.
///
/// Fails only if the file cannot be read. Every video can be played by some other program, so an
/// unknown structure is not a problem.
pub(crate) fn info(path: &Path) -> Result<PhotoInfo, ImageError> {
    let file = File::open(path)?;
    let modified = file.metadata()?.modified().ok();
    let modified = modified.map(|time| DateTime::<Local>::from(time).naive_local());
    let facts = Facts::read(file).unwrap_or_default();
    Ok(PhotoInfo {
        size: facts.size,
        exif: ExifInfo {
            captured_at: facts.captured_at(modified, to_local),
            location: facts.location,
            ..ExifInfo::default()
        },
        focus: FocusInfo::default(),
        xmp: None,
        is_processed: false,
        shot: Shot::default(),
        lens_profile: None,
    })
}

fn to_local(utc: NaiveDateTime) -> NaiveDateTime {
    utc.and_utc().with_timezone(&Local).naive_local()
}

#[derive(Debug, Default, PartialEq)]
struct Facts {
    /// Of the upright video.
    size: (u32, u32),
    /// The time where the video was taken. Phones store it.
    local_time: Option<NaiveDateTime>,
    /// When the recording started. Meant to be UTC.
    created: Option<NaiveDateTime>,
    seconds: i64,
    location: Option<[f64; 2]>,
}

impl Facts {
    fn read(file: File) -> Option<Self> {
        let mut boxes = Boxes::new(file)?;
        let mut facts = Self::default();
        let whole = 0..boxes.length;
        let movie = boxes.find(whole, b"moov")?;
        for (kind, content) in boxes.children(movie) {
            // Nothing in it is necessary.
            let _ = match &kind {
                b"mvhd" => facts.read_header(&mut boxes, content),
                b"trak" => facts.read_track(&mut boxes, content),
                b"meta" => facts.read_apple(&mut boxes, content),
                b"udta" => facts.read_place(&mut boxes, content),
                _ => None,
            };
        }
        Some(facts)
    }

    fn read_header(&mut self, boxes: &mut Boxes, content: Range<u64>) -> Option<()> {
        // Times have 8 bytes in version 1, and 4 before.
        let wide = boxes.bytes::<1>(content.start)? == [1];
        let start = content.start + 4;
        let (created, scale, length) = if wide {
            let created = u64::from_be_bytes(boxes.bytes(start)?);
            let scale = u32::from_be_bytes(boxes.bytes(start + 16)?);
            (created, scale, u64::from_be_bytes(boxes.bytes(start + 20)?))
        } else {
            let mut number = |place| Some(u32::from_be_bytes(boxes.bytes(start + place)?));
            (number(0)?.into(), number(8)?, number(12)?.into())
        };
        self.seconds = i64::try_from(length.checked_div(scale.into())?).ok()?;
        let first = chrono::NaiveDate::from_ymd_opt(1904, 1, 1)?.and_hms_opt(0, 0, 0)?;
        let created = TimeDelta::try_seconds(i64::try_from(created).ok()?)?;
        let created = first.checked_add_signed(created)?;
        // Cameras without a clock store 0 or a time soon after it, or after 1970.
        self.created = Some(created).filter(|time| time.and_utc().timestamp() > 86400 * 365);
        Some(())
    }

    /// Get the size from the first track with pictures.
    fn read_track(&mut self, boxes: &mut Boxes, content: Range<u64>) -> Option<()> {
        let header = boxes.find(content, b"tkhd")?;
        let wide = boxes.bytes::<1>(header.start)? == [1];
        let matrix = header.start + if wide { 52 } else { 40 };
        let mut number = |place| Some(u32::from_be_bytes(boxes.bytes(matrix + place)?));
        let (across, down) = (number(0)?, number(16)?);
        let (width, height) = (number(36)? >> 16, number(40)? >> 16);
        if self.size == (0, 0) && width > 0 && height > 0 {
            // Without any part of the usual direction, the video is turned to a side.
            let is_turned = across == 0 && down == 0;
            self.size = if is_turned {
                (height, width)
            } else {
                (width, height)
            };
        }
        Some(())
    }

    /// Read what iPhones store: a list of names, and a list of values with the number of the name.
    fn read_apple(&mut self, boxes: &mut Boxes, content: Range<u64>) -> Option<()> {
        let keys = boxes.find(content.clone(), b"keys")?;
        let values = boxes.find(content, b"ilst")?;
        let names: Vec<_> = boxes.children(keys.start + 8..keys.end);
        for (number, value) in boxes.children(values) {
            let index = (u32::from_be_bytes(number) as usize).checked_sub(1)?;
            let (_, name) = names.get(index)?.clone();
            let name = boxes.text(name)?;
            let data = boxes.find(value, b"data")?;
            let text = boxes.text(data.start + 8..data.end)?;
            match name.as_str() {
                // Such as 2023-02-21T14:33:00+0200. Its time zone is not needed.
                "com.apple.quicktime.creationdate" => {
                    let time = text.get(..19)?;
                    let time = NaiveDateTime::parse_from_str(time, "%Y-%m-%dT%H:%M:%S");
                    self.local_time = time.ok();
                }
                "com.apple.quicktime.location.ISO6709" => self.location = parse_place(&text),
                _ => {}
            }
        }
        Some(())
    }

    /// Read where the video was taken, as phones with Android store it.
    fn read_place(&mut self, boxes: &mut Boxes, content: Range<u64>) -> Option<()> {
        let place = boxes.find(content, b"\xa9xyz")?;
        // After its length and language.
        let place = boxes.text(place.start + 4..place.end)?;
        self.location = self.location.or_else(|| parse_place(&place));
        Some(())
    }

    /// When the video was taken, in the time zone of the camera.
    ///
    /// `created` should be UTC, but many cameras store their own time. Which one it is shows the
    /// last change of the file, at the end of the recording.
    fn captured_at(
        &self,
        modified: Option<NaiveDateTime>,
        to_local: impl Fn(NaiveDateTime) -> NaiveDateTime,
    ) -> Option<NaiveDateTime> {
        if self.local_time.is_some() {
            return self.local_time;
        }
        let created = self.created?;
        let is_own_time = modified.is_some_and(|modified| {
            let difference = (modified - created).num_seconds();
            // Some store the end instead of the start.
            [difference, difference.saturating_sub(self.seconds)]
                .iter()
                .any(|seconds| seconds.abs() <= TIME_TOLERANCE_SECONDS)
        });
        Some(if is_own_time {
            created
        } else {
            to_local(created)
        })
    }
}

/// Read a latitude and longitude such as `+60.1699+024.9384+012.000/`.
fn parse_place(text: &str) -> Option<[f64; 2]> {
    let text = text.trim_end_matches('\0').trim_end_matches('/');
    let is_sign = |c| matches!(c, '+' | '-');
    let second = 1 + text.get(1..)?.find(is_sign)?;
    let rest = text.get(second + 1..)?;
    let end = rest.find(is_sign).unwrap_or(rest.len());
    let latitude: f64 = text[..second].parse().ok()?;
    let longitude: f64 = rest[..end].parse().ok()?;
    let longitude = if text[second..].starts_with('-') {
        -longitude
    } else {
        longitude
    };
    (latitude.abs() <= 90.0 && longitude.abs() <= 180.0).then_some([latitude, longitude])
}

/// Reads the parts of a file, which are called boxes and can contain each other.
struct Boxes {
    file: File,
    length: u64,
    /// How many can still be read.
    left: usize,
}

impl Boxes {
    fn new(mut file: File) -> Option<Self> {
        let length = file.seek(SeekFrom::End(0)).ok()?;
        Some(Self {
            file,
            length,
            left: MOST_BOXES,
        })
    }

    fn bytes<const N: usize>(&mut self, place: u64) -> Option<[u8; N]> {
        let mut bytes = [0; N];
        self.file.seek(SeekFrom::Start(place)).ok()?;
        self.file.read_exact(&mut bytes).ok()?;
        Some(bytes)
    }

    fn text(&mut self, range: Range<u64>) -> Option<String> {
        let length = range.end.checked_sub(range.start)?;
        let mut bytes = Vec::new();
        self.file.seek(SeekFrom::Start(range.start)).ok()?;
        let mut content = (&self.file).take(length.min(LONGEST_TEXT));
        content.read_to_end(&mut bytes).ok()?;
        String::from_utf8(bytes).ok()
    }

    /// The box at the start of `range`: its kind and content.
    fn first(&mut self, range: &Range<u64>) -> Option<(Kind, Range<u64>)> {
        if range.start.checked_add(8)? > range.end {
            return None;
        }
        self.left = self.left.checked_sub(1)?;
        let size = u32::from_be_bytes(self.bytes(range.start)?);
        let kind = self.bytes(range.start + 4)?;
        let (header, size) = match size {
            // Until the end of the file.
            0 => (8, range.end - range.start),
            1 => (16, u64::from_be_bytes(self.bytes(range.start + 8)?)),
            size => (8, size.into()),
        };
        let end = range.start.checked_add(size)?;
        let content = range.start + header..end;
        (size >= header && end <= range.end).then_some((kind, content))
    }

    fn children(&mut self, mut range: Range<u64>) -> Vec<(Kind, Range<u64>)> {
        let mut children = Vec::new();
        while let Some(child) = self.first(&range) {
            range.start = child.1.end;
            children.push(child);
        }
        children
    }

    fn find(&mut self, mut range: Range<u64>, wanted: &Kind) -> Option<Range<u64>> {
        while let Some((kind, content)) = self.first(&range) {
            if kind == *wanted {
                return Some(content);
            }
            range.start = content.end;
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_box(kind: &[u8], content: &[&[u8]]) -> Vec<u8> {
        let content = content.concat();
        let size = (content.len() as u32 + 8).to_be_bytes();
        [&size, kind, &content].concat()
    }

    fn numbers(numbers: &[u32]) -> Vec<u8> {
        numbers.iter().flat_map(|n| n.to_be_bytes()).collect()
    }

    fn time(text: &str) -> NaiveDateTime {
        NaiveDateTime::parse_from_str(text, "%Y-%m-%d %H:%M:%S").unwrap()
    }

    /// A video of 20 seconds without pictures, taken at 12:30:00.
    fn sample(is_turned: bool, extra: &[u8]) -> Vec<u8> {
        let start = time("1904-01-01 00:00:00");
        let created = (time("2026-05-01 12:30:00") - start).num_seconds() as u32;
        let header = numbers(&[0, created, created, 600, 12000]);
        let one = 1 << 16;
        let matrix = if is_turned {
            [0, one, 0, 0_u32.wrapping_sub(one), 0, 0, 0, 0, 1 << 30]
        } else {
            [one, 0, 0, 0, one, 0, 0, 0, 1 << 30]
        };
        let track = |width: u32, height: u32| {
            let start = numbers(&[0, created, created, 1, 0, 12000, 0, 0, 0, 0]);
            let size = numbers(&[width << 16, height << 16]);
            let header = make_box(b"tkhd", &[&start, &numbers(&matrix), &size]);
            make_box(b"trak", &[&header])
        };
        let movie = [&track(0, 0)[..], &track(1920, 1080), extra].concat();
        let movie = make_box(b"moov", &[&make_box(b"mvhd", &[&header]), &movie]);
        let start = make_box(b"ftyp", &[b"qt  "]);
        [start, make_box(b"mdat", &[&[7; 500]]), movie].concat()
    }

    fn read(content: &[u8]) -> Option<Facts> {
        let mut file = tempfile::tempfile().unwrap();
        std::io::Write::write_all(&mut file, content).unwrap();
        Facts::read(file)
    }

    #[test]
    fn test_size_and_time() {
        let facts = read(&sample(false, &[])).unwrap();
        assert_eq!((facts.size, facts.seconds), ((1920, 1080), 20));
        assert_eq!(read(&sample(true, &[])).unwrap().size, (1080, 1920));

        // Two hours east of Greenwich.
        let to_local = |time| time + TimeDelta::hours(2);
        let captured = |modified| facts.captured_at(modified, to_local).unwrap();
        let (own, utc) = (time("2026-05-01 12:30:00"), time("2026-05-01 14:30:00"));
        assert_eq!(captured(Some(time("2026-05-01 12:30:21"))), own);
        assert_eq!(captured(Some(time("2026-05-01 14:30:21"))), utc);
        // The file was changed later, so this is what the format says.
        assert_eq!(captured(Some(time("2026-06-01 08:00:00"))), utc);
        assert_eq!(captured(None), utc);
    }

    #[test]
    fn test_videos_of_phones() {
        let names = ["creationdate", "location.ISO6709"];
        let names = names.map(|name| {
            let name = format!("com.apple.quicktime.{name}");
            make_box(b"mdta", &[name.as_bytes()])
        });
        let values = ["2026-05-01T18:30:00+0600", "+60.1699-024.9384+012.000/"];
        let values: Vec<_> = (1_u32..).zip(values).collect();
        let values = values.iter().map(|(number, text)| {
            let data = make_box(b"data", &[&numbers(&[1, 0]), text.as_bytes()]);
            make_box(&number.to_be_bytes(), &[&data])
        });
        let values = values.collect::<Vec<_>>().concat();
        let keys = make_box(b"keys", &[&numbers(&[0, 2]), &names.concat()]);
        let extra = make_box(b"meta", &[&keys, &make_box(b"ilst", &[&values])]);
        let facts = read(&sample(true, &extra)).unwrap();
        assert_eq!(facts.location, Some([60.1699, -24.9384]));
        let captured = facts.captured_at(None, |time| time);
        assert_eq!(captured, Some(time("2026-05-01 18:30:00")));

        let place = make_box(b"\xa9xyz", &[&[0, 18, 0, 0], b"-33.8568+151.2153/"]);
        let facts = read(&sample(false, &make_box(b"udta", &[&place]))).unwrap();
        assert_eq!(facts.location, Some([-33.8568, 151.2153]));
        for text in ["", "+", "+1", "+99+1", "+é+1", "+1+", "++"] {
            assert_eq!(parse_place(text), None, "{text}");
        }
    }

    #[test]
    fn test_damaged_videos() {
        let whole = sample(true, &[]);
        for length in 0..whole.len() {
            // Whatever is found, it does not panic.
            let _ = read(&whole[..length]);
            let mut changed = whole.clone();
            changed[length] ^= 0xff;
            let _ = read(&changed);
        }
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.avi");
        std::fs::write(&path, "RIFF").unwrap();
        let unknown = crate::photo_info(&path).unwrap();
        assert_eq!((unknown.size, unknown.exif.captured_at), ((0, 0), None));
        let message = crate::decode_image(&path).unwrap_err().to_string();
        assert!(message.contains("video"), "{message}");
    }
}
