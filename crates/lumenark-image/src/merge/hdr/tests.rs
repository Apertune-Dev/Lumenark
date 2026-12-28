use std::io::Cursor;
use std::sync::Mutex;

use exif::{Field, In, Rational, Tag, Value};

use super::*;
use crate::camera_profile::CameraResponse;
use crate::decode::decode_image;
use crate::metadata::{Metadata, Orientation};
use crate::test_support::sample_dng;

const SIZE: (u32, u32) = (400, 300);

fn exif(camera: &str, time: Option<f32>) -> Vec<u8> {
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
fn photo(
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
    };
    save(&photo, 0.0, path, &|_| true).unwrap();
}

/// A grey pattern with a very bright window on the right.
fn room(x: f32, y: f32) -> [f32; 3] {
    let pattern =
        1.0 + 0.4 * (x * 0.21 + (y * 0.05).sin() * 3.0).sin() * (y * 0.17 + x * 0.02).cos();
    let light = if x > 280.0 && y < 150.0 { 4.0 } else { 0.05 };
    [0.5, 1.0, 0.7].map(|color| color * light * pattern)
}

/// Irregular, so that each place looks different.
fn stones(x: f32, y: f32) -> [f32; 3] {
    let (x, y) = ((x + 100.0) / 11.0, (y + 100.0) / 11.0);
    let random = |x: f32, y: f32| {
        let mixed = (x as u32).wrapping_mul(0x9e37_79b1) ^ (y as u32).wrapping_mul(0x85eb_ca77);
        let mixed = (mixed ^ (mixed >> 15)).wrapping_mul(0x2c1b_3c6d);
        ((mixed ^ (mixed >> 12)) >> 8) as f32 / (1 << 24) as f32
    };
    let soft = |t: f32| t * t * (3.0 - 2.0 * t);
    let (left, top) = (x.floor(), y.floor());
    let (u, v) = (soft(x - left), soft(y - top));
    let above = random(left, top) * (1.0 - u) + random(left + 1.0, top) * u;
    let below = random(left, top + 1.0) * (1.0 - u) + random(left + 1.0, top + 1.0) * u;
    let light = 0.02 + 0.08 * (above * (1.0 - v) + below * v);
    [0.5, 1.0, 0.7].map(|color| color * light)
}

/// Three photos of a scene with ⅛, 1, and 8 times the light. `scene` also gets the number of the photo.
fn bracket(dir: &Path, scene: impl Fn(usize, f32, f32) -> [f32; 3] + Sync) -> Vec<PathBuf> {
    let exposures = [0.125, 1.0, 8.0];
    let photos = exposures.into_iter().enumerate().map(|(index, exposure)| {
        let path = dir.join(format!("{index}.dng"));
        let exif = exif("Camera", Some(exposure / 50.0));
        photo(&path, SIZE, exif, |x, y| {
            scene(index, x, y).map(|light| light * exposure)
        });
        path
    });
    photos.collect()
}

/// The largest difference to a scene, as a part of its light. Edges of the window are left out.
fn error(path: &Path, scene: impl Fn(f32, f32) -> [f32; 3]) -> f32 {
    let photo = SensorImage::read(path).unwrap();
    let mut highest = 0.0_f32;
    for y in 12..SIZE.1 - 12 {
        for x in 12..SIZE.0 - 12 {
            if x.abs_diff(280) < 6 || y.abs_diff(150) < 6 {
                continue;
            }
            // `read` takes back what the file says about the exposure.
            let found = photo
                .image
                .get(x, y)
                .map(|light| light * photo.exposure.exp2());
            let real = scene(x as f32, y as f32);
            for k in 0..3 {
                highest = highest.max((found[k] - real[k]).abs() / real[k]);
            }
        }
    }
    highest
}

fn merge(paths: &[PathBuf], target: &Path) -> Result<HdrReport, MergeError> {
    merge_hdr(paths, HdrOptions::default(), target, &|_| true)
}

#[test]
fn test_has_the_light_of_all_photos() {
    let dir = tempfile::tempdir().unwrap();
    let mut paths = bracket(dir.path(), |_, x, y| room(x, y));
    paths.rotate_left(1);
    let target = dir.path().join("merged.dng");
    let report = merge(&paths, &target).unwrap();
    assert_eq!(report.reference, dir.path().join("1.dng"));
    assert!(report.not_aligned.is_empty());
    let (normal, merged) = (error(&report.reference, room), error(&target, room));
    assert!(normal > 0.7, "{normal}");
    assert!(merged < 0.02, "{merged}");
}

#[test]
fn test_result_looks_like_the_middle_photo() {
    let dir = tempfile::tempdir().unwrap();
    let paths = bracket(dir.path(), |_, x, y| room(x, y));
    let target = dir.path().join("merged.dng");
    merge(&paths, &target).unwrap();
    let (middle, merged) = (
        decode_image(&paths[1]).unwrap(),
        decode_image(&target).unwrap(),
    );
    for x in [30, 130, 230] {
        let (a, b) = (middle.image.get(x, 200), merged.image.get(x, 200));
        for k in 0..3 {
            assert!((a[k] - b[k]).abs() < 0.02 * a[k], "{a:?} {b:?}");
        }
    }
    let (middle, merged) = (middle.metadata, merged.metadata);
    assert_eq!(merged.shot(), middle.shot());
    assert_eq!(merged.shot().camera.as_deref(), Some("Camera"));
    assert_eq!(merged.shot().lens.as_deref(), Some("Test 50mm"));
}

#[test]
fn test_aligns_photos() {
    let dir = tempfile::tempdir().unwrap();
    let shift = [(5.0, -3.0), (0.0, 0.0), (-4.0, 6.5)];
    let paths = bracket(dir.path(), |index, x, y| {
        let (u, v) = shift[index];
        stones(x + u, y + v)
    });
    let target = dir.path().join("merged.dng");
    let report = merge(&paths, &target).unwrap();
    assert!(report.not_aligned.is_empty());
    let aligned = error(&target, stones);
    std::fs::remove_file(&target).unwrap();
    let options = HdrOptions {
        align: false,
        remove_movement: false,
    };
    merge_hdr(&paths, options, &target, &|_| true).unwrap();
    let not_aligned = error(&target, stones);
    assert!(
        aligned < 0.05 && not_aligned > 0.3,
        "{aligned} {not_aligned}"
    );
}

#[test]
fn test_tells_what_cannot_be_aligned() {
    let dir = tempfile::tempdir().unwrap();
    let fog = |x: f32, y: f32| [0.5, 1.0, 0.7].map(|color| color * (0.05 + x * 1e-4 + y * 5e-5));
    let paths = bracket(dir.path(), |_, x, y| fog(x, y));
    let target = dir.path().join("merged.dng");
    let report = merge(&paths, &target).unwrap();
    assert_eq!(report.not_aligned, [paths[0].clone(), paths[2].clone()]);
    assert!(error(&target, fog) < 0.02);
}

#[test]
fn test_shows_what_moved_once() {
    let dir = tempfile::tempdir().unwrap();
    let with_ball = |index: usize, x: f32, y: f32| {
        let center = [60.0, 130.0, 200.0][index];
        if (x - center).hypot(y - 220.0) < 25.0 {
            [0.3, 0.2, 0.05]
        } else {
            room(x, y)
        }
    };
    let paths = bracket(dir.path(), with_ball);
    let target = dir.path().join("merged.dng");
    merge(&paths, &target).unwrap();
    let removed = error(&target, |x, y| with_ball(1, x, y));
    assert!(removed < 0.05, "{removed}");

    std::fs::remove_file(&target).unwrap();
    let options = HdrOptions {
        remove_movement: false,
        ..HdrOptions::default()
    };
    merge_hdr(&paths, options, &target, &|_| true).unwrap();
    assert!(error(&target, |x, y| with_ball(1, x, y)) > 0.5);
}

#[test]
fn test_refuses_photos_that_do_not_fit() {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("merged.dng");
    let paths = bracket(dir.path(), |_, x, y| room(x, y));
    let new = |name: &str, size, exif| {
        let path = dir.path().join(name);
        photo(&path, size, exif, room);
        path
    };
    let camera = new("camera.dng", SIZE, exif("Other", Some(0.5)));
    let size = new("size.dng", (300, 400), exif("Camera", Some(0.5)));
    let time = new("time.dng", SIZE, exif("Camera", None));
    let same = new("same.dng", SIZE, exif("Camera", Some(0.02)));
    let with = |path: &Path| merge(&[paths[1].clone(), path.to_path_buf()], &target).unwrap_err();
    assert!(matches!(
        merge(&paths[..1], &target),
        Err(MergeError::Count)
    ));
    assert!(matches!(
        merge(&vec![same.clone(); 10], &target),
        Err(MergeError::Count)
    ));
    assert!(matches!(with(Path::new("a.jpg")), MergeError::NotRaw(_)));
    assert!(matches!(with(&camera), MergeError::OtherCamera(path) if path == camera));
    assert!(matches!(with(&size), MergeError::OtherSize(_)));
    assert!(matches!(with(&time), MergeError::UnknownExposure(_)));
    assert!(matches!(with(&same), MergeError::SameExposure));
    assert!(!target.exists());
}

#[test]
fn test_refuses_another_scene() {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("merged.dng");
    let paths = bracket(dir.path(), |index, x, y| {
        if index == 2 {
            [0.02, 0.01, 0.06]
        } else {
            room(x, y)
        }
    });
    let result = merge(&paths, &target);
    assert!(matches!(result, Err(MergeError::OtherScene(path)) if path == paths[2]));
    assert!(!target.exists());
}

#[test]
fn test_leaves_no_file_when_stopped() {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("merged.dng");
    let paths = bracket(dir.path(), |_, x, y| room(x, y));
    let steps = Mutex::new(Vec::new());
    let options = HdrOptions::default();
    merge_hdr(&paths, options, &target, &|part| {
        steps.lock().unwrap().push(part);
        true
    })
    .unwrap();
    std::fs::remove_file(&target).unwrap();
    let steps = steps.into_inner().unwrap();
    assert!(steps.iter().all(|part| (0.0..=1.0).contains(part)));
    // Also while the file is written.
    for last in [0.0, 0.5, 6.0 / 7.0] {
        let result = merge_hdr(&paths, options, &target, &|part| part < last);
        assert!(matches!(result, Err(MergeError::Cancelled)));
        assert!(!target.exists());
    }
}

#[test]
fn test_never_replaces_a_file() {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("merged.dng");
    std::fs::write(&target, "mine").unwrap();
    let paths = bracket(dir.path(), |_, x, y| room(x, y));
    assert!(matches!(merge(&paths, &target), Err(MergeError::Write(_))));
    assert_eq!(std::fs::read(&target).unwrap(), b"mine");
}

#[test]
fn test_file_keeps_colors_of_turned_mosaic() {
    let dir = tempfile::tempdir().unwrap();
    let (path, copy) = (dir.path().join("a.dng"), dir.path().join("b.dng"));
    std::fs::write(&path, sample_dng(80, 64, 6, [30000, 20000, 20000, 9000])).unwrap();
    let photo = SensorImage::read(&path).unwrap();
    // Four stops darker, as after merging very bright lights.
    let mut darker = LinearImage::new(photo.image.width(), photo.image.height());
    darker.for_each_row(|y, row, _: &mut ()| {
        for (pixel, light) in row.iter_mut().zip(photo.image.row(y)) {
            *pixel = light.map(|value| f16::from_f32(value.to_f32() / 16.0));
        }
    });
    let photo = SensorImage {
        image: darker,
        ..photo
    };
    save(&photo, 4.0, &copy, &|_| true).unwrap();
    let (first, second) = (decode_image(&path).unwrap(), decode_image(&copy).unwrap());
    assert_eq!(first.image.dimensions(), second.image.dimensions());
    let place = (first.image.width() / 2, first.image.height() / 2);
    let (a, b) = (
        first.image.get(place.0, place.1),
        second.image.get(place.0, place.1),
    );
    for k in 0..3 {
        assert!((a[k] - b[k]).abs() < 0.01, "{a:?} {b:?}");
    }
}
