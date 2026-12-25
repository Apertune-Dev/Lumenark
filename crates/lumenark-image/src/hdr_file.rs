//! Writes AVIF and JPEG files with a high dynamic range (ADR-037).
//!
//! AVIF files contain the light itself, as HDR10. JPEG files contain the usual photo, and a second,
//! small one that tells how much brighter each part is on a screen that can show it (Ultra HDR,
//! ISO 21496-1). Apps that do not know it show the usual photo.

use image::codecs::jpeg::JpegEncoder;
use image::{ImageEncoder, RgbImage};
use lumenark_core::ColorSpace;
use rav1e::prelude::*;

use crate::color::{Rgb, WIDE_FROM_SRGB, multiply};
use crate::embed_xmp;
use crate::hdr::{FILE_HEADROOM, WHITE, encode_pq, limit};
use crate::linear_image::LinearImage;
use crate::profile::Encoder;

type Error = Box<dyn std::error::Error + Send + Sync>;

/// Red and blue in the brightness of a color with the primaries of Rec. 2020.
const WEIGHTS: [f32; 2] = [0.2627, 0.0593];

// ---- AVIF ----

/// An AVIF file with 10 bits per channel, the primaries of Rec. 2020, and the curve of HDR10.
/// Without transparency.
pub(crate) fn avif(
    image: &LinearImage,
    quality: u8,
    exif: Option<Vec<u8>>,
) -> Result<Vec<u8>, Error> {
    use avif_serialize::constants;

    let (width, height) = image.dimensions();
    let (data, light) = av1(image, quality)?;
    let mut file = avif_serialize::Aviffy::new();
    file.set_color_primaries(constants::ColorPrimaries::Bt2020)
        .set_transfer_characteristics(constants::TransferCharacteristics::Smpte2084)
        .set_matrix_coefficients(constants::MatrixCoefficients::Bt2020Ncl)
        .set_full_color_range(true)
        .set_content_light_level(light.highest, light.average);
    if let Some(exif) = exif {
        file.set_exif(exif);
    }
    Ok(file.to_vec(&data, None, width, height, 10))
}

/// Brightness of the brightest pixel and of all together, in candela per square metre.
#[derive(Debug, Clone, Copy, PartialEq)]
struct LightLevel {
    highest: u16,
    average: u16,
}

fn av1(image: &LinearImage, quality: u8) -> Result<(Vec<u8>, LightLevel), Error> {
    let (width, height) = image.dimensions();
    let config = Config::new().with_encoder_config(av1_config(width, height, quality));
    let mut context: Context<u16> = config.new_context()?;
    let mut frame = context.new_frame();
    let mut highest = 0.0_f32;
    let mut sum = 0.0;
    for y in 0..height {
        let mut rows = [&mut [][..], &mut [], &mut []];
        for (row, plane) in rows.iter_mut().zip(&mut frame.planes) {
            let start = plane.cfg.yorigin + y as usize;
            let start = start * plane.cfg.stride + plane.cfg.xorigin;
            *row = &mut plane.data[start..][..width as usize];
        }
        for x in 0..width as usize {
            let [r, g, b, _] = image.get(x as u32, y);
            let light = multiply(&WIDE_FROM_SRGB, limit([r, g, b], FILE_HEADROOM));
            let light = light.map(|value| value.max(0.0) * WHITE);
            let brightest = light[0].max(light[1]).max(light[2]);
            highest = highest.max(brightest);
            sum += f64::from(brightest);
            for (row, value) in rows.iter_mut().zip(brightness_and_color(light)) {
                row[x] = value;
            }
        }
    }
    let count = f64::from(width) * f64::from(height);
    let light = LightLevel {
        highest: highest.ceil() as u16,
        average: (sum / count).ceil() as u16,
    };

    context.send_frame(frame)?;
    context.flush();
    let mut data = Vec::new();
    loop {
        match context.receive_packet() {
            Ok(packet) => data.extend(packet.data),
            Err(EncoderStatus::Encoded) => {}
            Err(EncoderStatus::LimitReached) => return Ok((data, light)),
            Err(e) => return Err(e.into()),
        }
    }
}

/// Numbers with 10 bits for light in candela per square metre.
fn brightness_and_color(light: Rgb) -> [u16; 3] {
    let [r, g, b] = light.map(encode_pq);
    let [red, blue] = WEIGHTS;
    let y = red * r + (1.0 - red - blue) * g + blue * b;
    let color = |value: f32, weight: f32| (value - y) / (2.0 * (1.0 - weight)) + 512.0 / 1023.0;
    [y, color(b, blue), color(r, red)].map(|value| (value * 1023.0).round() as u16)
}

fn av1_config(width: u32, height: u32, quality: u8) -> EncoderConfig {
    /// A reasonable size after a reasonable time.
    const SPEED: u8 = 6;
    /// Smaller tiles make the file larger.
    const LEAST_TILE: usize = 256 * 256;

    let (width, height) = (width as usize, height as usize);
    // The steps of HDR10 are larger than those of sRGB, so mistakes are easier to see.
    let quantizer = (f32::from(100 - quality.min(100)) * 1.6).round() as usize;
    let threads = std::thread::available_parallelism().map_or(1, usize::from);
    let mut speed_settings = SpeedSettings::from_preset(SPEED);
    speed_settings.rdo_lookahead_frames = 1;
    speed_settings.scene_detection_mode = SceneDetectionSpeed::None;
    EncoderConfig {
        width,
        height,
        bit_depth: 10,
        chroma_sampling: ChromaSampling::Cs444,
        pixel_range: PixelRange::Full,
        color_description: Some(ColorDescription {
            color_primaries: ColorPrimaries::BT2020,
            transfer_characteristics: TransferCharacteristics::SMPTE2084,
            matrix_coefficients: MatrixCoefficients::BT2020NCL,
        }),
        still_picture: true,
        quantizer,
        min_quantizer: quantizer.min(255) as u8,
        tiles: threads.min(width * height / LEAST_TILE),
        speed_settings,
        ..EncoderConfig::default()
    }
}

// ---- JPEG ----

/// How much brighter each part is, as powers of 2.
struct GainMap {
    image: RgbImage,
    /// What the numbers 0 and 255 stand for.
    range: [f32; 2],
    /// Of the brightest part, compared to white.
    headroom: f32,
}

/// Avoids dividing by 0 for black.
const OFFSET: f32 = 1.0 / 64.0;

impl GainMap {
    /// Both images have the same size. `encoder` is that of the usual photo.
    fn new(standard: &LinearImage, bright: &LinearImage, encoder: &Encoder) -> Self {
        /// Nobody sees a difference, and the file is smaller.
        const REDUCTION: u32 = 2;

        let (width, height) = standard.dimensions();
        let small = |image: &LinearImage| image.reduced_to(width / REDUCTION, height / REDUCTION);
        let (standard, bright) = (small(standard), small(bright));
        let (width, height) = standard.dimensions();
        let light = |image: &LinearImage, x, y| -> Rgb {
            let [r, g, b, _] = image.get(x, y);
            multiply(&encoder.from_linear, limit([r, g, b], FILE_HEADROOM))
                .map(|value| value.max(0.0))
        };
        let mut highest = 1.0_f32;
        let mut gains = Vec::with_capacity(width as usize * height as usize);
        for y in 0..height {
            for x in 0..width {
                let (before, after) = (light(&standard, x, y), light(&bright, x, y));
                highest = after.into_iter().fold(highest, f32::max);
                gains.push(std::array::from_fn::<_, 3, _>(|i| {
                    ((after[i] + OFFSET) / (before[i].min(1.0) + OFFSET)).log2()
                }));
            }
        }
        let all = || gains.iter().flatten().copied();
        let low = all().fold(0.0, f32::min);
        // Readers can refuse an empty range.
        let high = all().fold(low + 0.01, f32::max);
        let numbers = all().map(|gain| ((gain - low) / (high - low) * 255.0).round() as u8);
        Self {
            image: RgbImage::from_raw(width, height, numbers.collect()).unwrap_or_default(),
            range: [low, high],
            headroom: highest.log2().max(0.01),
        }
    }

    /// The second image of the file.
    fn encode(&self, quality: u8) -> Result<Vec<u8>, Error> {
        let mut file = Vec::new();
        JpegEncoder::new_with_quality(&mut file, quality).write_image(
            &self.image,
            self.image.width(),
            self.image.height(),
            image::ExtendedColorType::Rgb8,
        )?;
        let [low, high] = self.range;
        let headroom = self.headroom;
        let description = format!(
            r#"<rdf:Description rdf:about="" xmlns:hdrgm="{GAIN_MAP}" hdrgm:Version="1.0" hdrgm:GainMapMin="{low:.6}" hdrgm:GainMapMax="{high:.6}" hdrgm:Gamma="1" hdrgm:OffsetSDR="{OFFSET}" hdrgm:OffsetHDR="{OFFSET}" hdrgm:HDRCapacityMin="0" hdrgm:HDRCapacityMax="{headroom:.6}" hdrgm:BaseRenditionIsHDR="False"/>"#,
        );
        let xmp = with_description(None, &description).ok_or("damaged XMP")?;
        let file = embed_xmp::into_jpeg(&file, &xmp).ok_or("damaged JPEG")?;
        let segment = segment(&[ISO_NAME, &self.iso()].concat())?;
        embed_xmp::insert_segment(&file, &segment).ok_or_else(|| "damaged JPEG".into())
    }

    /// The same numbers as in the XMP, in the format of ISO 21496-1.
    fn iso(&self) -> Vec<u8> {
        /// Colors of the usual photo, which all three channels have.
        const FLAGS: u8 = 0b1100_0000;
        const DENOMINATOR: u32 = 1_000_000;

        let fraction = |value: f32| {
            let number = (f64::from(value) * f64::from(DENOMINATOR)).round() as i32;
            [number.to_be_bytes(), DENOMINATOR.to_be_bytes()].concat()
        };
        let [low, high] = self.range;
        let channel = [low, high, 1.0, OFFSET, OFFSET].map(fraction).concat();
        [
            &[0, 0, 0, 0, FLAGS][..],
            &fraction(0.0),
            &fraction(self.headroom),
            &channel.repeat(3),
        ]
        .concat()
    }
}

pub(crate) const GAIN_MAP: &str = "http://ns.adobe.com/hdr-gain-map/1.0/";
pub(crate) const ISO_NAME: &[u8] = b"urn:iso:std:iso:ts:21496:-1\0";

/// Turn a finished JPEG file of the usual photo into one with a high dynamic range. `xmp` is what
/// the file should contain, and is not in it yet.
pub(crate) fn jpeg(
    file: &[u8],
    xmp: Option<&[u8]>,
    [standard, bright]: [&LinearImage; 2],
    color_space: ColorSpace,
    quality: u8,
) -> Result<Vec<u8>, Error> {
    let map = GainMap::new(standard, bright, &Encoder::of(color_space)).encode(quality)?;
    let length = map.len();
    let item = |details: &str| {
        format!(
            r#"<rdf:li rdf:parseType="Resource"><Container:Item Item:Mime="image/jpeg" {details}/></rdf:li>"#
        )
    };
    let description = format!(
        r#"<rdf:Description rdf:about="" xmlns:Container="http://ns.google.com/photos/1.0/container/" xmlns:Item="http://ns.google.com/photos/1.0/container/item/" xmlns:hdrgm="{GAIN_MAP}" hdrgm:Version="1.0"><Container:Directory><rdf:Seq>{}{}</rdf:Seq></Container:Directory></rdf:Description>"#,
        item(r#"Item:Semantic="Primary""#),
        item(&format!(
            r#"Item:Semantic="GainMap" Item:Length="{length}""#
        )),
    );
    let xmp = with_description(xmp, &description).ok_or("damaged XMP")?;
    let file = embed_xmp::into_jpeg(file, &xmp)
        .ok_or("the metadata is too large for this format, try without edits or keywords")?;
    // Only the version. The details are in the second image.
    let version = segment(&[ISO_NAME, &[0; 4]].concat())?;
    let position = embed_xmp::end_of_metadata(&file).ok_or("damaged JPEG")?;
    let (start, rest) = file.split_at(position);
    let list = image_list(start.len() + version.len(), rest.len(), length)?;
    Ok([start, &version, &list, rest, &map].concat())
}

/// A segment for application data of the second kind.
fn segment(content: &[u8]) -> Result<Vec<u8>, Error> {
    let length = u16::try_from(content.len() + 2)?;
    Ok([&[0xff, 0xe2], &length.to_be_bytes()[..], content].concat())
}

/// The list of images in a file (CIPA DC-007), which is between `before` and `after` bytes of the
/// first image. The second image follows it and has `length` bytes.
fn image_list(before: usize, after: usize, length: usize) -> Result<Vec<u8>, Error> {
    /// Name of the segment, with its marker and length. Positions are counted after it.
    const START: usize = 8;
    const LENGTH: usize = 90;

    let first = before + LENGTH + after;
    let second = first - before - START;
    let mut content = b"MPF\0MM\0\x2a\0\0\0\x08\0\x03".to_vec();
    // Version, number of images, and 16 bytes for each of them.
    content.extend(b"\xb0\0\0\x07\0\0\0\x040100");
    content.extend(b"\xb0\x01\0\x04\0\0\0\x01\0\0\0\x02");
    content.extend(b"\xb0\x02\0\x07\0\0\0\x20\0\0\0\x32");
    content.extend([0; 4]);
    for (kind, length, position) in [(0x0003_0000_u32, first, 0), (0, length, second)] {
        content.extend(kind.to_be_bytes());
        content.extend(u32::try_from(length)?.to_be_bytes());
        content.extend(u32::try_from(position)?.to_be_bytes());
        content.extend([0; 4]);
    }
    let list = segment(&content)?;
    debug_assert_eq!(list.len(), LENGTH);
    Ok(list)
}

/// Add a description to XMP, or make new one. `None` if it is damaged.
fn with_description(xmp: Option<&[u8]>, description: &str) -> Option<Vec<u8>> {
    const END: &str = "</rdf:RDF>";
    const EMPTY: &str = r#"<x:xmpmeta xmlns:x="adobe:ns:meta/"><rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"></rdf:RDF></x:xmpmeta>"#;

    let xmp = xmp.map_or(Some(EMPTY), |xmp| std::str::from_utf8(xmp).ok())?;
    let (start, end) = xmp.split_at(xmp.rfind(END)?);
    Some([start, description, end].concat().into_bytes())
}
