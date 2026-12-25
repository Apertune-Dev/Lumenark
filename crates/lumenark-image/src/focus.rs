//! Reads where the camera focused from EXIF data and the notes of the manufacturer.
//!
//! The notes are not documented. Their structure is known from ExifTool.

use lumenark_core::{FocusArea, FocusInfo};

use crate::metadata::Orientation;

/// Longer lists are damaged. Cameras have up to about 1000 points.
const MAX_POINTS: usize = 4096;

/// Directories with numbered values, whose positions count from the start of `data`.
#[derive(Clone, Copy)]
struct Block<'a> {
    data: &'a [u8],
    is_little: bool,
}

/// One value in a directory.
#[derive(Clone, Copy)]
struct Value<'a> {
    block: Block<'a>,
    kind: usize,
    count: usize,
    start: usize,
}

impl<'a> Block<'a> {
    fn new(data: &'a [u8]) -> Option<Self> {
        let is_little = match data.get(..2)? {
            b"II" => true,
            b"MM" => false,
            _ => return None,
        };
        Some(Self { data, is_little })
    }

    fn number(&self, start: usize, length: usize) -> Option<usize> {
        let bytes = self.data.get(start..start.checked_add(length)?)?;
        let add = |sum: usize, byte: &u8| (sum << 8) | usize::from(*byte);
        Some(if self.is_little {
            bytes.iter().rev().fold(0, add)
        } else {
            bytes.iter().fold(0, add)
        })
    }

    /// The value with a tag in the directory at `directory`.
    fn find(self, directory: usize, tag: usize) -> Option<Value<'a>> {
        let entries = self.number(directory, 2)?;
        let position = |index| directory + 2 + index * 12;
        let entry = (0..entries)
            .map(position)
            .find(|entry| self.number(*entry, 2) == Some(tag))?;
        let kind = self.number(entry + 2, 2)?;
        let count = self.number(entry + 4, 4)?;
        let length = count.checked_mul(size_of_kind(kind)?)?;
        let start = if length <= 4 {
            entry + 8
        } else {
            self.number(entry + 8, 4)?
        };
        self.data.get(start..start.checked_add(length)?)?;
        Some(Value {
            block: self,
            kind,
            count,
            start,
        })
    }
}

/// How many bytes a number has.
fn size_of_kind(kind: usize) -> Option<usize> {
    Some(match kind {
        1 | 2 | 6 | 7 => 1,
        3 | 8 => 2,
        4 | 9 | 11 | 13 => 4,
        5 | 10 | 12 => 8,
        _ => return None,
    })
}

impl<'a> Value<'a> {
    fn bytes(self) -> &'a [u8] {
        let size = size_of_kind(self.kind).unwrap_or_default();
        let content = self.start..self.start + self.count * size;
        self.block.data.get(content).unwrap_or_default()
    }

    /// The content as whole numbers of 16 bits, whatever the directory says.
    fn words(self) -> Vec<u16> {
        let (words, _) = self.bytes().as_chunks::<2>();
        let read = if self.block.is_little {
            u16::from_le_bytes
        } else {
            u16::from_be_bytes
        };
        words
            .iter()
            .take(MAX_POINTS * 8)
            .copied()
            .map(read)
            .collect()
    }

    fn whole(self, index: usize) -> Option<usize> {
        if index >= self.count {
            return None;
        }
        let size = size_of_kind(self.kind)?;
        self.block.number(self.start + index * size, size.min(4))
    }

    /// A number, which can be a fraction. `None` if it is not a real one.
    fn decimal(self, index: usize) -> Option<f32> {
        if !matches!(self.kind, 5 | 10) {
            return Some(self.whole(index)? as f32);
        }
        if index >= self.count {
            return None;
        }
        let part = |offset| self.block.number(self.start + index * 8 + offset, 4);
        let (above, below) = (part(0)?, part(4)?);
        // Signed numbers are never negative here.
        let is_real = below != 0 && above < 0x7fff_ffff && below < 0x7fff_ffff;
        is_real.then_some(above as f32 / below as f32)
    }
}

/// Everything that is needed to understand the notes.
struct Exif<'a> {
    block: Block<'a>,
    details: usize,
    maker: String,
    model: String,
    /// Width and height that the camera stored, on its side if it was held like that.
    size: Option<[f32; 2]>,
}

impl<'a> Exif<'a> {
    fn new(exif: &'a [u8]) -> Option<Self> {
        let block = Block::new(exif)?;
        let main = block.number(4, 4)?;
        let details = block.find(main, 0x8769)?.whole(0)?;
        let text = |tag| {
            let text = block.find(main, tag).map(Value::bytes);
            String::from_utf8_lossy(text.unwrap_or_default()).into_owned()
        };
        let side = |tag| {
            let side = block.find(details, tag)?.decimal(0)?;
            (side > 0.0).then_some(side)
        };
        Some(Self {
            block,
            details,
            maker: text(0x010f),
            model: text(0x0110),
            size: side(0xa002).zip(side(0xa003)).map(|(w, h)| [w, h]),
        })
    }

    /// Whether the photo is as the camera stored it. Applications that crop or turn photos do not
    /// adapt the focus areas. `size` is how the pixels were on the sensor.
    fn is_whole(&self, [width, height]: [f32; 2]) -> bool {
        const DIFFERENCE: f32 = 0.02;
        // Sensors are wide, so somebody turned the photo, and nothing tells the direction.
        if width < height {
            return false;
        }
        let ratio = width / height;
        self.size
            .is_none_or(|[w, h]| (w / h / ratio - 1.0).abs() < DIFFERENCE)
    }

    /// The area of the main subject, which is where phones and some cameras focused.
    fn subject_area(&self) -> Option<FocusInfo> {
        let value = self.block.find(self.details, 0x9214)?;
        let [width, height] = self.size?;
        let at = |index| value.decimal(index);
        let center = [at(0)? / width, at(1)? / height];
        let size = match value.count {
            2 => None,
            // The diameter of a circle.
            3 => Some([at(2)? / width, at(2)? / height]),
            _ => Some([at(2)? / width, at(3)? / height]),
        };
        Some(single(center, size))
    }

    /// Meters to the subject.
    fn subject_distance(&self) -> Option<f32> {
        self.block.find(self.details, 0x9206)?.decimal(0)
    }

    fn maker_note(&self) -> Option<FocusInfo> {
        let note = self.block.find(self.details, 0x927c)?;
        let (start, bytes) = (note.start, note.bytes());
        let own_block = |header: usize| Block::new(bytes.get(header..)?);
        if bytes.starts_with(b"Nikon\0") {
            let block = own_block(10)?;
            return nikon(block, block.number(4, 4)?);
        }
        if bytes.starts_with(b"FUJIFILM") {
            let block = Block {
                data: bytes,
                is_little: true,
            };
            return self.fujifilm(block, block.number(8, 4)?);
        }
        for (name, header) in [(&b"OLYMPUS\0"[..], 8), (&b"OM SYSTEM\0\0\0"[..], 12)] {
            if bytes.starts_with(name) {
                let is_little = own_block(header)?.is_little;
                return olympus(
                    Block {
                        data: bytes,
                        is_little,
                    },
                    header + 4,
                );
            }
        }
        for (name, header) in [
            (&b"Panasonic\0\0\0"[..], 12),
            (&b"LEICA\0\0\0"[..], 8),
            (&b"LEICA CAMERA AG\0"[..], 18),
        ] {
            if bytes.starts_with(name) {
                return panasonic(self.block, start + header);
            }
        }
        if self.maker.to_ascii_uppercase().starts_with("SONY") {
            let header = if bytes.starts_with(b"SONY") { 12 } else { 0 };
            return sony(self.block, start + header);
        }
        if self.maker.starts_with("Canon") {
            return canon(self.block, start, self.model.contains("EOS"));
        }
        None
    }

    fn fujifilm(&self, block: Block, directory: usize) -> Option<FocusInfo> {
        let position = block.find(directory, 0x1023)?;
        let [width, height] = self.size?;
        let center = [position.decimal(0)? / width, position.decimal(1)? / height];
        Some(single(center, None))
    }
}

fn single(center: [f32; 2], size: Option<[f32; 2]>) -> FocusInfo {
    FocusInfo {
        areas: vec![FocusArea {
            center,
            size,
            is_primary: true,
        }],
        ..FocusInfo::default()
    }
}

/// The point, and the areas that were sharp.
fn canon(block: Block, directory: usize, is_eos: bool) -> Option<FocusInfo> {
    let distance = canon_distance(block, directory);
    let points = canon_points(block, directory, is_eos).unwrap_or_default();
    Some(FocusInfo { distance, ..points })
}

/// The middle of the range that the camera stored in centimeters.
fn canon_distance(block: Block, directory: usize) -> Option<f32> {
    // Cameras write slightly different values for it.
    const INFINITE: u16 = 65_000;
    let words = block.find(directory, 0x04)?.words();
    let (far, near) = (*words.get(19)?, *words.get(20)?);
    if far == 0 || far >= INFINITE {
        return None;
    }
    let near = if near == 0 || near > far { far } else { near };
    Some((f32::from(far) + f32::from(near)) / 200.0)
}

fn canon_points(block: Block, directory: usize, is_eos: bool) -> Option<FocusInfo> {
    let newer = [0x26, 0x3c]
        .into_iter()
        .find_map(|tag| block.find(directory, tag));
    let words = newer.or_else(|| block.find(directory, 0x12))?.words();
    // Older cameras have one size for all points.
    let has_sizes = newer.is_some();
    let first = if has_sizes { 2 } else { 0 };
    let mode = has_sizes
        .then(|| canon_mode(words[..].get(1).copied()))
        .flatten();

    let count = usize::from(*words.get(first)?);
    let valid = usize::from(*words.get(first + 1)?).min(count);
    let image = [*words.get(first + 4)?, *words.get(first + 5)?].map(f32::from);
    let mut next = first + 6;
    let mut list = |length: usize| {
        let list = words.get(next..next.checked_add(length)?);
        next += length;
        list
    };
    let sizes = if has_sizes { count } else { 1 };
    let (widths, heights) = (list(sizes)?, list(sizes)?);
    let (across, down) = (list(count)?, list(count)?);
    let flags = count.div_ceil(16);
    let in_focus = list(flags)?;
    // Other cameras store something else there.
    let selected = list(flags).filter(|_| is_eos && has_sizes);

    let is_set = |flags: &[u16], index: usize| flags[index / 16] >> (index % 16) & 1 == 1;
    // It counts from the middle of the photo, and upwards for most cameras.
    let signed = |value: u16| f32::from(value.cast_signed());
    let up = if is_eos { -1.0 } else { 1.0 };
    let area = |index: usize| {
        let size = |sizes: &[u16]| f32::from(sizes[if has_sizes { index } else { 0 }]);
        FocusArea {
            center: [
                0.5 + signed(across[index]) / image[0],
                0.5 + up * signed(down[index]) / image[1],
            ],
            size: Some([size(widths) / image[0], size(heights) / image[1]]),
            is_primary: selected.is_none_or(|selected| is_set(selected, index)),
        }
    };
    let sharp = (0..valid).filter(|index| is_set(in_focus, *index));
    Some(FocusInfo {
        areas: sharp.map(area).collect(),
        mode,
        distance: None,
    })
}

fn canon_mode(number: Option<u16>) -> Option<String> {
    let name = match number? {
        0 => "Manual focus",
        1 | 8 | 10 => "Point expansion",
        2 | 13 => "Single point",
        4 => "Automatic",
        5 => "Face detection",
        6 => "Face and tracking",
        7 => "Zone",
        9 => "Spot",
        11 | 12 => "Several zones",
        14 | 16 | 17 => "Large zone",
        19..=21 => "Flexible zone",
        22 => "Whole area",
        _ => return None,
    };
    Some(name.to_string())
}

/// The position that the camera enlarges for viewing.
fn sony(block: Block, directory: usize) -> Option<FocusInfo> {
    let position = block.find(directory, 0x2027)?;
    let at = |index| position.decimal(index);
    let [width, height, x, y] = [at(0)?, at(1)?, at(2)?, at(3)?];
    let center = [x / width, y / height];
    let mut size = None;
    if let Some(frame) = block.find(directory, 0x2037) {
        let words = frame.words();
        let [w, h, is_known] = words.first_chunk::<3>().copied()?;
        if is_known != 0 && w > 0 && h > 0 {
            size = Some([f32::from(w) / width, f32::from(h) / height]);
        } else if center == [0.5; 2] {
            // The camera did not know the position.
            return None;
        }
    }
    let mode = block.find(directory, 0x201c).and_then(|mode| {
        let name = match mode.whole(0)? {
            0 => "Wide",
            1 => "Center",
            3 => "Flexible spot",
            11 => "Zone",
            12 => "Expanded flexible spot",
            13 => "Custom area",
            _ => return None,
        };
        Some(name.to_string())
    });
    Some(FocusInfo {
        mode,
        ..single(center, size)
    })
}

/// Cameras with autofocus on the sensor. Others only store the number of a point, whose position
/// depends on the model.
fn nikon(block: Block, directory: usize) -> Option<FocusInfo> {
    let value = block.find(directory, 0xb7)?;
    let bytes = value.bytes();
    let version = bytes.get(..4)?;
    let start = match version {
        b"0100" => 0x10,
        b"0101" => 0x46,
        b"0300" | b"0301" => 0x2a,
        b"0400" | b"0401" | b"0402" => 0x3e,
        _ => return None,
    };
    let has_position = if version < b"0300" {
        bytes[4..].first()
    } else {
        bytes.get(7)
    };
    if has_position != Some(&1) {
        return None;
    }
    let note = Block {
        data: bytes,
        is_little: block.is_little,
    };
    let at = |index: usize| Some(note.number(start + index * 2, 2)? as f32);
    let image = [at(0)?, at(1)?];
    let part = |across, down| Some([at(across)? / image[0], at(down)? / image[1]]);
    let position = part(2, 3)?;
    if position == [0.0; 2] {
        return None;
    }
    let size = part(4, 5).filter(|size| size[0] > 0.0 && size[1] > 0.0);
    let mode = match bytes.get(5)? {
        192 => Some("Pinpoint"),
        193 => Some("Single point"),
        194 | 204..=206 => Some("Dynamic area"),
        1 | 200 => Some("Normal area"),
        2 | 195 | 196 | 201 | 208 => Some("Wide area"),
        197 => Some("Automatic"),
        198 => Some("Automatic, people"),
        199 => Some("Automatic, animals"),
        3 | 202 => Some("Face detection"),
        4 | 203 => Some("Subject tracking"),
        207 => Some("3D tracking"),
        _ => None,
    };
    Some(FocusInfo {
        mode: mode.map(str::to_string),
        ..single(position, size)
    })
}

fn olympus(block: Block, directory: usize) -> Option<FocusInfo> {
    const LARGEST: f32 = 255.0;
    let settings = block.find(directory, 0x2020)?;
    // Newer cameras store the position of the directory, older ones the directory itself.
    let settings = if settings.count == 1 {
        settings.whole(0)?
    } else {
        settings.start
    };
    if let Some(areas) = block.find(settings, 0x0304) {
        let corners = (0..areas.count.min(64)).filter_map(|index| areas.whole(index));
        let areas: Vec<_> = corners
            .filter(|corners| *corners != 0)
            .map(|corners| {
                let side = |shift: usize| (corners >> shift & 0xff) as f32 / LARGEST;
                let [left, top, right, bottom] = [side(24), side(16), side(8), side(0)];
                FocusArea {
                    center: [(left + right) / 2.0, (top + bottom) / 2.0],
                    size: Some([right - left, bottom - top]),
                    is_primary: true,
                }
            })
            .collect();
        if !areas.is_empty() {
            return Some(FocusInfo {
                areas,
                ..FocusInfo::default()
            });
        }
    }
    let point = block.find(settings, 0x0305)?;
    Some(single([point.decimal(1)?, point.decimal(2)?], None))
}

fn panasonic(block: Block, directory: usize) -> Option<FocusInfo> {
    let position = block.find(directory, 0x4d)?;
    Some(single([position.decimal(0)?, position.decimal(1)?], None))
}

/// How many stops brighter than white an iPhone photo can get, from the notes of the camera.
///
/// Apple describes the formula in "Applying Apple HDR effect to your photos". Later phones write
/// the result next to the map instead.
pub(crate) fn apple_brightness(exif: &[u8]) -> Option<f32> {
    let exif = Exif::new(exif)?;
    let note = exif.block.find(exif.details, 0x927c)?.bytes();
    let block = Block {
        data: note.strip_prefix(b"Apple iOS\0").and(Some(note))?,
        is_little: note.get(12..14)? == b"II",
    };
    let value = |tag| {
        let value = block.find(14, tag)?;
        let part = |offset| Some(block.number(value.start + offset, 4)? as u32 as i32);
        let (above, below) = (part(0)?, part(4)?);
        (value.kind == 10 && below != 0).then_some(above as f32 / below as f32)
    };
    let (headroom, gain) = (value(0x21)?, value(0x30).unwrap_or(0.0));
    let stops = match (headroom < 1.0, gain <= 0.01) {
        (true, true) => 1.8 - 20.0 * gain,
        (true, false) => 1.601 - 0.101 * gain,
        (false, true) => 3.0 - 70.0 * gain,
        (false, false) => 2.303 - 0.303 * gain,
    };
    (stops > 0.0).then_some(stops)
}

/// Read where the camera focused. `size` is that of the pixels in the file, before turning them
/// upright. The result is for the upright photo.
pub(crate) fn read_focus(exif: &[u8], orientation: Orientation, size: [u32; 2]) -> FocusInfo {
    let Some(exif) = Exif::new(exif) else {
        return FocusInfo::default();
    };
    let mut info = exif.maker_note().unwrap_or_default();
    if info.areas.is_empty()
        && let Some(subject) = exif.subject_area()
    {
        info.areas = subject.areas;
    }
    let is_real = |distance: &f32| distance.is_finite() && *distance > 0.0;
    info.distance = (exif.subject_distance().filter(is_real)).or(info.distance);
    if !exif.is_whole(size.map(|side| side as f32)) {
        info.areas.clear();
    }
    // Damaged values, and those for another size of the photo.
    info.areas.retain(|area| {
        let is_inside = area.center.iter().all(|value| (0.0..=1.0).contains(value));
        let is_area = |size: [f32; 2]| size.iter().all(|side| *side > 0.0 && *side <= 1.0);
        is_inside && area.size.is_none_or(is_area)
    });
    for area in &mut info.areas {
        area.center = orientation.from_sensor(area.center);
        if !orientation.keeps_sides() {
            area.size = area.size.map(|[width, height]| [height, width]);
        }
    }
    // Something must be the main area.
    if info.areas.iter().all(|area| !area.is_primary) {
        info.areas
            .iter_mut()
            .for_each(|area| area.is_primary = true);
    }
    info
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHORT: u16 = 3;
    const LONG: u16 = 4;
    const RATIONAL: u16 = 5;
    const BYTES: u16 = 7;

    /// A directory in little-endian order that will be at `start`. Returns it with its values.
    fn directory(start: usize, entries: &[(u16, u16, Vec<u8>)]) -> Vec<u8> {
        let mut values_at = start + 2 + entries.len() * 12 + 4;
        let mut directory = (entries.len() as u16).to_le_bytes().to_vec();
        let mut values = Vec::new();
        for (tag, kind, value) in entries {
            let count = value.len() / size_of_kind(usize::from(*kind)).unwrap();
            directory.extend(tag.to_le_bytes());
            directory.extend(kind.to_le_bytes());
            directory.extend((count as u32).to_le_bytes());
            if value.len() <= 4 {
                directory.extend(value);
                directory.resize(directory.len() + 4 - value.len(), 0);
            } else {
                directory.extend((values_at as u32).to_le_bytes());
                values_at += value.len();
                values.extend(value);
            }
        }
        directory.extend([0; 4]);
        [directory, values].concat()
    }

    fn words(words: &[i32]) -> Vec<u8> {
        let bytes = words.iter().map(|word| (*word as u16).to_le_bytes());
        bytes.flatten().collect()
    }

    fn longs(longs: &[u32]) -> Vec<u8> {
        longs.iter().flat_map(|long| long.to_le_bytes()).collect()
    }

    /// EXIF data of a camera. `note` gets the position where the notes will be.
    fn exif(
        maker: &str,
        model: &str,
        details: &[Entry],
        note: impl Fn(usize) -> Vec<u8>,
    ) -> Vec<u8> {
        const DETAILS: usize = 200;
        const NOTE: usize = 600;
        let main = [
            (0x010f, 2, format!("{maker}\0").into_bytes()),
            (0x0110, 2, format!("{model}\0").into_bytes()),
            (0x8769, LONG, longs(&[DETAILS as u32])),
        ];
        let mut data = [&b"II\x2a\0\x08\0\0\0"[..], &directory(8, &main)].concat();
        data.resize(DETAILS, 0);
        let note = note(NOTE);
        let mut details = details.to_vec();
        // Its position is known, so that its values can refer to it.
        let entry = details.len();
        details.push((0x927c, BYTES, vec![0; note.len().max(5)]));
        let mut block = directory(DETAILS, &details);
        block[2 + entry * 12 + 8..][..4].copy_from_slice(&(NOTE as u32).to_le_bytes());
        data.extend(block);
        data.truncate(NOTE);
        data.resize(NOTE, 0);
        data.extend(note);
        data
    }

    type Entry = (u16, u16, Vec<u8>);

    fn size(width: i32, height: i32) -> Vec<Entry> {
        vec![
            (0xa002, SHORT, words(&[width])),
            (0xa003, SHORT, words(&[height])),
        ]
    }

    fn read(exif: &[u8]) -> FocusInfo {
        read_focus(exif, Orientation::new(1), [6000, 4000])
    }

    #[track_caller]
    fn assert_area(area: &FocusArea, center: [f32; 2], size: Option<[f32; 2]>) {
        let is_near = |a: [f32; 2], b: [f32; 2]| (0..2).all(|i| (a[i] - b[i]).abs() < 1e-3);
        assert!(is_near(area.center, center), "{area:?}");
        match (area.size, size) {
            (None, None) => {}
            (Some(a), Some(b)) if is_near(a, b) => {}
            _ => panic!("{area:?}"),
        }
    }

    /// Two of three points are in focus, and the second one was selected.
    fn canon_note(start: usize) -> Vec<u8> {
        let mut points = vec![0, 2, 3, 3, 6000, 4000, 6000, 4000];
        points.extend([600, 600, 600, 400, 400, 400]);
        points.extend([-1500, 0, 1500, 1000, 0, 1000]);
        points.extend([0b110, 0b100]);
        let mut shot = vec![0; 34];
        (shot[19], shot[20]) = (310, 290);
        directory(
            start,
            &[(0x04, SHORT, words(&shot)), (0x26, SHORT, words(&points))],
        )
    }

    #[test]
    fn test_canon() {
        let info = read(&exif("Canon", "Canon EOS R5", &[], canon_note));
        assert_eq!(info.mode.as_deref(), Some("Single point"));
        assert_eq!(info.distance, Some(3.0));
        assert_eq!(info.areas.len(), 2);
        assert_area(&info.areas[0], [0.5, 0.5], Some([0.1, 0.1]));
        assert!(!info.areas[0].is_primary);
        // Up is positive.
        assert_area(&info.areas[1], [0.75, 0.25], Some([0.1, 0.1]));
        assert!(info.areas[1].is_primary);

        // Down is positive, and the selection is not known.
        let info = read(&exif("Canon", "Canon PowerShot G1", &[], canon_note));
        assert_area(&info.areas[1], [0.75, 0.75], Some([0.1, 0.1]));
        assert!(info.areas.iter().all(|area| area.is_primary));

        let older = |start| {
            let points = [
                2, 2, 3000, 2000, 3000, 2000, 300, 200, -750, 750, 0, 0, 0b10,
            ];
            directory(start, &[(0x12, SHORT, words(&points))])
        };
        let info = read(&exif("Canon", "Canon EOS 350D", &[], older));
        assert_eq!(info.areas.len(), 1);
        assert_area(&info.areas[0], [0.75, 0.5], Some([0.1, 0.1]));
    }

    #[test]
    fn test_sony() {
        let note = |position: [i32; 2], frame: [i32; 3]| {
            exif("SONY", "ILCE-7M4", &[], move |start| {
                let location = [6000, 4000, position[0], position[1]];
                let entries = [
                    (0x201c, 1, vec![3]),
                    (0x2027, SHORT, words(&location)),
                    (0x2037, SHORT, words(&frame)),
                ];
                [&b"SONY DSC \0\0\0"[..], &directory(start + 12, &entries)].concat()
            })
        };
        let info = read(&note([1500, 3000], [300, 200, 257]));
        assert_eq!(info.mode.as_deref(), Some("Flexible spot"));
        assert_area(&info.areas[0], [0.25, 0.75], Some([0.05, 0.05]));
        let info = read(&note([1500, 3000], [0; 3]));
        assert_area(&info.areas[0], [0.25, 0.75], None);
        // The camera uses the middle if it does not know better.
        assert_eq!(read(&note([3000, 2000], [0; 3])), FocusInfo::default());
    }

    fn nikon_note(version: &[u8; 4], start: usize, position: [i32; 2]) -> Vec<u8> {
        let mut info = vec![0; 100];
        info[..4].copy_from_slice(version);
        (info[4], info[5], info[7]) = (1, 193, 1);
        let values = words(&[6000, 4000, position[0], position[1], 300, 200]);
        info[start..start + values.len()].copy_from_slice(&values);
        let block = [
            &b"II\x2a\0\x08\0\0\0"[..],
            &directory(8, &[(0xb7, BYTES, info)]),
        ];
        [&b"Nikon\0\x02\x11\0\0"[..], &block.concat()].concat()
    }

    #[test]
    fn test_nikon() {
        for (version, start) in [
            (b"0100", 0x10),
            (b"0101", 0x46),
            (b"0300", 0x2a),
            (b"0400", 0x3e),
        ] {
            let note = |position| nikon_note(version, start, position);
            let info = read(&exif("NIKON", "NIKON Z 8", &[], |_| note([1500, 3000])));
            assert_eq!(info.mode.as_deref(), Some("Single point"), "{version:?}");
            assert_area(&info.areas[0], [0.25, 0.75], Some([0.05, 0.05]));
            let without = exif("NIKON", "NIKON Z 8", &[], |_| note([0, 0]));
            assert_eq!(read(&without), FocusInfo::default());
        }
    }

    #[test]
    fn test_olympus() {
        let note = |areas: u32| {
            exif("OLYMPUS", "E-M1", &[], move |_| {
                let point: Vec<u32> = [[0, 0], [1, 4], [3, 4], [1, 4], [3, 4]].concat();
                let entries = [
                    (0x0304, LONG, longs(&[areas, 0])),
                    (0x0305, RATIONAL, longs(&point)),
                ];
                let main = directory(12, &[(0x2020, 13, longs(&[60]))]);
                let mut note = [&b"OLYMPUS\0II\x03\0"[..], &main].concat();
                note.resize(60, 0);
                [note, directory(60, &entries)].concat()
            })
        };
        let info = read(&note(0x3300_6633));
        assert_area(&info.areas[0], [0.3, 0.1], Some([0.2, 0.2]));
        assert_area(&read(&note(0)).areas[0], [0.25, 0.75], None);
    }

    #[test]
    fn test_other_notes() {
        let panasonic = |start| {
            let position = (0x4d, RATIONAL, longs(&[1, 4, 3, 4]));
            [&b"Panasonic\0\0\0"[..], &directory(start + 12, &[position])].concat()
        };
        let info = read(&exif("Panasonic", "DC-S5", &[], panasonic));
        assert_area(&info.areas[0], [0.25, 0.75], None);

        let fujifilm = |_| {
            let position = (0x1023, SHORT, words(&[1500, 3000]));
            [&b"FUJIFILM\x0c\0\0\0"[..], &directory(12, &[position])].concat()
        };
        let info = read(&exif("FUJIFILM", "X-T5", &size(6000, 4000), fujifilm));
        assert_area(&info.areas[0], [0.25, 0.75], None);
    }

    #[test]
    fn test_subject_area_of_turned_and_changed_photos() {
        let mut details = size(6000, 4000);
        details.insert(0, (0x9214, SHORT, words(&[1500, 1000, 600, 800])));
        details.insert(0, (0x9206, RATIONAL, longs(&[5, 2])));
        let phone = exif("Apple", "iPhone 6", &details, |_| Vec::new());
        let info = read(&phone);
        assert_eq!(info.distance, Some(2.5));
        assert_area(&info.areas[0], [0.25, 0.25], Some([0.1, 0.2]));

        // Held upright, the left of the sensor is at the top of the photo.
        let info = read_focus(&phone, Orientation::new(6), [6000, 4000]);
        assert_area(&info.areas[0], [0.75, 0.25], Some([0.2, 0.1]));

        // A smaller copy has the same shape. Others were cropped or turned.
        let areas = |size| read_focus(&phone, Orientation::new(1), size).areas.len();
        assert_eq!(areas([600, 400]), 1);
        assert_eq!(areas([6000, 3000]), 0);
        assert_eq!(areas([4000, 6000]), 0);
    }

    #[test]
    fn test_damaged_data_is_ignored() {
        let mut example = exif("Canon", "Canon EOS R5", &size(6000, 4000), canon_note);
        assert_eq!(read(&[]), FocusInfo::default());
        for length in 0..example.len() {
            read(&example[..length]);
        }
        for position in 0..example.len() {
            for value in [0, 0x7f, 0xff] {
                let before = std::mem::replace(&mut example[position], value);
                let areas = read(&example).areas;
                let is_inside =
                    |area: &FocusArea| area.center.iter().all(|v| *v >= 0.0 && *v <= 1.0);
                assert!(areas.iter().all(is_inside), "{position}");
                example[position] = before;
            }
        }
    }

    #[test]
    fn test_apple_brightness() {
        let stops = |entries: &[(u16, [i32; 2])]| {
            let note = |_| {
                let entries: Vec<_> = entries
                    .iter()
                    .map(|(tag, [above, below])| (*tag, 10, longs(&[*above as u32, *below as u32])))
                    .collect();
                [&b"Apple iOS\0\0\x01II"[..], &directory(14, &entries)].concat()
            };
            apple_brightness(&exif("Apple", "iPhone", &size(4032, 3024), note))
        };
        // Photos of an iPhone 13 and 15, whose brightness other software knows.
        let near = |stops: Option<f32>, factor: f32| {
            let actual = stops.unwrap().exp2();
            assert!((actual - factor).abs() < 1e-3, "{actual}, {factor}");
        };
        near(stops(&[(0x21, [784, 1000])]), 3.482_202);
        near(
            stops(&[(0x21, [101, 100]), (0x30, [1_300_573, 1_000_000])]),
            3.755_272,
        );
        near(stops(&[(0x21, [1, 2]), (0x30, [1, 1])]), 1.5_f32.exp2());
        near(stops(&[(0x21, [2, 1]), (0x30, [0, 1])]), 8.0);
        assert_eq!(stops(&[]), None);
        assert_eq!(stops(&[(0x21, [1, 0])]), None);
        assert_eq!(apple_brightness(b"damaged"), None);
    }
}
