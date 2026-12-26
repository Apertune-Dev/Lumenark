//! Tests with the landscapes of the mockups, which are different but similar photos, and with
//! generated pictures. The evaluation with thousands of real photos is `examples/similar_photos`.

use std::path::{Path, PathBuf};

use image::codecs::jpeg::JpegEncoder;
use image::imageops::{self, FilterType};
use image::{DynamicImage, ImageEncoder, Rgba, RgbaImage};

use super::*;
use crate::decode::decode_reduced;

const SIMILAR: u32 = PerceptualHash::SIMILAR_DISTANCE;

/// Landscapes, sorted by name.
fn scenes() -> Vec<(String, RgbaImage)> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../mockups/v2/images");
    let entries = std::fs::read_dir(folder).unwrap();
    let mut files: Vec<PathBuf> = entries.map(|entry| entry.unwrap().path()).collect();
    let name = |file: &Path| file.file_stem().unwrap().to_str().unwrap().to_string();
    files.retain(|file| name(file).starts_with("scene-"));
    files.sort();
    assert!(files.len() >= 18);
    let open = |file: &PathBuf| (name(file), image::open(file).unwrap().into_rgba8());
    files.iter().map(open).collect()
}

fn hash(photo: &RgbaImage) -> PerceptualHash {
    perceptual_hash(&photo.clone().into()).unwrap()
}

/// Check that some scenes are recognized after a change, and return the largest distance.
#[track_caller]
fn largest_distance(change: impl Fn(&RgbaImage) -> RgbaImage) -> u32 {
    let distances = scenes().into_iter().step_by(4).map(|(name, scene)| {
        let distance = hash(&scene).distance(&hash(&change(&scene)));
        assert!(distance <= SIMILAR, "{name}: {distance}");
        distance
    });
    distances.max().unwrap()
}

fn jpeg(photo: &RgbaImage, quality: u8) -> Vec<u8> {
    let mut file = Vec::new();
    let encoder = JpegEncoder::new_with_quality(&mut file, quality);
    let photo = DynamicImage::from(photo.clone()).into_rgb8();
    photo.write_with_encoder(encoder).unwrap();
    file
}

fn compressed(photo: &RgbaImage, quality: u8) -> RgbaImage {
    let photo = image::load_from_memory(&jpeg(photo, quality)).unwrap();
    photo.into_rgba8()
}

fn cropped(photo: &RgbaImage, part: f32) -> RgbaImage {
    let [width, height] = [photo.width(), photo.height()].map(|side| (side as f32 * part) as u32);
    let (x, y) = (photo.width() - width, (photo.height() - height) / 2);
    imageops::crop_imm(photo, x, y, width, height).to_image()
}

fn toned(photo: &RgbaImage, curve: impl Fn(f32) -> f32) -> RgbaImage {
    let mut photo = photo.clone();
    for pixel in photo.pixels_mut() {
        for value in &mut pixel.0[..3] {
            *value = (curve(f32::from(*value) / 255.0) * 255.0) as u8;
        }
    }
    photo
}

#[test]
fn test_different_scenes_are_not_similar() {
    let hashes: Vec<_> = scenes()
        .iter()
        .map(|(name, scene)| (name.clone(), hash(scene)))
        .collect();
    for (index, (name, scene)) in hashes.iter().enumerate() {
        let orientations = scene.orientations();
        for (other_name, other) in &hashes[index + 1..] {
            let distance = other.similar_distance(&orientations);
            assert_eq!(distance, None, "{name} and {other_name}");
        }
    }
}

/// Different files with the same pixels have the same hash.
#[test]
fn test_metadata_does_not_count() {
    let dir = tempfile::tempdir().unwrap();
    let (_, scene) = scenes().swap_remove(0);
    let plain = dir.path().join("plain.jpg");
    std::fs::write(&plain, jpeg(&scene, 90)).unwrap();

    let with_profile = dir.path().join("with_metadata.jpg");
    let mut file = std::fs::File::create(&with_profile).unwrap();
    let mut encoder = JpegEncoder::new_with_quality(&mut file, 90);
    // An empty TIFF structure is valid EXIF data.
    encoder
        .set_exif_metadata(b"II*\0\x08\0\0\0\0\0\0\0\0\0".to_vec())
        .unwrap();
    let rgb = DynamicImage::from(scene).into_rgb8();
    rgb.write_with_encoder(encoder).unwrap();

    assert_ne!(
        std::fs::read(&plain).unwrap(),
        std::fs::read(&with_profile).unwrap()
    );
    let [a, b] = [plain, with_profile].map(|path| {
        let photo = decode_reduced(&path).unwrap().image;
        perceptual_hash(&photo).unwrap()
    });
    assert_eq!(a, b);
}

#[test]
fn test_compressed_and_smaller_photos() {
    assert!(largest_distance(|scene| compressed(scene, 80)) <= 8);
    largest_distance(|scene| compressed(scene, 20));
    largest_distance(|scene| {
        let small = imageops::resize(scene, 100, 62, FilterType::Triangle);
        compressed(&small, 70)
    });
    // Larger than the original.
    assert!(largest_distance(|scene| imageops::resize(scene, 600, 375, FilterType::Triangle)) <= 8);
}

#[test]
fn test_edited_photos() {
    largest_distance(|scene| toned(scene, |value| value.powf(0.6)));
    largest_distance(|scene| toned(scene, |value| value.powf(1.7)));
    largest_distance(|scene| {
        let gray = DynamicImage::from(scene.clone()).into_luma8();
        DynamicImage::from(gray).into_rgba8()
    });
}

/// The JPEG of a camera has another contrast than the developed RAW photo, and shows a bit less.
#[test]
fn test_raw_and_jpeg() {
    let camera = |value: f32| (value * 1.1).min(1.0).powf(0.8);
    largest_distance(|scene| compressed(&toned(&cropped(scene, 0.99), camera), 85));
}

#[test]
fn test_crop() {
    largest_distance(|scene| cropped(scene, 0.98));
    // A known limit. Other parts of the photo count too much then.
    let (_, scene) = scenes().swap_remove(0);
    assert!(hash(&scene).distance(&hash(&cropped(&scene, 0.6))) > SIMILAR);
}

/// The orientations of a hash are those of the pixels.
#[test]
fn test_turned_and_mirrored_photos() {
    for (name, scene) in scenes().into_iter().step_by(5) {
        let original = hash(&scene).orientations();
        let turned = imageops::rotate90(&scene);
        let versions = [
            scene.clone(),
            imageops::rotate180(&scene),
            imageops::rotate270(&scene),
            imageops::flip_horizontal(&scene),
            imageops::flip_vertical(&scene),
            imageops::flip_horizontal(&turned),
            imageops::flip_vertical(&turned),
            turned,
        ];
        let mut found = Vec::new();
        for version in versions {
            let hash = hash(&version);
            let distance = |i: &usize| original[*i].distance(&hash);
            let nearest = (0..8).min_by_key(distance).unwrap();
            assert!(distance(&nearest) <= 4, "{name}: {}", distance(&nearest));
            found.push(nearest);
        }
        assert_eq!(found[0], 0);
        found.sort_unstable();
        assert_eq!(found, [0, 1, 2, 3, 4, 5, 6, 7], "{name}");
    }
}

/// A burst has nearly the same photos. The hash finds them as well, so it cannot tell whether a
/// photo is a copy or another shot.
#[test]
fn test_burst() {
    let (_, scene) = scenes().swap_remove(0);
    let frame = |x: u32| {
        let mut frame = imageops::crop_imm(&scene, x, x / 2, 380, 240).to_image();
        // Something small moves through the photo.
        imageops::overlay(
            &mut frame,
            &RgbaImage::from_pixel(8, 12, Rgba([20, 20, 20, 255])),
            100 + 9 * i64::from(x),
            150,
        );
        hash(&frame)
    };
    assert!(frame(0).distance(&frame(4)) <= SIMILAR);
    assert_ne!(frame(0), frame(4));
}

#[test]
fn test_photos_without_content() {
    let photo = |color: &dyn Fn(u32, u32) -> u8| {
        let photo = RgbaImage::from_fn(300, 200, |x, y| {
            let value = color(x, y);
            Rgba([value, value, value, 255])
        });
        perceptual_hash(&photo.into())
    };
    // Black, white, a gradient, a clear sky, noise of the sensor, and half black.
    let noise = |x: u32, y: u32| (x * 7919 + y * 104_729 + x * y * 31) % 13;
    assert_eq!(photo(&|_, _| 0), None);
    assert_eq!(photo(&|_, _| 255), None);
    assert_eq!(photo(&|x, _| (x * 255 / 299) as u8), None);
    assert_eq!(photo(&|x, y| (140 + y / 4 + x / 30) as u8), None);
    assert_eq!(photo(&|x, y| noise(x, y) as u8), None);
    assert_eq!(photo(&|x, _| if x < 150 { 0 } else { 255 }), None);
}

/// Simple drawings that are not related would be similar, because most of their waves are missing.
#[test]
fn test_simple_drawings() {
    let ring = RgbaImage::from_fn(300, 300, |x, y| {
        let distance = (x as f32 - 149.5).hypot(y as f32 - 149.5);
        let value = if (90.0..130.0).contains(&distance) {
            0
        } else {
            255
        };
        Rgba([value, value, value, 255])
    });
    assert_eq!(perceptual_hash(&ring.into()), None);
}

#[test]
fn test_unusual_sizes() {
    let (_, scene) = scenes().swap_remove(0);
    let resized = |width, height| imageops::resize(&scene, width, height, FilterType::Triangle);
    assert_eq!(perceptual_hash(&LinearImage::new(1, 1)), None);
    assert_eq!(perceptual_hash(&resized(1, 1).into()), None);
    // Smaller than the square, and very wide.
    assert!(hash(&scene).distance(&hash(&resized(40, 25))) <= SIMILAR);
    assert!(perceptual_hash(&resized(4000, 20).into()).is_some());
}

/// The same photo has the same hash on every computer. If this fails, increase
/// [`PerceptualHash::VERSION`], because the hashes in catalogs are different.
#[test]
fn test_hash_is_stable() {
    let photo = RgbaImage::from_fn(200, 120, |x, y| {
        let value = |a: u32, b: u32| ((x * x / a + y * b + x * y / 40) % 256) as u8;
        Rgba([value(50, 2), value(80, 1), value(30, 3), 255])
    });
    let text: String = hash(&photo)
        .to_bytes()
        .map(|byte| format!("{byte:02x}"))
        .concat();
    assert_eq!(
        text,
        "001af0e4381a9ca5cc1a558b54e56c1344954cdb5c555555284d285b6c452a5b"
    );
}
