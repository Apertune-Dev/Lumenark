//! Writes the light of a sensor as a DNG file with floating point numbers.

use std::fs::OpenOptions;
use std::io::{BufWriter, Seek, Write};
use std::num::NonZero;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};

use exif::{Context, Field, In, Value};
use flate2::Compression;
use flate2::write::ZlibEncoder;
use tiff::encoder::TiffEncoder;
use tiff::tags::{Tag, Type};
use tiff::{TiffError, TiffResult};

use super::{MergeError, SensorImage};
use crate::lens::PANORAMA_LENS;
use crate::linear_image::{LinearImage, Pixel};
use crate::tiff_file::{MAIN_TAGS, write_bytes, write_directory, write_field};

/// Rows that are compressed together.
const ROWS: u32 = 64;
const D65: u16 = 21;

/// Write a file that did not exist. If this fails, there is none again.
pub(super) fn save(
    photo: &SensorImage,
    stops: f32,
    target: &Path,
    keep_going: &(dyn Fn(f32) -> bool + Sync),
) -> Result<(), MergeError> {
    let file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(target)?;
    let mut writer = BufWriter::new(file);
    let result = write(photo, stops, &mut writer, keep_going).and_then(|()| {
        writer.flush()?;
        Ok(writer.get_ref().sync_all()?)
    });
    if result.is_err() {
        drop(writer);
        if let Err(error) = std::fs::remove_file(target) {
            tracing::warn!(%error, path = %target.display(), "An incomplete file stays behind");
        }
    }
    result
}

/// Write the photo. `stops` is by how much its light was made darker, so that nothing is above 1. `keep_going`
/// gets the progress from 0 to 1.
fn write(
    photo: &SensorImage,
    stops: f32,
    writer: impl Write + Seek,
    keep_going: &(dyn Fn(f32) -> bool + Sync),
) -> Result<(), MergeError> {
    let (width, height) = photo.image.dimensions();
    let mut file = TiffEncoder::new(writer)?;
    let mut fields = photo.metadata.fields();
    // Older cameras store the lens only in their notes, which cannot be copied.
    if !fields.iter().any(|field| field.tag == exif::Tag::LensModel)
        && let Some(lens) = photo.metadata.shot().lens
    {
        fields.push(Field {
            tag: exif::Tag::LensModel,
            ifd_num: In::PRIMARY,
            value: Value::Ascii(vec![lens.into_bytes()]),
        });
    }
    if photo.is_panorama {
        // Nothing of the lens is left to correct.
        let tags = [
            exif::Tag::LensMake,
            exif::Tag::LensModel,
            exif::Tag::LensSpecification,
            exif::Tag::LensSerialNumber,
        ];
        fields.retain(|field| !tags.contains(&field.tag));
        fields.push(Field {
            tag: exif::Tag::LensModel,
            ifd_num: In::PRIMARY,
            value: Value::Ascii(vec![PANORAMA_LENS.into()]),
        });
    }
    // Directories must be sorted.
    fields.sort_by_key(|field| field.tag.number());
    let details = write_directory(&mut file, &fields, Context::Exif)?;
    let gps = write_directory(&mut file, &fields, Context::Gps)?;

    let mut directory = file.image_directory()?;
    let (mut offsets, mut sizes) = (Vec::new(), Vec::new());
    for part in compress(&photo.image, keep_going)? {
        offsets.push(offset(directory.write_data(&part[..])?)?);
        sizes.push(offset(part.len() as u64)?);
    }
    for field in &fields {
        if field.ifd_num == In::PRIMARY && MAIN_TAGS.contains(&field.tag) {
            write_field(&mut directory, field)?;
        }
    }
    let shot = photo.metadata.shot();
    let camera: Vec<_> = [shot.camera_maker, shot.camera]
        .into_iter()
        .flatten()
        .collect();
    let matrix = photo.camera.from_xyz.unwrap_or(photo.camera.from_srgb);
    let mut tags = vec![
        (254, Type::LONG, longs(&[0])),
        (256, Type::LONG, longs(&[width])),
        (257, Type::LONG, longs(&[height])),
        (258, Type::SHORT, shorts(&[16; 3])),
        (259, Type::SHORT, shorts(&[8])),     // Deflate
        (262, Type::SHORT, shorts(&[34892])), // Interpolated light of a sensor
        (273, Type::LONG, longs(&offsets)),
        (274, Type::SHORT, shorts(&[1])),
        (277, Type::SHORT, shorts(&[3])),
        (278, Type::LONG, longs(&[ROWS])),
        (279, Type::LONG, longs(&sizes)),
        (284, Type::SHORT, shorts(&[1])),
        (317, Type::SHORT, shorts(&[3])), // Differences of the bytes of floating point numbers
        (339, Type::SHORT, shorts(&[3; 3])),
        (50706, Type::BYTE, vec![1, 4, 0, 0]),
        (50707, Type::BYTE, vec![1, 4, 0, 0]),
        (
            50708,
            Type::ASCII,
            [camera.join(" ").as_bytes(), &[0]].concat(),
        ),
        (50717, Type::LONG, longs(&[1; 3])),
        (50721, Type::SRATIONAL, fractions(matrix.as_flattened())),
        (50728, Type::RATIONAL, fractions(&photo.camera.neutral)),
        (50730, Type::SRATIONAL, fractions(&[photo.exposure + stops])),
        (50778, Type::SHORT, shorts(&[D65])),
    ];
    tags.extend(details.map(|place| (34665, Type::LONG, longs(&[place]))));
    tags.extend(gps.map(|place| (34853, Type::LONG, longs(&[place]))));
    for (number, kind, value) in tags {
        write_bytes(
            &mut directory,
            Tag::from_u16_exhaustive(number),
            kind,
            &value,
        )?;
    }
    directory.finish()?;
    Ok(())
}

fn offset(position: u64) -> TiffResult<u32> {
    // Classic TIFF files end at 4 GB.
    u32::try_from(position).map_err(|_| TiffError::IntSizeError)
}

fn shorts(values: &[u16]) -> Vec<u8> {
    values
        .iter()
        .flat_map(|value| value.to_ne_bytes())
        .collect()
}

fn longs(values: &[u32]) -> Vec<u8> {
    values
        .iter()
        .flat_map(|value| value.to_ne_bytes())
        .collect()
}

/// Works for values with and without a sign, if none that is negative is written as one without.
fn fractions(values: &[f32]) -> Vec<u8> {
    const BELOW: i32 = 1_000_000;
    let parts = values.iter().flat_map(|value| {
        let above = (f64::from(*value) * f64::from(BELOW)).round() as i32;
        [above, BELOW]
    });
    parts.flat_map(i32::to_ne_bytes).collect()
}

/// Compress [`ROWS`] rows at a time, with all CPU cores.
fn compress(
    image: &LinearImage,
    keep_going: &(dyn Fn(f32) -> bool + Sync),
) -> Result<Vec<Vec<u8>>, MergeError> {
    let starts: Vec<u32> = (0..image.height()).step_by(ROWS as usize).collect();
    let results = Mutex::new(vec![Vec::new(); starts.len()]);
    let (next, done) = (AtomicUsize::new(0), AtomicUsize::new(0));
    let work = || -> Result<(), MergeError> {
        let mut bytes = Vec::new();
        loop {
            let index = next.fetch_add(1, Ordering::Relaxed);
            let Some(start) = starts.get(index) else {
                return Ok(());
            };
            if !keep_going(done.load(Ordering::Relaxed) as f32 / starts.len() as f32) {
                return Err(MergeError::Cancelled);
            }
            let mut encoder = ZlibEncoder::new(Vec::new(), Compression::new(4));
            for y in *start..(*start + ROWS).min(image.height()) {
                split_bytes(image.row(y), &mut bytes);
                encoder.write_all(&bytes)?;
            }
            let compressed = encoder.finish()?;
            results.lock().unwrap_or_else(PoisonError::into_inner)[index] = compressed;
            done.fetch_add(1, Ordering::Relaxed);
        }
    };
    std::thread::scope(|scope| {
        let threads = std::thread::available_parallelism().map_or(1, NonZero::get);
        let workers: Vec<_> = (0..threads).map(|_| scope.spawn(work)).collect();
        workers.into_iter().try_for_each(|worker| {
            let result = worker.join();
            result.unwrap_or_else(|panic| std::panic::resume_unwind(panic))
        })
    })?;
    Ok(results.into_inner().unwrap_or_else(PoisonError::into_inner))
}

/// First the high bytes of all numbers, then the low ones, and only the differences between neighbors of
/// the same color. They are much easier to compress.
fn split_bytes(row: &[Pixel], bytes: &mut Vec<u8>) {
    bytes.clear();
    for place in 0..2 {
        let colors = row.iter().flat_map(|pixel| &pixel[..3]);
        bytes.extend(colors.map(|value| value.to_be_bytes()[place]));
    }
    for index in (3..bytes.len()).rev() {
        bytes[index] = bytes[index].wrapping_sub(bytes[index - 3]);
    }
}
