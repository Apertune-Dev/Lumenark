use std::f64::consts::PI;
use std::sync::Mutex;

use super::super::test_photos::{exif, exif_with, photo};
use super::camera::{Lens, Matrix3, normalized};
use super::*;
use crate::decode::decode_image;

const SIZE: (u32, u32) = (400, 300);
const LENS: Lens = Lens {
    focal: 0.9,
    distortion: [-0.05, 0.0],
};

/// What is in a direction of the world. Irregular, so that each place looks different.
fn world(direction: Vector) -> [f32; 3] {
    let place = direction.map(|value| (value + 2.0) * 32.0);
    let random = |corner: [f64; 3]| {
        let [x, y, z] = corner.map(|value| value as u32);
        let mixed =
            x.wrapping_mul(0x9e37_79b1) ^ y.wrapping_mul(0x85eb_ca77) ^ z.wrapping_mul(0xc2b2_ae3d);
        let mixed = (mixed ^ (mixed >> 15)).wrapping_mul(0x2c1b_3c6d);
        f64::from((mixed ^ (mixed >> 12)) >> 8) / f64::from(1 << 24)
    };
    let start = place.map(f64::floor);
    let part: [f64; 3] = std::array::from_fn(|k| {
        let t = place[k] - start[k];
        t * t * (3.0 - 2.0 * t)
    });
    let mut sum = 0.0;
    for corner in 0..8 {
        let is_next = [0, 1, 2].map(|k| corner >> k & 1 == 1);
        let near = |k: usize| if is_next[k] { part[k] } else { 1.0 - part[k] };
        let place = [0, 1, 2].map(|k| start[k] + f64::from(u8::from(is_next[k])));
        sum += random(place) * near(0) * near(1) * near(2);
    }
    [0.5, 1.0, 0.7].map(|color| color * (0.04 + 0.2 * sum as f32))
}

/// A camera that looks to the side and down, by angles in degrees.
fn turn(side: f64, down: f64) -> Matrix3 {
    let ((s, c), (v, h)) = (side.to_radians().sin_cos(), down.to_radians().sin_cos());
    product(
        &[[1.0, 0.0, 0.0], [0.0, h, -v], [0.0, v, h]],
        &[[c, 0.0, -s], [0.0, 1.0, 0.0], [s, 0.0, c]],
    )
}

/// Write one photo for each direction, with this many times the light, through a lens with dark corners.
fn photos(dir: &Path, views: &[(f64, f64, f32)]) -> Vec<PathBuf> {
    let frame = Frame::new(SIZE, SIZE);
    let photos = views
        .iter()
        .enumerate()
        .map(|(index, (side, down, light))| {
            let path = dir.join(format!("{index:02}.dng"));
            let to_world = transposed(&turn(*side, *down));
            photo(&path, SIZE, exif("Camera", Some(light / 50.0)), |x, y| {
                let place = frame.position([f64::from(x), f64::from(y)]);
                let far = (place[0] * place[0] + place[1] * place[1]) as f32;
                let light = light / (1.0 + far);
                world(turned(&to_world, LENS.direction(place))).map(|value| value * light)
            });
            path
        });
    photos.collect()
}

fn merge(
    paths: &[PathBuf],
    projection: Projection,
    crop: bool,
    target: &Path,
) -> Result<PanoramaReport, MergeError> {
    let options = PanoramaOptions { projection, crop };
    merge_panorama(paths, options, target, &|_| true)
}

/// The light in the file, as if it had not been made darker for storing it.
fn read(path: &Path) -> LinearImage {
    let mut photo = SensorImage::read(path).unwrap();
    let gain = photo.exposure.exp2();
    photo.image.for_each_row(|_, row, _: &mut ()| {
        for pixel in row {
            *pixel = pixel.map(|value| f16::from_f32(value.to_f32() * gain));
        }
    });
    photo.image
}

/// How much a picture of a sphere differs from the world, as a part of its light: usually, and at most in 98% of it.
fn errors(image: &LinearImage) -> [f32; 2] {
    let scale = LENS.focal * f64::from(SIZE.0);
    let mut real = LinearImage::new(image.width() + 20, image.height() + 20);
    let center = [real.width(), real.height()].map(|size| f64::from(size) / 2.0);
    real.for_each_row(|y, row, _: &mut ()| {
        for (x, pixel) in (0..).zip(row) {
            let side = (f64::from(x) - center[0]) / scale;
            let down = (f64::from(y) - center[1]) / scale;
            let [r, g, b] = world([side.sin() * down.cos(), down.sin(), side.cos() * down.cos()]);
            *pixel = [r, g, b, 1.0].map(f16::from_f32);
        }
    });
    let common = find_common(&Searched::new(image, 1.0), &Searched::new(&real, 1.0)).unwrap();
    let mut errors = Vec::new();
    for y in (4..image.height() - 4).step_by(3) {
        for x in (4..image.width() - 4).step_by(3) {
            let place = common.movement.apply([f64::from(x), f64::from(y)]);
            if let Some(real) = sharp(&real, place) {
                let (real, found) = (color(real)[1], image.get(x, y)[1]);
                errors.push((found - real).abs() / real);
            }
        }
    }
    assert!(errors.len() > 1000);
    errors.sort_by(f32::total_cmp);
    [errors[errors.len() / 2], errors[errors.len() * 98 / 100]]
}

#[test]
fn test_photos_side_by_side() {
    let dir = tempfile::tempdir().unwrap();
    let views = [
        (-40.0, 1.0, 1.0),
        (-14.0, -1.0, 2.0),
        (13.0, 1.0, 1.0),
        (40.0, -1.0, 0.5),
    ];
    let mut paths = photos(dir.path(), &views);
    // The order does not matter, apart from which one is in the middle.
    paths.swap(0, 3);
    let target = dir.path().join("merged.dng");
    let report = merge(&paths, Projection::Sphere, true, &target).unwrap();
    assert_eq!(report.reference, panorama_reference(&paths).unwrap());
    assert_eq!(report.reference, dir.path().join("02.dng"));
    let image = read(&target);
    assert!(image.width() > 700, "{:?}", image.dimensions());
    let [usual, worst] = errors(&image);
    assert!(usual < 0.03 && worst < 0.12, "{usual} {worst}");

    // It has the camera of the photo in the middle, but its lens is corrected already.
    let shot = decode_image(&target).unwrap().metadata.shot();
    let middle = decode_image(&report.reference).unwrap().metadata.shot();
    assert_eq!(shot.lens.as_deref(), Some("Panorama"));
    let without_lens = |shot: Shot| Shot { lens: None, ..shot };
    assert_eq!(without_lens(shot), without_lens(middle));
}

#[test]
fn test_two_rows_and_empty_edges() {
    let dir = tempfile::tempdir().unwrap();
    let views = [
        (-15.0, -12.0, 1.0),
        (15.0, -12.0, 1.0),
        (17.0, 12.0, 1.0),
        (-13.0, 14.0, 1.0),
    ];
    let paths = photos(dir.path(), &views);
    let target = dir.path().join("merged.dng");
    merge(&paths, Projection::Sphere, true, &target).unwrap();
    let cropped = read(&target);
    let [usual, worst] = errors(&cropped);
    assert!(usual < 0.03 && worst < 0.12, "{usual} {worst}");
    std::fs::remove_file(&target).unwrap();
    merge(&paths[..2], Projection::Sphere, false, &target).unwrap();
    let full = read(&target);
    assert!(full.width() > cropped.width());
    let empty = |image: &LinearImage| {
        let is_empty = |pixel: &&crate::linear_image::Pixel| pixel[1].to_f32() < 0.01;
        image.pixels().iter().filter(is_empty).count()
    };
    assert_eq!(empty(&cropped), 0);
    assert!(empty(&full) > 1000);
}

#[test]
fn test_full_circle() {
    let dir = tempfile::tempdir().unwrap();
    let views: Vec<_> = (0..9).map(|k| (f64::from(k) * 40.0, 0.0, 1.0)).collect();
    let paths = photos(dir.path(), &views);
    let target = dir.path().join("merged.dng");
    let report = merge(&paths, Projection::Automatic, true, &target).unwrap();
    assert_eq!(report.projection, Projection::Cylinder);
    let (width, _) = read(&target).dimensions();
    let around = 2.0 * PI * LENS.focal * f64::from(SIZE.0);
    assert!((f64::from(width) / around - 1.0).abs() < 0.01, "{width}");
}

#[test]
fn test_refuses_photos_that_do_not_fit() {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("merged.dng");
    // The last one shows something else.
    let paths = photos(
        dir.path(),
        &[(0.0, 0.0, 1.0), (20.0, 0.0, 1.0), (120.0, 0.0, 1.0)],
    );
    let new = |name: &str, size, exif| {
        let path = dir.path().join(name);
        photo(&path, size, exif, |x, y| {
            world(normalized([
                f64::from(x) / 360.0,
                f64::from(y) / 360.0,
                1.0,
            ]))
        });
        path
    };
    let camera = new("camera.dng", SIZE, exif("Other", Some(0.02)));
    let size = new("size.dng", (300, 400), exif("Camera", Some(0.02)));
    let short = new(
        "short.dng",
        SIZE,
        exif_with("Camera", Some(0.02), Some(24.0)),
    );
    let long = new(
        "long.dng",
        SIZE,
        exif_with("Camera", Some(0.02), Some(35.0)),
    );
    let refused = |paths: &[&PathBuf]| {
        let paths: Vec<_> = paths.iter().map(|path| (*path).clone()).collect();
        merge(&paths, Projection::Automatic, true, &target).unwrap_err()
    };
    let first = &paths[0];
    assert!(matches!(
        refused(&[first]),
        MergeError::Count(MAX_PANORAMA_PHOTOS)
    ));
    assert!(matches!(
        refused(&[first, &"a.jpg".into()]),
        MergeError::NotRaw(_)
    ));
    assert!(matches!(refused(&[first, &camera]), MergeError::OtherCamera(path) if path == camera));
    assert!(matches!(refused(&[first, &size]), MergeError::OtherSize(_)));
    assert!(
        matches!(refused(&[&short, &long]), MergeError::OtherFocalLength(path) if path == long)
    );
    let result = refused(&[first, &paths[1], &paths[2]]);
    assert!(matches!(result, MergeError::NoOverlap(path) if path == paths[2]));
    assert!(!target.exists());
}

#[test]
fn test_refuses_a_camera_that_moved() {
    let dir = tempfile::tempdir().unwrap();
    // One step closer to a wall.
    let paths: Vec<_> = [1.0, 1.12]
        .map(|distance| {
            let path = dir.path().join(format!("{distance}.dng"));
            photo(&path, SIZE, exif("Camera", Some(0.02)), |x, y| {
                let place = [x - 200.0, y - 150.0].map(|v| f64::from(v) / 360.0 * distance);
                world([place[0], place[1], 1.0])
            });
            path
        })
        .to_vec();
    let target = dir.path().join("merged.dng");
    let result = merge(&paths, Projection::Automatic, true, &target);
    assert!(matches!(result, Err(MergeError::Moved)), "{result:?}");
    assert!(!target.exists());
}

#[test]
fn test_leaves_no_file_when_stopped() {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("merged.dng");
    let paths = photos(dir.path(), &[(0.0, 0.0, 1.0), (20.0, 0.0, 1.0)]);
    let steps = Mutex::new(Vec::new());
    let options = PanoramaOptions::default();
    merge_panorama(&paths, options, &target, &|part| {
        steps.lock().unwrap().push(part);
        true
    })
    .unwrap();
    std::fs::remove_file(&target).unwrap();
    let steps = steps.into_inner().unwrap();
    assert!(steps.iter().all(|part| (0.0..=1.0).contains(part)));
    for last in [0.0, 0.3, 0.6, 0.8] {
        let result = merge_panorama(&paths, options, &target, &|part| part < last);
        assert!(matches!(result, Err(MergeError::Cancelled)));
        assert!(!target.exists());
    }
}
