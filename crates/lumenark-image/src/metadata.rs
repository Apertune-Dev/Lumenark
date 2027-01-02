//! Metadata that is copied from a photo to its exports.

use std::fs::File;
use std::io::{BufReader, Cursor, Read, Seek};
use std::path::Path;

use chrono::{NaiveDate, NaiveDateTime};
use image::ImageDecoder;
use image::metadata::Orientation as FileOrientation;
use lumenark_core::{
    CaptureTimeDetails, CaptureTimeProvenance, FocusInfo, LensProfile, MetadataParts, Position,
    format_utc_offset, is_same_location, parse_utc_offset,
};

use crate::lens::Shot;

/// The largest EXIF block that fits into a JPEG segment with its headers.
const MAX_JPEG_EXIF: usize = 65535 - 2 - 6;

/// Metadata of a photo that belongs into exported copies as well.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Metadata {
    /// Camera, lens, date, position, and more. Describes an upright photo
    /// without a preview image.
    exif: Option<Vec<u8>>,
    orientation: Orientation,
    /// Complete XMP for an export. Not the one of the photo, which could be outdated.
    xmp: Option<String>,
    /// Not written to exports, which can be cropped.
    focus: FocusInfo,
    /// Not written to exports, where the lens may be corrected already.
    lens_profile: Option<LensProfile>,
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
            xmp: None,
            focus: FocusInfo::default(),
            lens_profile: None,
        }
    }

    /// How the camera was held.
    pub fn orientation(&self) -> Orientation {
        self.orientation
    }

    /// Add where the camera focused.
    pub(crate) fn with_focus(mut self, focus: FocusInfo) -> Self {
        self.focus = focus;
        self
    }

    /// Where the camera focused.
    pub fn focus(&self) -> &FocusInfo {
        &self.focus
    }

    /// Add how to correct the lens.
    pub(crate) fn with_lens_profile(mut self, profile: Option<LensProfile>) -> Self {
        self.lens_profile = profile;
        self
    }

    /// How to correct the lens, as the camera stored it.
    pub fn lens_profile(&self) -> Option<&LensProfile> {
        self.lens_profile.as_ref()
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

    pub(crate) fn xmp(&self) -> Option<Vec<u8>> {
        self.xmp.clone().map(String::into_bytes)
    }

    /// Metadata for an export with the chosen parts.
    ///
    /// EXIF data that contradicts `current` is left out, except for dates, which are replaced. `xmp` contains the current values.
    pub fn for_export(
        &self,
        parts: MetadataParts,
        current: &ExifInfo,
        xmp: Option<String>,
    ) -> Self {
        let mut result = self.clone();
        result.xmp = xmp;
        result.exif = self.exif.clone().and_then(without_blocks);
        if let Some(exif) = &mut result.exif
            && !current.capture_time_is_estimated
            && let Some(time) = current.captured_at
            && ExifInfo::read(exif.clone()).is_outdated(Kind::Time, current)
        {
            replace_time(
                exif,
                time,
                current
                    .capture_time_details
                    .as_ref()
                    .and_then(|details| details.offset_seconds),
            );
        }
        let Some(exif) = &result.exif else {
            return result;
        };
        let stored = ExifInfo::read(exif.clone());
        let is_kept = |tag| {
            let kind = kind_of(tag);
            let is_chosen = match kind {
                Kind::Camera => parts.camera,
                Kind::Time => parts.camera && !current.capture_time_is_estimated,
                Kind::Title | Kind::Description => parts.description,
                Kind::Copyright | Kind::Creator => parts.copyright,
                Kind::Keywords => parts.keywords,
                Kind::Rating => parts.rating,
                Kind::Location => parts.location,
            };
            is_chosen && !stored.is_outdated(kind, current) && !BLOCKS.contains(&tag.number())
        };
        let is_complete = result.fields().iter().all(|field| is_kept(field.tag));
        // Writing the data again would damage the notes of the manufacturer, which can also
        // contain anything.
        // Comments live in XMP only. They must not make an otherwise complete EXIF
        // selection look partial and cause MakerNote data to be discarded.
        let has_everything = MetadataParts {
            comments: true,
            edits: false,
            ..parts
        } == MetadataParts::ALL;
        if !is_complete || !has_everything {
            let is_kept = |tag| tag != exif::Tag::MakerNote && is_kept(tag);
            result.exif = exif::Reader::new()
                .read_raw(exif.clone())
                .ok()
                .filter(|exif| exif.fields().any(|field| is_kept(field.tag)))
                .and_then(|exif| rewrite(&exif, is_kept));
        }
        result
    }

    /// State whether the colors are sRGB. Anything else is only described by a profile.
    pub(crate) fn with_color_space(&self, is_srgb: bool) -> Self {
        let mut result = self.clone();
        if let Some(exif) = &mut result.exif {
            let value = if is_srgb { 1 } else { u16::MAX };
            // The value is missing in many files, and optional.
            let _ = replace_color_space(exif, value);
        }
        result
    }

    /// The camera, the lens, and where the photo was taken.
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
        // GPS coordinates are rationals of degrees, minutes, and seconds.
        let degrees = |tag, direction, negative| {
            let exif::Value::Rational(values) = &find(tag)?.value else {
                return None;
            };
            let units = values.iter().zip([1.0, 60.0, 3600.0]);
            let value: f64 = units.map(|(value, unit)| value.to_f64() / unit).sum();
            let is_negative = text(direction)?.eq_ignore_ascii_case(negative);
            Some(if is_negative { -value } else { value })
        };
        let position = degrees(exif::Tag::GPSLatitude, exif::Tag::GPSLatitudeRef, "S")
            .zip(degrees(
                exif::Tag::GPSLongitude,
                exif::Tag::GPSLongitudeRef,
                "W",
            ))
            .and_then(|(latitude, longitude)| Position::new(latitude, longitude));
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
            position,
        }
    }

    /// The lens in the internal data of Canon, Nikon, and Panasonic, whose cameras often store it only
    /// there. `None` if there is none, or if it is damaged.
    fn maker_note_lens(&self) -> Option<String> {
        const CANON_LENS: u16 = 0x95;
        const NIKON_LENS: u16 = 0x84;
        const NIKON_HEADER: usize = 10;
        const PANASONIC_LENS: u16 = 0x51;
        const PANASONIC_HEADER: &[u8] = b"Panasonic\0\0\0";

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
        let text = |directory, tag| {
            let lens = entry(exif, directory, tag)?;
            let length = number(exif, lens + 4, 4)?;
            let text = number(exif, lens + 8, 4)?;
            let text = exif.get(text..text.checked_add(length)?)?;
            let text = String::from_utf8_lossy(text.split(|byte| *byte == 0).next()?);
            Some(text.trim().to_string())
        };
        if exif.get(start..)?.starts_with(PANASONIC_HEADER) {
            // Cameras whose lens cannot be changed write "N/A".
            return text(start + PANASONIC_HEADER.len(), PANASONIC_LENS)
                .filter(|lens| lens.contains(|c: char| c.is_ascii_digit()));
        }
        // Other manufacturers can use the same number for something else.
        text(start, CANON_LENS).filter(|lens| lens.contains("mm"))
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

/// Tags of RAW files with metadata in other formats: XMP, IPTC, and resources of Photoshop.
/// They can contain anything, and older values than the catalog.
const BLOCKS: [u16; 3] = [700, 0x83bb, 0x8649];

/// Remove [`BLOCKS`] without moving anything else, because the notes of the manufacturer refer
/// to positions. `None` if the data is damaged.
fn without_blocks(mut exif: Vec<u8>) -> Option<Vec<u8>> {
    const ENTRY: usize = 12;
    let is_little = exif.starts_with(b"II");
    let number = |data: &[u8], position: usize, length: usize| {
        let bytes = data.get(position..position.checked_add(length)?)?;
        let add = |number: usize, byte: &u8| number << 8 | usize::from(*byte);
        Some(if is_little {
            bytes.iter().rev().fold(0, add)
        } else {
            bytes.iter().fold(0, add)
        })
    };
    let start = number(&exif, 4, 4)?;
    let count = number(&exif, start, 2)?;
    let mut position = start + 2;
    // The position of the next directory follows the entries.
    let mut end = position + count * ENTRY + 4;
    exif.get(position..end)?;
    let mut left = count;
    while position + ENTRY < end {
        let tag = number(&exif, position, 2)?;
        if !BLOCKS.iter().any(|block| usize::from(*block) == tag) {
            position += ENTRY;
            continue;
        }
        let size = match number(&exif, position + 2, 2)? {
            1 | 2 | 6 | 7 => 1,
            3 | 8 => 2,
            4 | 9 | 11 | 13 => 4,
            _ => 8,
        };
        let length = number(&exif, position + 4, 4)?.checked_mul(size)?;
        if length > 4 {
            let content = number(&exif, position + 8, 4)?;
            exif.get_mut(content..content.checked_add(length)?)?.fill(0);
        }
        exif.copy_within(position + ENTRY..end, position);
        exif[end - ENTRY..end].fill(0);
        end -= ENTRY;
        left -= 1;
    }
    let left = u16::try_from(left).ok()?;
    exif[start..start + 2].copy_from_slice(&if is_little {
        left.to_le_bytes()
    } else {
        left.to_be_bytes()
    });
    Some(exif)
}

/// What EXIF data and the catalog both describe.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ExifInfo {
    pub captured_at: Option<NaiveDateTime>,
    /// Offset and original lexical value associated with `captured_at`.
    pub capture_time_details: Option<CaptureTimeDetails>,
    /// Whether export should carry the value as estimated XMP rather than EXIF capture time.
    pub capture_time_is_estimated: bool,
    pub camera_maker: Option<String>,
    pub camera: Option<String>,
    /// Latitude and longitude in degrees.
    pub location: Option<[f64; 2]>,
    /// Only Windows stores one.
    pub title: Option<String>,
    pub creator: Option<String>,
    pub copyright: Option<String>,
    pub description: Option<String>,
    pub rating: Option<u8>,
    pub iso: Option<f32>,
}

impl ExifInfo {
    pub(crate) fn read(exif: Vec<u8>) -> Self {
        let Ok(exif) = exif::Reader::new().read_raw(exif) else {
            return Self::default();
        };
        let find = |tag| Some(&exif.get_field(tag, exif::In::PRIMARY)?.value);
        let text = |tag| {
            let exif::Value::Ascii(texts) = find(tag)? else {
                return None;
            };
            let text = String::from_utf8_lossy(texts.first()?);
            let text = text.trim_matches(|c: char| c.is_whitespace() || c == '\0');
            (!text.is_empty()).then(|| text.to_string())
        };
        // The names of Windows are in UTF-16.
        let wide_text = |tag| {
            let exif::Value::Byte(bytes) = find(tag)? else {
                return None;
            };
            let (units, _) = bytes.as_chunks();
            let units: Vec<_> = units.iter().copied().map(u16::from_le_bytes).collect();
            let text = String::from_utf16_lossy(&units);
            let text = text.trim_matches(|c: char| c.is_whitespace() || c == '\0');
            (!text.is_empty()).then(|| text.to_string())
        };
        let degrees = |tag, direction, negative| {
            let exif::Value::Rational(values) = find(tag)? else {
                return None;
            };
            let units = values.iter().zip([1.0, 60.0, 3600.0]);
            let value: f64 = units.map(|(value, unit)| value.to_f64() / unit).sum();
            let is_negative = text(direction)?.eq_ignore_ascii_case(negative);
            Some(if is_negative { -value } else { value })
        };
        let latitude = degrees(exif::Tag::GPSLatitude, exif::Tag::GPSLatitudeRef, "S");
        let longitude = degrees(exif::Tag::GPSLongitude, exif::Tag::GPSLongitudeRef, "W");
        // Cameras without a signal write zeros, or fractions of zero.
        let is_real = |[latitude, longitude]: &[f64; 2]| {
            latitude.abs() <= 90.0
                && longitude.abs() <= 180.0
                && (*latitude != 0.0 || *longitude != 0.0)
        };
        let location = latitude.zip(longitude).map(|(a, b)| [a, b]);
        let capture = capture_time(&exif);
        let captured_at = capture.as_ref().map(|capture| capture.local);
        let capture_time_details = capture.map(|capture| {
            CaptureTimeDetails::from_source(
                capture.local,
                true,
                capture.offset_seconds,
                None,
                CaptureTimeProvenance::Exif,
                capture.raw,
            )
        });
        Self {
            camera_maker: text(exif::Tag::Make),
            camera: text(exif::Tag::Model),
            location: location.filter(is_real),
            title: wide_text(TITLE),
            creator: text(exif::Tag::Artist),
            copyright: text(exif::Tag::Copyright),
            description: text(exif::Tag::ImageDescription),
            rating: find(RATING).and_then(|value| u8::try_from(value.get_uint(0)?).ok()),
            captured_at,
            capture_time_details,
            capture_time_is_estimated: false,
            iso: find(exif::Tag::PhotographicSensitivity)
                .and_then(|value| Some(value.get_uint(0)? as f32))
                .filter(|iso| *iso > 0.0),
        }
    }

    /// Whether `current` has another value of a kind.
    fn is_outdated(&self, kind: Kind, current: &Self) -> bool {
        let differs = |old: &Option<String>, new: &Option<String>| new.is_some() && old != new;
        match kind {
            Kind::Title => differs(&self.title, &current.title),
            Kind::Creator => differs(&self.creator, &current.creator),
            Kind::Copyright => differs(&self.copyright, &current.copyright),
            Kind::Description => differs(&self.description, &current.description),
            Kind::Rating => current.rating.is_some() && self.rating != current.rating,
            Kind::Location => current.location.is_some_and(|new| {
                let old = self.location;
                old.is_none_or(|old| !is_same_location(old, new))
            }),
            Kind::Time => {
                let seconds = |time: NaiveDateTime| time.and_utc().timestamp();
                let new = current.captured_at.map(seconds);
                let time_changed = new.is_some() && self.captured_at.map(seconds) != new;
                let offset_changed = new.is_some()
                    && current.capture_time_details.as_ref().is_some_and(|new| {
                        self.capture_time_details
                            .as_ref()
                            .and_then(|old| old.offset_seconds)
                            != new.offset_seconds
                    });
                time_changed || offset_changed
            }
            Kind::Camera | Kind::Keywords => false,
        }
    }
}

/// The rating of Windows, which `exif` does not know.
const RATING: exif::Tag = exif::Tag(exif::Context::Tiff, 0x4746);
const TITLE: exif::Tag = exif::Tag(exif::Context::Tiff, 0x9c9b);

/// What a value describes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Camera,
    /// When the photo was taken.
    Time,
    Title,
    Description,
    Copyright,
    Creator,
    Keywords,
    Rating,
    Location,
}

fn kind_of(tag: exif::Tag) -> Kind {
    match (tag.context(), tag.number()) {
        (exif::Context::Gps, _) => Kind::Location,
        // Dates, their fractions, and their time zones.
        (_, 0x0132 | 0x9003 | 0x9004 | 0x9010..=0x9012 | 0x9290..=0x9292) => Kind::Time,
        // The last ones are the names of the camera's owner and of Windows.
        (_, 0x013b | 0xa430 | 0x9c9d) => Kind::Creator,
        (_, 0x8298) => Kind::Copyright,
        (_, 0x9c9b) => Kind::Title,
        // Image description, user comment, and comment and subject of Windows.
        (_, 0x010e | 0x9286 | 0x9c9c | 0x9c9f) => Kind::Description,
        (_, 0x9c9e) => Kind::Keywords,
        (_, 0x4746 | 0x4749) => Kind::Rating,
        _ => Kind::Camera,
    }
}

/// Read EXIF data of the file at `path`, which `decoder` has opened. Damaged data counts as
/// missing, because it must not prevent opening the photo.
pub(crate) fn read_exif(decoder: &mut impl ImageDecoder, path: &Path) -> Option<Vec<u8>> {
    let exif = decoder.exif_metadata().ok().flatten();
    exif.or_else(|| tiff_exif(path))
}

/// The orientation in raw EXIF data. Damaged or missing data counts as upright.
pub(crate) fn orientation_from_exif(exif: Option<&[u8]>) -> FileOrientation {
    let value = exif.and_then(|bytes| {
        let reader = exif::Reader::new()
            .read_from_container(&mut Cursor::new(bytes))
            .ok()?;
        reader
            .get_field(exif::Tag::Orientation, exif::In::PRIMARY)
            .and_then(|field| field.value.get_uint(0))
            .and_then(|value| u8::try_from(value).ok())
    });
    value
        .and_then(FileOrientation::from_exif)
        .unwrap_or(FileOrientation::NoTransforms)
}

/// XMP of a TIFF file. The decoder of `image` refuses it if the image is smaller.
pub(crate) fn tiff_xmp(path: &Path) -> Option<Vec<u8>> {
    tiff_bytes(path, tiff::tags::Tag::Unknown(crate::tiff_file::XMP))
}

/// The color profile of a TIFF file. Those of printers can be larger than a small image, which the
/// decoder of `image` refuses as well.
pub(crate) fn tiff_profile(path: &Path) -> Option<Vec<u8>> {
    tiff_bytes(path, tiff::tags::Tag::IccProfile)
}

/// Whether the colors of a TIFF file are already multiplied with its transparency, which the decoder
/// does not tell.
pub(crate) fn has_premultiplied_tiff_colors(path: &Path) -> bool {
    const ASSOCIATED_ALPHA: u16 = 1;
    let Ok(file) = File::open(path) else {
        return false;
    };
    let decoder = tiff::decoder::Decoder::new(std::io::BufReader::new(file));
    let extra = decoder.and_then(|mut decoder| {
        let extra = decoder.get_tag(tiff::tags::Tag::ExtraSamples)?;
        extra.into_u16_vec()
    });
    extra.is_ok_and(|extra| extra.first() == Some(&ASSOCIATED_ALPHA))
}

fn tiff_bytes(path: &Path, tag: tiff::tags::Tag) -> Option<Vec<u8>> {
    /// In memory, where every byte needs much more space than in the file.
    const LIMIT: usize = 512 << 20;
    let mut limits = tiff::decoder::Limits::default();
    limits.ifd_value_size = LIMIT;
    let file = std::io::BufReader::new(File::open(path).ok()?);
    let mut decoder = tiff::decoder::Decoder::new(file).ok()?.with_limits(limits);
    decoder.get_tag(tag).ok()?.into_u8_vec().ok()
}

/// What the main directory says about the photo, and not about its pixels.
const DESCRIPTIONS: [exif::Tag; 7] = [
    exif::Tag::ImageDescription,
    exif::Tag::Make,
    exif::Tag::Model,
    exif::Tag::Software,
    exif::Tag::DateTime,
    exif::Tag::Artist,
    exif::Tag::Copyright,
];

/// EXIF data of a TIFF file, which the decoder does not return. `None` for other files.
///
/// It is spread over the file, so it is written again. This would damage the maker note.
fn tiff_exif(path: &Path) -> Option<Vec<u8>> {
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

/// What EXIF stored about the capture time.
struct ExifCaptureTime {
    local: NaiveDateTime,
    offset_seconds: Option<i32>,
    raw: String,
}

/// When a photo was taken, according to its EXIF data. `None` if this is missing or
/// not a real date, as with a camera whose clock was never set.
fn capture_time(exif: &exif::Exif) -> Option<ExifCaptureTime> {
    let ascii = |tag| {
        let field = exif.get_field(tag, exif::In::PRIMARY)?;
        let exif::Value::Ascii(texts) = &field.value else {
            return None;
        };
        let text = String::from_utf8_lossy(texts.first()?);
        Some(text.trim_matches('\0').to_string())
    };
    let read = |tag| {
        let raw = ascii(tag)?;
        let time = exif::DateTime::from_ascii(raw.as_bytes()).ok()?;
        let local = NaiveDate::from_ymd_opt(time.year.into(), time.month.into(), time.day.into())?
            .and_hms_opt(time.hour.into(), time.minute.into(), time.second.into())?;
        Some((local, raw))
    };
    let (local, date_raw, offset_tag) = read(exif::Tag::DateTimeOriginal)
        .map(|(local, raw)| (local, raw, exif::Tag::OffsetTimeOriginal))
        .or_else(|| {
            read(exif::Tag::DateTime).map(|(local, raw)| (local, raw, exif::Tag::OffsetTime))
        })?;
    let offset_raw = ascii(offset_tag);
    let offset_seconds = offset_raw.as_deref().and_then(parse_utc_offset);
    let raw = match offset_raw {
        Some(offset) if !offset.trim().is_empty() => format!("{date_raw} {offset}"),
        _ => date_raw,
    };
    Some(ExifCaptureTime {
        local,
        offset_seconds,
        raw,
    })
}

/// Replace all dates in place, and write the known numeric offset or state that it is unknown.
///
/// Damaged and missing dates stay as they are. Missing offset fields are not added, because moving
/// data would break manufacturer notes that refer to positions.
fn replace_time(exif: &mut [u8], time: NaiveDateTime, offset_seconds: Option<i32>) {
    let time = time.format("%Y:%m:%d %H:%M:%S").to_string();
    let offset = offset_seconds.and_then(format_utc_offset);
    // The standard describes this for unknown values.
    let unknown_zone = "   :  ";
    let Some(main) = number(exif, 4, 4) else {
        return;
    };
    let details = entry(exif, main, DETAILS).and_then(|entry| number(exif, entry + 8, 4));
    let mut replace = |directory: usize, tag: u16, text: &str| {
        let entry = entry(exif, directory, tag)?;
        let length = number(exif, entry + 4, 4)?;
        let start = number(exif, entry + 8, 4)?;
        // The text ends with a zero, which some applications do not write.
        if (text.len()..=text.len() + 1).contains(&length) {
            let old = exif.get_mut(start..start.checked_add(text.len())?)?;
            old.copy_from_slice(text.as_bytes());
        }
        Some(())
    };
    replace(main, 0x0132, &time);
    if let Some(details) = details {
        for tag in [0x9003, 0x9004] {
            replace(details, tag, &time);
        }
        for tag in 0x9010..=0x9012 {
            replace(details, tag, offset.as_deref().unwrap_or(unknown_zone));
        }
    }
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

/// The EXIF data of the `preview` in a RAW file instead of its `own`, if only that has the notes of the manufacturer.
/// Both cannot be combined, because moving the notes would damage them. So it is not used if something would get lost.
pub(crate) fn complete_exif(own: Option<Vec<u8>>, preview: Option<Vec<u8>>) -> Option<Vec<u8>> {
    let tags = |exif: &Option<Vec<u8>>| -> Vec<exif::Tag> {
        let exif = exif.clone().unwrap_or_default();
        let Ok(exif) = exif::Reader::new().read_raw(exif) else {
            return Vec::new();
        };
        let fields = exif.fields();
        // The other ones of the main directory describe how the pixels are stored.
        fields
            .filter(|field| field.ifd_num == exif::In::PRIMARY)
            .map(|field| field.tag)
            .filter(|tag| tag.context() != exif::Context::Tiff || DESCRIPTIONS.contains(tag))
            .collect()
    };
    let (own_tags, preview_tags) = (tags(&own), tags(&preview));
    let note = exif::Tag::MakerNote;
    let is_complete = own_tags.iter().all(|tag| preview_tags.contains(tag));
    if !own_tags.contains(&note) && preview_tags.contains(&note) && is_complete {
        preview
    } else {
        own
    }
}

/// State the size of the photo in EXIF data of its preview, which is often smaller.
pub(crate) fn replace_size(exif: &mut [u8], [width, height]: [u32; 2]) {
    // Both are missing in many files, and optional.
    let _ = replace_number(exif, exif::Tag::PixelXDimension, width);
    let _ = replace_number(exif, exif::Tag::PixelYDimension, height);
}

/// Where the main directory refers to the one with details about the photo.
const DETAILS: u16 = 0x8769;

/// Replace the value that tells whether the colors are sRGB. `None` if there is none.
fn replace_color_space(exif: &mut [u8], value: u16) -> Option<()> {
    replace_number(exif, exif::Tag::ColorSpace, value.into())
}

/// Replace a single whole number in the details about the photo. `None` if there is none, or if the new one does not fit.
fn replace_number(exif: &mut [u8], tag: exif::Tag, value: u32) -> Option<()> {
    const SHORT: usize = 3;
    const LONG: usize = 4;
    let pointer = entry(exif, number(exif, 4, 4)?, DETAILS)? + 8;
    let entry = entry(exif, number(exif, pointer, 4)?, tag.number())?;
    let is_little = exif.starts_with(b"II");
    let bytes = match number(exif, entry + 2, 2)? {
        SHORT if is_little => u16::try_from(value).ok()?.to_le_bytes().to_vec(),
        SHORT => u16::try_from(value).ok()?.to_be_bytes().to_vec(),
        LONG if is_little => value.to_le_bytes().to_vec(),
        LONG => value.to_be_bytes().to_vec(),
        _ => return None,
    };
    exif.get_mut(entry + 8..entry + 8 + bytes.len())?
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
            ExifInfo::read(exif).captured_at
        };
        let expected = NaiveDate::from_ymd_opt(2025, 3, 14).and_then(|d| d.and_hms_opt(19, 12, 5));
        assert_eq!(with_date(b"2025:03:14 19:12:05\0"), expected);
        assert_eq!(with_date(b"0000:00:00 00:00:00\0"), None);
        assert_eq!(with_date(b"                   \0"), None);
        assert_eq!(ExifInfo::read(Vec::new()).captured_at, None);
    }

    #[test]
    fn test_changed_time_is_replaced_without_moving_anything() {
        let text = |text: &str| exif::Value::Ascii(vec![text.as_bytes().to_vec()]);
        let fields = [
            (exif::Tag::DateTime, text("2025:03:14 19:12:05")),
            (exif::Tag::DateTimeOriginal, text("2025:03:14 19:12:05")),
            (exif::Tag::OffsetTimeOriginal, text("+02:00")),
            (exif::Tag::Model, text("Camera")),
            (exif::Tag::MakerNote, exif::Value::Undefined(vec![7; 40], 0)),
        ];
        let fields = fields.map(|(tag, value)| exif::Field {
            tag,
            ifd_num: exif::In::PRIMARY,
            value,
        });
        let mut writer = exif::experimental::Writer::new();
        fields.iter().for_each(|field| writer.push_field(field));
        let mut data = std::io::Cursor::new(Vec::new());
        writer.write(&mut data, true).unwrap();
        let metadata = Metadata::new(Some(data.into_inner()), Orientation(1));
        let stored = ExifInfo::read(metadata.exif().unwrap());
        let stored_details = stored.capture_time_details.unwrap();
        assert_eq!(stored_details.offset_seconds, Some(7_200));
        assert!(stored_details.original.unwrap().raw.contains("+02:00"));
        let day = NaiveDate::from_ymd_opt(2024, 12, 31).unwrap();
        let current = ExifInfo {
            captured_at: day.and_hms_opt(23, 59, 58),
            ..ExifInfo::default()
        };

        let export = metadata.for_export(MetadataParts::ALL, &current, None);
        let [old, new] = [&metadata, &export].map(|metadata| metadata.exif().unwrap());
        assert_eq!(old.len(), new.len());
        let value = |tag| {
            let field = export.fields().into_iter().find(|field| field.tag == tag);
            field.unwrap().display_value().to_string()
        };
        assert_eq!(value(exif::Tag::DateTime), "2024-12-31 23:59:58");
        assert_eq!(value(exif::Tag::DateTimeOriginal), "2024-12-31 23:59:58");
        assert!(!value(exif::Tag::OffsetTimeOriginal).contains('2'));
        assert_eq!(value(exif::Tag::Model), "\"Camera\"");
        assert!(
            export
                .fields()
                .iter()
                .any(|f| f.tag == exif::Tag::MakerNote)
        );
        let without_comments = MetadataParts {
            comments: false,
            ..MetadataParts::ALL
        };
        let export = metadata.for_export(without_comments, &current, None);
        assert!(
            export
                .fields()
                .iter()
                .any(|f| f.tag == exif::Tag::MakerNote),
            "the XMP-only Comments choice must not discard MakerNote data"
        );

        let mut details = CaptureTimeDetails::new(CaptureTimeProvenance::User);
        details.set_offset(Some(19_800));
        let known_offset = ExifInfo {
            captured_at: current.captured_at,
            capture_time_details: Some(details),
            ..ExifInfo::default()
        };
        let export = metadata.for_export(MetadataParts::ALL, &known_offset, None);
        let info = ExifInfo::read(export.exif().unwrap());
        assert_eq!(
            info.capture_time_details.unwrap().offset_seconds,
            Some(19_800)
        );

        let estimated = ExifInfo {
            captured_at: current.captured_at,
            capture_time_details: known_offset.capture_time_details.clone(),
            capture_time_is_estimated: true,
            ..ExifInfo::default()
        };
        let export = metadata.for_export(MetadataParts::ALL, &estimated, None);
        assert!(
            export
                .fields()
                .iter()
                .all(|field| kind_of(field.tag) != Kind::Time)
        );

        let without_camera = MetadataParts {
            camera: false,
            ..MetadataParts::ALL
        };
        let export = metadata.for_export(without_camera, &current, None);
        assert!(export.fields().is_empty());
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

    #[test]
    fn test_panasonic_stores_the_rest_in_the_preview() {
        // The main directory at 8 refers to the details at 26, and these to the values at 100.
        let exif = |details: &[[u8; 12]], values: &[u8]| {
            let mut exif = b"II\x2a\0\x08\0\0\0\x01\0".to_vec();
            exif.extend([0x69, 0x87, 4, 0, 1, 0, 0, 0, 26, 0, 0, 0, 0, 0, 0, 0]);
            exif.extend([details.len() as u8, 0]);
            exif.extend(details.as_flattened());
            exif.resize(100, 0);
            exif.extend(values);
            exif
        };
        let aperture = [0x9d, 0x82, 5, 0, 1, 0, 0, 0, 100, 0, 0, 0];
        let own = exif(&[aperture], &[28, 0, 0, 0, 10, 0, 0, 0]);
        let with_lens = |name: &[u8; 16]| {
            let iso = [0x27, 0x88, 3, 0, 1, 0, 0, 0, 0x80, 2, 0, 0];
            let note = [0x7c, 0x92, 7, 0, 46, 0, 0, 0, 100, 0, 0, 0];
            let width = [0x02, 0xa0, 3, 0, 1, 0, 0, 0, 0x80, 7, 0, 0];
            let height = [0x03, 0xa0, 4, 0, 1, 0, 0, 0, 0, 5, 0, 0];
            let mut notes = b"Panasonic\0\0\0\x01\0".to_vec();
            notes.extend([0x51, 0, 2, 0, 16, 0, 0, 0, 130, 0, 0, 0]);
            notes.resize(30, 0);
            notes.extend(name);
            notes.extend([0; 4]);
            notes.extend([28, 0, 0, 0, 10, 0, 0, 0]);
            let aperture = [0x9d, 0x82, 5, 0, 1, 0, 0, 0, 150, 0, 0, 0];
            exif(&[aperture, iso, note, width, height], &notes)
        };
        let preview = with_lens(b"LUMIX 14-140/F3\0");

        let complete = complete_exif(Some(own.clone()), Some(preview.clone()));
        let mut complete = complete.unwrap();
        replace_size(&mut complete, [5184, 3888]);
        let metadata = Metadata::with_exif(Some(complete));
        let shot = metadata.shot();
        assert_eq!(shot.aperture, Some(2.8));
        assert_eq!(shot.iso, Some(640.0));
        assert_eq!(shot.lens.as_deref(), Some("LUMIX 14-140/F3"));
        let fields = metadata.fields();
        let side = |tag| fields.iter().find(|f| f.tag == tag)?.value.get_uint(0);
        assert_eq!(side(exif::Tag::PixelXDimension), Some(5184));
        assert_eq!(side(exif::Tag::PixelYDimension), Some(3888));

        let fixed = Metadata::with_exif(Some(with_lens(b"N/A\0\0\0\0\0\0\0\0\0\0\0\0\0")));
        assert_eq!(fixed.shot().lens, None);

        // Nothing gets lost.
        for other in [None, Some(Vec::new()), Some(own.clone())] {
            assert_eq!(complete_exif(Some(own.clone()), other), Some(own.clone()));
        }
        let speed = [0x9a, 0x82, 5, 0, 1, 0, 0, 0, 100, 0, 0, 0];
        let faster = exif(&[speed, aperture], &[28, 0, 0, 0, 10, 0, 0, 0]);
        for other in [exif_with_gps(b'N', b'E'), faster] {
            let other = Some(other);
            assert_eq!(complete_exif(other.clone(), Some(preview.clone())), other);
        }
    }

    /// EXIF with a GPS IFD. `lat_ref` and `lon_ref` are "N"/"S" and "E"/"W".
    /// The coordinates are 48°30'18" and 2°15'36".
    fn exif_with_gps(lat_ref: u8, lon_ref: u8) -> Vec<u8> {
        let mut exif = b"MM\0\x2a\0\0\0\x08".to_vec();
        // IFD0 with one entry: the GPS pointer (tag 0x8825) to offset 26.
        exif.extend([0, 1]);
        exif.extend([0x88, 0x25, 0, 4, 0, 0, 0, 1, 0, 0, 0, 26]);
        exif.extend([0, 0, 0, 0]); // No next IFD.
        // GPS IFD at offset 26 with four entries.
        exif.extend([0, 4]);
        // GPSLatitudeRef (tag 1, ASCII, count 2, inline).
        exif.extend([0, 1, 0, 2, 0, 0, 0, 2, lat_ref, 0, 0, 0]);
        // GPSLatitude (tag 2, RATIONAL, count 3, data at offset 80).
        exif.extend([0, 2, 0, 5, 0, 0, 0, 3, 0, 0, 0, 80]);
        // GPSLongitudeRef (tag 3, ASCII, count 2, inline).
        exif.extend([0, 3, 0, 2, 0, 0, 0, 2, lon_ref, 0, 0, 0]);
        // GPSLongitude (tag 4, RATIONAL, count 3, data at offset 104).
        exif.extend([0, 4, 0, 5, 0, 0, 0, 3, 0, 0, 0, 104]);
        exif.extend([0, 0, 0, 0]); // No next IFD.
        // Latitude rationals at offset 80: 48/1, 30/1, 18/1.
        exif.extend([0, 0, 0, 48, 0, 0, 0, 1]);
        exif.extend([0, 0, 0, 30, 0, 0, 0, 1]);
        exif.extend([0, 0, 0, 18, 0, 0, 0, 1]);
        // Longitude rationals at offset 104: 2/1, 15/1, 36/1.
        exif.extend([0, 0, 0, 2, 0, 0, 0, 1]);
        exif.extend([0, 0, 0, 15, 0, 0, 0, 1]);
        exif.extend([0, 0, 0, 36, 0, 0, 0, 1]);
        exif
    }

    #[test]
    fn test_shot_gps_position() {
        // 48°30'18" N, 2°15'36" E = 48.505, 2.26
        let shot = Metadata::with_exif(Some(exif_with_gps(b'N', b'E'))).shot();
        let position = shot.position.expect("GPS position");
        assert!((position.latitude - 48.505).abs() < 1e-6);
        assert!((position.longitude - 2.26).abs() < 1e-6);

        // Southern and western hemispheres flip the sign.
        let shot = Metadata::with_exif(Some(exif_with_gps(b'S', b'W'))).shot();
        let position = shot.position.expect("GPS position");
        assert!((position.latitude - (-48.505)).abs() < 1e-6);
        assert!((position.longitude - (-2.26)).abs() < 1e-6);

        // Mixed hemispheres.
        let shot = Metadata::with_exif(Some(exif_with_gps(b'S', b'E'))).shot();
        let position = shot.position.expect("GPS position");
        assert!((position.latitude - (-48.505)).abs() < 1e-6);
        assert!((position.longitude - 2.26).abs() < 1e-6);

        // Without GPS tags, the position is missing.
        let shot = Metadata::with_exif(None).shot();
        assert_eq!(shot.position, None);
    }
}
