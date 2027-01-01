//! Reads the second image of JPEG, HEIC, and AVIF files with a high dynamic range, which tells how
//! much brighter each part of the photo is on a screen that can show it.
//!
//! Three formats are known: ISO 21496-1, Ultra HDR of Android, and the older one of iPhones.
//! [`hdr_file`](crate::hdr_file) writes the first two.

use half::f16;
use image::{DynamicImage, RgbImage};
use lumenark_heif::{GainMapFormat, HeifPhoto};
use roxmltree::{Document, Node};
use tracing::warn;

use crate::color::{Matrix, Rgb, decode, luminance, multiply};
use crate::embed_xmp::JPEG_HEADER;
use crate::focus::apple_brightness;
use crate::hdr_file::{GAIN_MAP, ISO_NAME};
use crate::linear_image::LinearImage;
use crate::profile::{FileProfile, IDENTITY};

const APPLE: &str = "http://ns.apple.com/HDRGainMap/1.0/";
const APPLE_KIND: &str = "urn:com:apple:photo:2020:aux:hdrgainmap";

/// How much brighter the parts of a photo are on a screen with a high dynamic range.
#[derive(Debug, Clone, PartialEq)]
pub struct GainMap {
    /// Factors for linear light in the working color space. It covers the whole upright photo,
    /// but usually has fewer pixels.
    pub(crate) factors: LinearImage,
    /// Stops above white at which a screen shows nothing of it, and all of it.
    range: [f32; 2],
}

impl GainMap {
    #[cfg(test)]
    pub(crate) fn new(factors: LinearImage, range: [f32; 2]) -> Self {
        Self { factors, range }
    }

    /// Find the map in a JPEG file. `None` if there is none, or if it cannot be used.
    ///
    /// `photo` is the ordinary photo and `profile` its color profile. `turn` makes images of the
    /// file upright.
    pub(crate) fn read(
        file: &[u8],
        exif: Option<&[u8]>,
        photo: &LinearImage,
        profile: Option<&FileProfile>,
        turn: impl Fn(&mut DynamicImage),
    ) -> Option<Self> {
        if !may_have_more_images(file) {
            return None;
        }
        let (image, format) = other_images(file)
            .into_iter()
            .find_map(|image| Some((image, Format::read(image, exif)?)))?;
        // Other profiles are only for maps that were made with the colors of the brighter photo.
        let own_profile = if format.uses_own_colors {
            segments(image).0.iter().find_map(|(marker, content)| {
                let profile = content.strip_prefix(b"ICC_PROFILE\0")?.get(2..)?;
                (*marker == 0xe2).then(|| FileProfile::parse(profile))?
            })
        } else {
            None
        };
        let mut map = image::load_from_memory(image)
            .inspect_err(|e| warn!(error = %e, "The brighter highlights are damaged"))
            .ok()?;
        turn(&mut map);
        Some(Self {
            factors: format.factors(&map.into_rgb8(), photo, own_profile.as_ref().or(profile)),
            range: format.range,
        })
    }

    /// Like [`read`](Self::read), for a HEIC or AVIF file.
    pub(crate) fn read_heif(
        file: &HeifPhoto,
        exif: Option<&[u8]>,
        photo: &LinearImage,
        profile: Option<&FileProfile>,
    ) -> Option<Self> {
        file.gain_maps().find_map(|stored| {
            let (format, own_profile) = match &stored.format {
                GainMapFormat::Iso {
                    description,
                    icc,
                    cicp,
                } => (
                    iso(description)?,
                    (icc.as_deref().and_then(FileProfile::parse))
                        .or_else(|| FileProfile::from_cicp((*cicp)?)),
                ),
                GainMapFormat::Apple { xmp } => (apple(xmp.as_deref(), exif)?, None),
            };
            if !format.is_usable() {
                return None;
            }
            let own_profile = own_profile.filter(|_| format.uses_own_colors);
            let mut map = file
                .decode_gain_map(&stored)
                .inspect_err(|e| warn!(error = %e, "The brighter highlights are damaged"))
                .ok()?;
            if let Some(orientation) = image::metadata::Orientation::from_exif(stored.orientation) {
                map.apply_orientation(orientation);
            }
            Some(Self {
                factors: format.factors(&map.into_rgb8(), photo, own_profile.as_ref().or(profile)),
                range: format.range,
            })
        })
    }

    /// How many stops brighter than white the photo can get.
    pub fn stops(&self) -> f32 {
        self.range[1]
    }

    /// How much of the map to use, from 0 to 1, if light can be `headroom` times as bright as
    /// white.
    pub(crate) fn weight(&self, headroom: f32) -> f32 {
        let [low, high] = self.range;
        ((headroom.max(1.0).log2() - low) / (high - low)).clamp(0.0, 1.0)
    }
}

/// How to understand the numbers of a map.
#[derive(Debug, Clone, PartialEq)]
struct Format {
    kind: Kind,
    range: [f32; 2],
    /// Whether the factors are for the colors in the profile of the map, not of the photo.
    uses_own_colors: bool,
}

#[derive(Debug, Clone, PartialEq)]
enum Kind {
    /// Numbers are stops, one description for each channel.
    Stops([Channel; 3]),
    /// Numbers are light, and this is the factor of the highest one.
    Light(f32),
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Channel {
    /// Stops for the lowest and highest number.
    range: [f32; 2],
    gamma: f32,
    /// Added to the light of the ordinary and the brighter photo.
    offsets: [f32; 2],
}

impl Format {
    /// Read what `image` says about itself. `None` if it is something else, like a preview.
    fn read(image: &[u8], exif: Option<&[u8]>) -> Option<Self> {
        let segments = segments(image).0;
        let content = |marker, name: &[u8]| {
            let all = segments.iter().filter(move |(other, _)| *other == marker);
            all.filter_map(|(_, content)| content.strip_prefix(name))
                .next()
        };
        let format = content(0xe2, ISO_NAME)
            .and_then(iso)
            .or_else(|| xmp(content(0xe1, JPEG_HEADER)?, exif))?;
        format.is_usable().then_some(format)
    }

    fn is_usable(&self) -> bool {
        /// More than any photo contains.
        const MOST: f32 = 64.0;

        let is_real = |value: &f32| value.is_finite() && value.abs() <= MOST;
        let [low, high] = self.range;
        // Files whose ordinary photo is the brighter one have it the other way round.
        let has_range = self.range.iter().all(is_real) && low >= 0.0 && high > low;
        has_range
            && match &self.kind {
                Kind::Light(highest) => highest.is_finite() && *highest > 1.0,
                Kind::Stops(channels) => channels.iter().all(|channel| {
                    channel.range.iter().chain(&channel.offsets).all(is_real)
                        && channel.offsets.iter().all(|offset| *offset >= 0.0)
                        && is_real(&channel.gamma)
                        && channel.gamma > 0.0
                }),
            }
    }

    /// What to multiply the light of `photo` with, for every pixel of the map.
    fn factors(
        &self,
        map: &RgbImage,
        photo: &LinearImage,
        profile: Option<&FileProfile>,
    ) -> LinearImage {
        let (width, height) = map.dimensions();
        // For the number of a channel: the factor, and what to add afterwards.
        let table = |channel: usize| -> Vec<[f32; 2]> {
            let number = |number: u8| f32::from(number) / 255.0;
            let change = |value: f32| match &self.kind {
                Kind::Light(highest) => [1.0 + (highest - 1.0) * decode(value), 0.0],
                Kind::Stops(channels) => {
                    let Channel {
                        range: [low, high],
                        gamma,
                        offsets: [before, after],
                    } = channels[channel];
                    let factor = (low + (high - low) * value.powf(1.0 / gamma)).exp2();
                    [factor, before * factor - after]
                }
            };
            (0..=255).map(|value| change(number(value))).collect()
        };
        let tables = [0, 1, 2].map(table);
        // Colors of the file, for which the factors are made.
        let (to_file, from_file) = match profile {
            Some(FileProfile::Simple(profile)) => (profile.from_linear, profile.to_linear),
            Some(FileProfile::Tables(_)) | None => (IDENTITY, IDENTITY),
        };
        // The light of the photo only matters if something is added to it, or for its hue.
        let is_simple = tables[0] == tables[1]
            && tables[1] == tables[2]
            && tables[0].iter().all(|[_, offset]| *offset == 0.0);
        let small = if is_simple {
            LinearImage::new(1, 1)
        } else {
            photo.reduced_to(width, height)
        };
        let (columns, rows) = small.dimensions();
        let mut factors = LinearImage::new(width, height);
        factors.for_each_row(|y, row, _: &mut ()| {
            for (x, pixel) in (0..).zip(row) {
                let numbers = map.get_pixel(x, y).0;
                let changes = [0, 1, 2].map(|i| tables[i][usize::from(numbers[i])]);
                let [r, g, b, _] = small.get(x.min(columns - 1), y.min(rows - 1));
                let [r, g, b] = factors_of([r, g, b], changes, [&to_file, &from_file]);
                *pixel = [r, g, b, 1.0].map(f16::from_f32);
            }
        });
        factors
    }
}

/// Turn `[factor, offset]` of each channel into factors only, which fit to edited light as well.
/// `light` is that of the ordinary photo.
fn factors_of(light: Rgb, changes: [[f32; 2]; 3], [to_file, from_file]: [&Matrix; 2]) -> Rgb {
    /// Ratios of darker light are not precise.
    const DARK: f32 = 1.0 / 64.0;
    /// Highest number that the image can contain.
    const HIGHEST: f32 = 65504.0;

    let ratio = |light: f32, [factor, offset]: [f32; 2]| {
        let light = light.max(DARK);
        ((light * factor + offset) / light).clamp(0.0, HIGHEST)
    };
    if changes[0] == changes[1] && changes[1] == changes[2] {
        return [ratio(luminance(light), changes[0]); 3];
    }
    let before = multiply(to_file, light);
    let ratios: Rgb = std::array::from_fn(|i| ratio(before[i], changes[i]));
    let after = multiply(
        from_file,
        std::array::from_fn(|i| before[i].max(0.0) * ratios[i]),
    );
    let lowest = ratios.into_iter().fold(f32::MAX, f32::min);
    let highest = ratios.into_iter().fold(0.0, f32::max);
    let average = luminance(ratios);
    std::array::from_fn(|i| {
        if light[i] > DARK {
            // Other primaries make the differences larger, but only dark light much more.
            (after[i] / light[i]).clamp(lowest / 2.0, highest * 2.0)
        } else {
            average
        }
    })
}

/// The description in ISO 21496-1, after its name.
fn iso(content: &[u8]) -> Option<Format> {
    /// The brighter photo is the ordinary one.
    const IS_REVERSED: u8 = 0b100;
    const HAS_ONE_DENOMINATOR: u8 = 0b1000;
    const USES_PHOTO_COLORS: u8 = 0b100_0000;
    const HAS_CHANNELS: u8 = 0b1000_0000;

    let (version, content) = content.split_at_checked(4)?;
    let (flags, content) = content.split_first()?;
    // The first number is the version that a reader must know.
    if version[..2] != [0, 0] || flags & IS_REVERSED != 0 {
        return None;
    }
    let (numbers, _) = content.as_chunks::<4>();
    let mut numbers = numbers.iter().copied();
    let common = if flags & HAS_ONE_DENOMINATOR == 0 {
        None
    } else {
        Some(numbers.next()?)
    };
    let mut fraction = || {
        let above = i32::from_be_bytes(numbers.next()?);
        let below = match common {
            Some(below) => below,
            None => numbers.next()?,
        };
        let below = u32::from_be_bytes(below);
        (below != 0).then(|| (f64::from(above) / f64::from(below)) as f32)
    };
    let range = [fraction()?, fraction()?];
    let mut channel = || {
        Some(Channel {
            range: [fraction()?, fraction()?],
            gamma: fraction()?,
            offsets: [fraction()?, fraction()?],
        })
    };
    let first = channel()?;
    let channels = if flags & HAS_CHANNELS == 0 {
        [first; 3]
    } else {
        [first, channel()?, channel()?]
    };
    Some(Format {
        kind: Kind::Stops(channels),
        range,
        uses_own_colors: flags & USES_PHOTO_COLORS == 0,
    })
}

/// The description of older iPhones: how bright the photo gets is in XMP data, or in the notes of
/// the camera.
fn apple(xmp: Option<&[u8]>, exif: Option<&[u8]>) -> Option<Format> {
    let stored = xmp.and_then(|content| {
        let text = std::str::from_utf8(content).ok()?;
        let document = Document::parse(text.trim_end_matches('\0')).ok()?;
        let [value, ..] = values(&document, APPLE, "HDRGainMapHeadroom")?;
        Some(value)
    });
    let highest = stored.or_else(|| apple_brightness(exif?).map(f32::exp2))?;
    Some(Format {
        kind: Kind::Light(highest),
        range: [0.0, highest.log2()],
        uses_own_colors: false,
    })
}

/// The description in XMP, of Android or Apple.
fn xmp(content: &[u8], exif: Option<&[u8]>) -> Option<Format> {
    let text = std::str::from_utf8(content).ok()?;
    let document = Document::parse(text.trim_end_matches('\0')).ok()?;
    if document
        .descendants()
        .any(|node| node.is_text() && node.text().is_some_and(|text| text.trim() == APPLE_KIND))
        || document
            .descendants()
            .flat_map(|node| node.attributes())
            .any(|attribute| attribute.value() == APPLE_KIND)
    {
        return apple(Some(content), exif);
    }
    let find = |name| values(&document, GAIN_MAP, name);
    let or = |name, usual: f32| find(name).unwrap_or([usual; 3]);
    let high = find("GainMapMax")?;
    let is_reversed = document.descendants().any(|node| {
        let value = node.attribute((GAIN_MAP, "BaseRenditionIsHDR"));
        let is_named = node.has_tag_name((GAIN_MAP, "BaseRenditionIsHDR"));
        let value = value.or_else(|| node.text().filter(|_| is_named));
        value.is_some_and(|value| value.trim().eq_ignore_ascii_case("true"))
    });
    if is_reversed {
        return None;
    }
    let low = or("GainMapMin", 0.0);
    let gamma = or("Gamma", 1.0);
    let offsets = [or("OffsetSDR", 1.0 / 64.0), or("OffsetHDR", 1.0 / 64.0)];
    let channel = |i: usize| Channel {
        range: [low[i], high[i]],
        gamma: gamma[i],
        offsets: offsets.map(|offset| offset[i]),
    };
    let highest = high.into_iter().fold(f32::MIN, f32::max);
    Some(Format {
        kind: Kind::Stops([0, 1, 2].map(channel)),
        range: [
            or("HDRCapacityMin", 0.0)[0],
            or("HDRCapacityMax", highest)[0],
        ],
        uses_own_colors: false,
    })
}

/// A property with one number, or with one for each channel.
fn values(document: &Document, namespace: &str, name: &str) -> Option<[f32; 3]> {
    let number = |text: &str| text.trim().parse::<f32>().ok();
    document.descendants().find_map(|node| {
        if let Some(value) = node.attribute((namespace, name)) {
            return Some([number(value)?; 3]);
        }
        if !node.has_tag_name((namespace, name)) {
            return None;
        }
        let items: Vec<Node> = node
            .descendants()
            .filter(|node| node.tag_name().name() == "li")
            .collect();
        match items.as_slice() {
            [] => Some([number(node.text()?)?; 3]),
            [r, g, b] => Some([number(r.text()?)?, number(g.text()?)?, number(b.text()?)?]),
            [value, ..] => Some([number(value.text()?)?; 3]),
        }
    })
}

/// Whether the first image mentions others. Most files do not, and need no search.
pub(crate) fn may_have_more_images(file: &[u8]) -> bool {
    segments(file).0.iter().any(|(marker, content)| {
        let is_known = |names: &[&[u8]]| names.iter().any(|name| content.starts_with(name));
        match marker {
            0xe1 => {
                let has_map = || {
                    content
                        .windows(GAIN_MAP.len())
                        .any(|w| w == GAIN_MAP.as_bytes())
                };
                is_known(&[JPEG_HEADER]) && has_map()
            }
            0xe2 => is_known(&[b"MPF\0", ISO_NAME]),
            _ => false,
        }
    })
}

/// The images after the first one.
///
/// The positions in the file are not used, because apps that change its metadata often do not
/// correct them.
fn other_images(file: &[u8]) -> Vec<&[u8]> {
    const START: &[u8] = &[0xff, 0xd8, 0xff];
    const MOST: usize = 16;

    let mut images = Vec::new();
    let Some(mut position) = end_of_image(file) else {
        return images;
    };
    while images.len() < MOST {
        let rest = &file[position..];
        let Some(start) = rest.windows(START.len()).position(|bytes| bytes == START) else {
            break;
        };
        let image = &rest[start..];
        // The last one can be cut off, or it is something else.
        let length = end_of_image(image).unwrap_or(image.len());
        images.push(&image[..length]);
        position += start + length;
    }
    images
}

/// Kind and content of the segments before the pixels, and where the pixels start.
fn segments(file: &[u8]) -> (Vec<(u8, &[u8])>, usize) {
    const PIXELS: u8 = 0xda;

    let mut position = 2;
    let mut segments = Vec::new();
    while let Some(&[0xff, marker, high, low]) = file.get(position..position + 4) {
        if marker == 0xff {
            position += 1;
            continue;
        }
        let end = position + 2 + usize::from(u16::from_be_bytes([high, low]));
        let Some(content) = file.get(position + 4..end) else {
            break;
        };
        position = end;
        if marker == PIXELS {
            break;
        }
        segments.push((marker, content));
    }
    (segments, position)
}

/// How many bytes the first image of the file has.
pub(crate) fn end_of_image(file: &[u8]) -> Option<usize> {
    let mut position = segments(file).1;
    loop {
        position += file.get(position..)?.iter().position(|b| *b == 0xff)?;
        match *file.get(position + 1)? {
            0xd9 => return Some(position + 2),
            // A number of 255, a mark in the pixels, or filling.
            0x00 | 0x01 | 0xd0..=0xd7 => position += 2,
            0xff => position += 1,
            // More pixels can follow after tables.
            _ => {
                let length = file.get(position + 2..position + 4)?;
                position += 2 + usize::from(u16::from_be_bytes([length[0], length[1]]));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use image::Rgb as Number;
    use image::metadata::Orientation;
    use lumenark_core::ColorSpace;

    use super::*;
    use crate::decode::{decode_image, decode_reduced};
    use crate::encode::{BitDepth, EncodeOptions, encode_hdr_image};
    use crate::hdr::FILE_HEADROOM;
    use crate::metadata::Metadata;
    use crate::output_color::OutputColor;

    fn jpeg(image: &RgbImage) -> Vec<u8> {
        let mut file = std::io::Cursor::new(Vec::new());
        image.write_to(&mut file, image::ImageFormat::Jpeg).unwrap();
        file.into_inner()
    }

    fn with_segment(file: &[u8], marker: u8, content: &[&[u8]]) -> Vec<u8> {
        let content = content.concat();
        let length = (content.len() as u16 + 2).to_be_bytes();
        [&file[..2], &[0xff, marker], &length, &content, &file[2..]].concat()
    }

    fn with_xmp(file: &[u8], inner: &str) -> Vec<u8> {
        let xmp = format!(
            r#"<x:xmpmeta xmlns:x="adobe:ns:meta/"><rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">{inner}</rdf:RDF></x:xmpmeta>"#
        );
        with_segment(file, 0xe1, &[JPEG_HEADER, xmp.as_bytes()])
    }

    /// A gray photo and a file that contains it, with `map` as another image.
    fn file(map: &[u8]) -> (LinearImage, Vec<u8>) {
        let photo = RgbImage::from_pixel(32, 16, Number([188; 3]));
        let file = with_segment(&jpeg(&photo), 0xe2, &[b"MPF\0"]);
        let photo = DynamicImage::ImageRgb8(photo).into_rgba8().into();
        // Apps leave something between the images.
        (photo, [&file, &b"\0\xff\xd8 rest"[..], map].concat())
    }

    fn read(map: &[u8]) -> Option<GainMap> {
        let (photo, file) = file(map);
        GainMap::read(&file, None, &photo, None, |_| {})
    }

    /// The left half is not brighter, and the right one as much as possible.
    fn halves() -> Vec<u8> {
        jpeg(&RgbImage::from_fn(16, 8, |x, _| {
            Number([if x < 8 { 0 } else { 255 }; 3])
        }))
    }

    fn assert_near(actual: f32, expected: f32) {
        let tolerance = 0.03 * expected.abs().max(0.1);
        assert!(
            (actual - expected).abs() < tolerance,
            "{actual}, {expected}"
        );
    }

    #[test]
    fn test_own_files_give_the_brighter_photo_back() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("photo.jpg");
        // Smooth colors that get brighter than white on the right.
        let light = |x: u32, y: u32| {
            let light = 4.0 * (x as f32 / 128.0).powi(2);
            [light, light * 0.6, light * (y as f32 / 64.0), 1.0]
        };
        let make = |highest: f32| {
            let mut image = LinearImage::new(128, 64);
            image.for_each_row(|y, row, _: &mut ()| {
                for (x, pixel) in (0..).zip(row) {
                    *pixel = light(x, y).map(|light| f16::from_f32(light.min(highest)));
                }
            });
            image
        };
        let (standard, bright) = (make(1.0), make(100.0));
        for color_space in [ColorSpace::Srgb, ColorSpace::DisplayP3] {
            let options = EncodeOptions {
                color: OutputColor::Standard(color_space),
                jpeg_quality: 98,
                bit_depth: BitDepth::Eight,
                is_lossless: false,
                is_hdr: true,
            };
            let metadata = Metadata::default();
            encode_hdr_image(Some(&standard), &bright, &metadata, &path, options).unwrap();
            let decoded = decode_image(&path).unwrap();
            let map = decoded.gain_map.unwrap();
            assert_eq!(map.factors.dimensions(), (64, 32));
            // The brightest pixel after making the image smaller. Files limit the brightest light.
            assert!((1.8..2.0).contains(&map.stops()), "{}", map.stops());
            assert_eq!(map.weight(1.0), 0.0);
            assert_eq!(map.weight(FILE_HEADROOM), 1.0);
            assert_eq!(decode_reduced(&path).unwrap().gain_map, None);
            for (x, y) in [(20, 5), (32, 16), (50, 20), (62, 30)] {
                let factors = map.factors.get(x, y);
                let before = decoded.image.reduced_to(64, 32).get(x, y);
                let expected = bright.reduced_to(64, 32).get(x, y);
                for i in 0..3 {
                    let actual = before[i] * factors[i];
                    let is_close = (actual - expected[i]).abs() < 0.06 * expected[i].max(0.5);
                    assert!(is_close, "{x} {y}: {actual}, {}", expected[i]);
                }
            }
        }
    }

    #[test]
    fn test_ultra_hdr() {
        let namespace = format!(r#"xmlns:hdrgm="{GAIN_MAP}""#);
        let attributes = format!(
            r#"<rdf:Description {namespace} hdrgm:Version="1.0" hdrgm:GainMapMin="-1" hdrgm:GainMapMax="2" hdrgm:Gamma="1" hdrgm:OffsetSDR="0" hdrgm:OffsetHDR="0" hdrgm:HDRCapacityMin="0.5" hdrgm:HDRCapacityMax="2.5" hdrgm:BaseRenditionIsHDR="False"/>"#
        );
        let map = read(&with_xmp(&halves(), &attributes)).unwrap();
        assert_eq!(map.range, [0.5, 2.5]);
        assert_near(map.factors.get(2, 4)[0], 0.5);
        assert_near(map.factors.get(13, 4)[2], 4.0);
        assert_eq!(map.weight(1.4), 0.0);
        assert_eq!(map.weight(2.0_f32.powf(1.5)), 0.5);

        // Each channel, and usual values for the rest.
        let lists = format!(
            r#"<rdf:Description {namespace}><hdrgm:GainMapMax><rdf:Seq><rdf:li>1</rdf:li><rdf:li>2</rdf:li><rdf:li>3</rdf:li></rdf:Seq></hdrgm:GainMapMax><hdrgm:BaseRenditionIsHDR>False</hdrgm:BaseRenditionIsHDR></rdf:Description>"#
        );
        let map = read(&with_xmp(&halves(), &lists)).unwrap();
        assert_eq!(map.range, [0.0, 3.0]);
        // The photo is half as bright as white.
        let expected = [1, 2, 3].map(|stops| {
            let (factor, offset) = (2.0_f32.powi(stops), 1.0 / 64.0);
            ((0.503 + offset) * factor - offset) / 0.503
        });
        for (channel, expected) in expected.into_iter().enumerate() {
            assert_near(map.factors.get(13, 4)[channel], expected);
        }

        // The photo itself is the brighter one.
        let reversed = lists.replace("False", "True");
        assert_eq!(read(&with_xmp(&halves(), &reversed)), None);
    }

    fn fractions(numbers: &[(i32, u32)]) -> Vec<u8> {
        numbers
            .iter()
            .flat_map(|(above, below)| [above.to_be_bytes(), below.to_be_bytes()].concat())
            .collect()
    }

    #[test]
    fn test_iso() {
        let one_channel = [(0, 1), (3, 1), (-1, 2), (3, 1), (2, 1), (0, 1), (0, 1)];
        let content = [&[0, 0, 0, 0, 0x40][..], &fractions(&one_channel)].concat();
        let make = |content: &[u8]| with_segment(&halves(), 0xe2, &[ISO_NAME, content]);
        let map = read(&make(&content)).unwrap();
        assert_eq!(map.stops(), 3.0);
        assert_near(map.factors.get(2, 4)[0], 0.707);
        assert_near(map.factors.get(13, 4)[0], 8.0);

        // The same with a single denominator.
        let numbers = [2, 0, 6, -1, 6, 4, 0, 0_i32].map(i32::to_be_bytes).concat();
        let short = [&[0, 0, 0, 0, 0x48][..], &numbers].concat();
        assert_eq!(read(&make(&short)).unwrap(), map);

        // A newer version, the other direction, too short, and dividing by 0.
        let changed = |position: usize, value: u8| {
            let mut content = content.clone();
            content[position] = value;
            read(&make(&content))
        };
        assert_eq!(changed(1, 1), None);
        assert_eq!(changed(4, 0x44), None);
        assert_eq!(changed(12, 0), None);
        for length in 0..content.len() {
            assert_eq!(read(&make(&content[..length])), None);
        }
    }

    #[test]
    fn test_iphone() {
        let xmp = format!(
            r#"<rdf:Description xmlns:HDRGainMap="{APPLE}" xmlns:apdi="http://ns.apple.com/pixeldatainfo/1.0/"><HDRGainMap:HDRGainMapHeadroom>4</HDRGainMap:HDRGainMapHeadroom><apdi:AuxiliaryImageType>{APPLE_KIND}</apdi:AuxiliaryImageType></rdf:Description>"#
        );
        let gray = |number| jpeg(&RgbImage::from_pixel(8, 8, Number([number; 3])));
        let map = read(&with_xmp(&gray(188), &xmp)).unwrap();
        assert_eq!(map.stops(), 2.0);
        assert_near(map.factors.get(4, 4)[1], 1.0 + 3.0 * 0.503);
        // Another kind of image, like the depth, comes before it.
        let depth = with_xmp(&gray(255), &xmp.replace(APPLE_KIND, "disparity"));
        let both = [depth, with_xmp(&gray(188), &xmp)].concat();
        assert_eq!(read(&both).unwrap(), map);
        // Without a brightness anywhere.
        let unknown = xmp.replace("HDRGainMapHeadroom", "Other");
        assert_eq!(read(&with_xmp(&gray(188), &unknown)), None);
    }

    #[test]
    fn test_turned_like_the_photo() {
        let xmp = format!(
            r#"<rdf:Description xmlns:hdrgm="{GAIN_MAP}" hdrgm:GainMapMax="1" hdrgm:OffsetSDR="0" hdrgm:OffsetHDR="0"/>"#
        );
        let (photo, file) = file(&with_xmp(&halves(), &xmp));
        let map = GainMap::read(&file, None, &photo, None, |image| {
            image.apply_orientation(Orientation::Rotate90);
        });
        let factors = map.unwrap().factors;
        assert_eq!(factors.dimensions(), (8, 16));
        assert_near(factors.get(4, 2)[0], 1.0);
        assert_near(factors.get(4, 13)[0], 2.0);
    }

    #[test]
    fn test_damaged_files_have_no_map() {
        let xmp = format!(r#"<rdf:Description xmlns:hdrgm="{GAIN_MAP}" hdrgm:GainMapMax="1"/>"#);
        let (photo, file) = file(&with_xmp(&halves(), &xmp));
        let read = |file: &[u8]| GainMap::read(file, None, &photo, None, |_| {});
        assert!(read(&file).is_some());
        for length in (0..file.len() - 300).step_by(7) {
            assert_eq!(read(&file[..length]), None, "{length}");
        }
        for value in ["NaN", "-1", "1e9", "text"] {
            let xmp = xmp.replace("\"1\"", &format!("\"{value}\""));
            assert_eq!(
                super::xmp(xmp.as_bytes(), None).filter(Format::is_usable),
                None
            );
        }
        // An ordinary photo with something behind it.
        let plain = jpeg(&RgbImage::new(8, 8));
        assert_eq!(read(&[plain.clone(), plain].concat()), None);
    }
}
