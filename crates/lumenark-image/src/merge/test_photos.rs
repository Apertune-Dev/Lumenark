//! Makes RAW photos of scenes for tests.

use std::io::Cursor;
use std::path::Path;

use exif::{Field, In, Rational, Tag, Value};
use half::f16;

use super::SensorImage;
use super::dng::save;
use crate::camera_profile::CameraResponse;
use crate::linear_image::LinearImage;
use crate::metadata::{Metadata, Orientation};
use crate::test_support::sample_dng;

pub(super) fn exif(camera: &str, time: Option<f32>) -> Vec<u8> {
    exif_with(camera, time, None)
}

pub(super) fn exif_with(camera: &str, time: Option<f32>, focal: Option<f32>) -> Vec<u8> {
    let field = |tag, value| Field {
        tag,
        ifd_num: In::PRIMARY,
        value,
    };
    let fraction =
        |value: f32| Value::Rational(vec![Rational::from(((value * 1e6) as u32, 1_000_000))]);
    let mut fields = vec![
        field(Tag::Make, Value::Ascii(vec![b"Test".to_vec()])),
        field(Tag::Model, Value::Ascii(vec![camera.as_bytes().to_vec()])),
        field(Tag::FNumber, fraction(8.0)),
        field(Tag::PhotographicSensitivity, Value::Short(vec![100])),
        field(Tag::LensModel, Value::Ascii(vec![b"Test 50mm".to_vec()])),
        field(
            Tag::DateTimeOriginal,
            Value::Ascii(vec![b"2026:12:28 10:00:00".to_vec()]),
        ),
    ];
    fields.extend(time.map(|time| field(Tag::ExposureTime, fraction(time))));
    fields.extend(focal.map(|focal| field(Tag::FocalLength, fraction(focal))));
    let mut writer = exif::experimental::Writer::new();
    fields.iter().for_each(|field| writer.push_field(field));
    let mut bytes = Cursor::new(Vec::new());
    writer.write(&mut bytes, false).unwrap();
    bytes.into_inner()
}

/// A camera that sees sRGB, and needs a white balance.
fn camera() -> CameraResponse {
    // Any file with these colors.
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("camera.dng");
    std::fs::write(&path, sample_dng(64, 64, 1, [20000; 4])).unwrap();
    let mut camera = SensorImage::read(&path).unwrap().camera;
    camera.neutral = [0.5, 1.0, 0.7];
    camera
}

/// Write a photo of `scene`, which gives the light at a place. The sensor cannot measure more than 1.
pub(super) fn photo(
    path: &Path,
    (width, height): (u32, u32),
    exif: Vec<u8>,
    scene: impl Fn(f32, f32) -> [f32; 3] + Sync,
) {
    let mut image = LinearImage::new(width, height);
    image.for_each_row(|y, row, _: &mut ()| {
        for (x, pixel) in (0..).zip(row) {
            let [r, g, b] = scene(x as f32, y as f32).map(|light| f16::from_f32(light.min(1.0)));
            *pixel = [r, g, b, f16::ONE];
        }
    });
    let photo = SensorImage {
        image,
        camera: camera(),
        exposure: 0.0,
        metadata: Metadata::new(Some(exif), Orientation::new(1)),
        is_panorama: false,
    };
    save(&photo, 0.0, path, &|_| true).unwrap();
}
