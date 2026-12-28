//! Writes TIFF files with a color profile and EXIF data.
//!
//! The encoder of `image` cannot store EXIF data, so this uses `tiff` directly.

use std::io::{Seek, Write};

use exif::{Context, Field, Value};
use tiff::encoder::colortype::{CMYK8, CMYK16, ColorType, RGB8, RGB16, RGBA8, RGBA16};
use tiff::encoder::{DirectoryEncoder, TiffEncoder, TiffKindStandard, TiffValue};
use tiff::tags::{ExtraSamples, PhotometricInterpretation, Tag, Type};
use tiff::{Directory, TiffResult};

use crate::encode::BitDepth;
use crate::linear_image::LinearImage;
use crate::metadata::Metadata;
use crate::output_color::FileEncoder;

/// Values of the main directory that do not describe how pixels are stored.
pub(crate) const MAIN_TAGS: [exif::Tag; 8] = [
    exif::Tag::ImageDescription,
    exif::Tag::Make,
    exif::Tag::Model,
    exif::Tag::Software,
    exif::Tag::DateTime,
    exif::Tag::Artist,
    exif::Tag::Copyright,
    // Not in the list of `tiff`: the rating of Windows.
    exif::Tag(Context::Tiff, 0x4746),
];

/// The tag of XMP.
pub const XMP: u16 = 700;

pub fn write(
    image: &LinearImage,
    colors: &FileEncoder,
    bit_depth: BitDepth,
    metadata: &Metadata,
    profile: Option<Vec<u8>>,
    writer: impl Write + Seek,
) -> TiffResult<()> {
    let mut file = TiffEncoder::new(writer)?;
    let fields = metadata.fields();
    let tags = MainTags {
        exif: write_directory(&mut file, &fields, Context::Exif)?,
        gps: write_directory(&mut file, &fields, Context::Gps)?,
        fields,
        profile,
        xmp: metadata.xmp(),
    };
    let size = image.dimensions();
    if colors.is_cmyk() {
        return match bit_depth {
            BitDepth::Eight => {
                write_pixels::<CMYK8, _>(&mut file, size, &image.encode_file_8(colors), &tags)
            }
            BitDepth::Sixteen => {
                write_pixels::<CMYK16, _>(&mut file, size, &image.encode_file_16(colors), &tags)
            }
        };
    }
    match (bit_depth, image.is_opaque()) {
        (BitDepth::Eight, true) => {
            let pixels = without_alpha(&image.encode_file_8(colors));
            write_pixels::<RGB8, _>(&mut file, size, &pixels, &tags)
        }
        (BitDepth::Eight, false) => {
            write_pixels::<RGBA8, _>(&mut file, size, &image.encode_file_8(colors), &tags)
        }
        (BitDepth::Sixteen, true) => {
            let pixels = without_alpha(&image.encode_file_16(colors));
            write_pixels::<RGB16, _>(&mut file, size, &pixels, &tags)
        }
        (BitDepth::Sixteen, false) => {
            write_pixels::<RGBA16, _>(&mut file, size, &image.encode_file_16(colors), &tags)
        }
    }
}

/// What the main directory contains, except for the pixels.
struct MainTags {
    fields: Vec<Field>,
    /// Positions of the other directories.
    exif: Option<u32>,
    gps: Option<u32>,
    profile: Option<Vec<u8>>,
    xmp: Option<Vec<u8>>,
}

fn without_alpha<T: Copy>(pixels: &[T]) -> Vec<T> {
    let (pixels, _) = pixels.as_chunks::<4>();
    pixels
        .iter()
        .flat_map(|[r, g, b, _]| [*r, *g, *b])
        .collect()
}

fn write_pixels<C, W>(
    file: &mut TiffEncoder<W>,
    (width, height): (u32, u32),
    pixels: &[C::Inner],
    tags: &MainTags,
) -> TiffResult<()>
where
    C: ColorType,
    [C::Inner]: TiffValue,
    W: Write + Seek,
{
    let mut image = file.new_image::<C>(width, height)?;
    let directory = image.encoder();
    let is_main =
        |field: &&Field| field.ifd_num == exif::In::PRIMARY && MAIN_TAGS.contains(&field.tag);
    for field in tags.fields.iter().filter(is_main) {
        write_field(directory, field)?;
    }
    if let Some(offset) = tags.exif {
        directory.write_tag(Tag::ExifDirectory, offset)?;
    }
    if let Some(offset) = tags.gps {
        directory.write_tag(Tag::GpsDirectory, offset)?;
    }
    if let Some(profile) = &tags.profile {
        write_bytes(directory, Tag::IccProfile, Type::UNDEFINED, profile)?;
    }
    if let Some(xmp) = &tags.xmp {
        write_bytes(directory, Tag::Unknown(XMP), Type::BYTE, xmp)?;
    }
    let is_rgb = C::TIFF_VALUE == PhotometricInterpretation::RGB;
    if is_rgb && C::BITS_PER_SAMPLE.len() == 4 {
        let alpha = [ExtraSamples::UnassociatedAlpha];
        directory.write_tag(Tag::ExtraSamples, &alpha[..])?;
    }
    image.write_data(pixels)
}

/// Write the fields of one kind and return the position. `None` if there are none.
pub(crate) fn write_directory<W: Write + Seek>(
    file: &mut TiffEncoder<W>,
    fields: &[Field],
    context: Context,
) -> TiffResult<Option<u32>> {
    // Notes of the manufacturer refer to positions in the original file.
    let is_wanted = |field: &&Field| {
        field.ifd_num == exif::In::PRIMARY
            && field.tag.context() == context
            && field.tag != exif::Tag::MakerNote
    };
    let fields: Vec<_> = fields.iter().filter(is_wanted).collect();
    if fields.is_empty() {
        return Ok(None);
    }
    let mut directory = file.extra_directory()?;
    for field in fields {
        write_field(&mut directory, field)?;
    }
    Ok(Some(directory.finish_with_offsets()?.offset))
}

pub(crate) fn write_field<W: Write + Seek>(
    directory: &mut DirectoryEncoder<'_, W, TiffKindStandard>,
    field: &Field,
) -> TiffResult<()> {
    let (kind, bytes) = match &field.value {
        Value::Byte(values) => (Type::BYTE, values.clone()),
        Value::Ascii(texts) => {
            let texts = texts.iter().flat_map(|text| [text.as_slice(), &[0]]);
            (Type::ASCII, texts.collect::<Vec<_>>().concat())
        }
        Value::Short(values) => (Type::SHORT, bytes(values, |v| v.to_ne_bytes())),
        Value::Long(values) => (Type::LONG, bytes(values, |v| v.to_ne_bytes())),
        Value::Rational(values) => {
            let parts: Vec<_> = values.iter().flat_map(|v| [v.num, v.denom]).collect();
            (Type::RATIONAL, bytes(&parts, |v| v.to_ne_bytes()))
        }
        Value::SByte(values) => (Type::SBYTE, bytes(values, |v| v.to_ne_bytes())),
        Value::Undefined(values, _) => (Type::UNDEFINED, values.clone()),
        Value::SShort(values) => (Type::SSHORT, bytes(values, |v| v.to_ne_bytes())),
        Value::SLong(values) => (Type::SLONG, bytes(values, |v| v.to_ne_bytes())),
        Value::SRational(values) => {
            let parts: Vec<_> = values.iter().flat_map(|v| [v.num, v.denom]).collect();
            (Type::SRATIONAL, bytes(&parts, |v| v.to_ne_bytes()))
        }
        Value::Float(values) => (Type::FLOAT, bytes(values, |v| v.to_ne_bytes())),
        Value::Double(values) => (Type::DOUBLE, bytes(values, |v| v.to_ne_bytes())),
        Value::Unknown(..) => return Ok(()),
    };
    if bytes.is_empty() {
        return Ok(());
    }
    let tag = Tag::from_u16_exhaustive(field.tag.number());
    write_bytes(directory, tag, kind, &bytes)
}

pub(crate) fn write_bytes<W: Write + Seek>(
    directory: &mut DirectoryEncoder<'_, W, TiffKindStandard>,
    tag: Tag,
    kind: Type,
    bytes: &[u8],
) -> TiffResult<()> {
    let entry = directory.write_entry_bytes(kind, bytes)?;
    let mut entries = Directory::empty();
    entries.extend([(tag, entry)]);
    directory.extend_from(&entries);
    Ok(())
}

fn bytes<T: Copy, const N: usize>(values: &[T], to_bytes: impl Fn(T) -> [u8; N]) -> Vec<u8> {
    values.iter().flat_map(|value| to_bytes(*value)).collect()
}
