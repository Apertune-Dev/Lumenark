//! Versions of a photo that should be found.

use image::codecs::jpeg::JpegEncoder;
use image::imageops::{self, FilterType};
use image::{DynamicImage, Rgba, RgbaImage};

pub fn all(photo: &RgbaImage) -> Vec<(&'static str, RgbaImage)> {
    let (width, height) = photo.dimensions();
    let resized = |scale: f32| {
        let [width, height] = [width, height].map(|side| ((side as f32 * scale) as u32).max(1));
        imageops::resize(photo, width, height, FilterType::Triangle)
    };
    vec![
        ("JPEG quality 80", jpeg(photo, 80)),
        ("JPEG quality 30", jpeg(photo, 30)),
        ("Half the size, JPEG quality 80", jpeg(&resized(0.5), 80)),
        (
            "Quarter of the size, JPEG quality 60",
            jpeg(&resized(0.25), 60),
        ),
        ("Brighter", toned(photo, |value| value.powf(0.6))),
        ("Darker", toned(photo, |value| value.powf(1.7))),
        (
            "More contrast",
            toned(photo, |value| {
                let curve = value * value * (3.0 - 2.0 * value);
                curve * 0.8 + value * 0.2
            }),
        ),
        ("Black and white", gray(photo)),
        ("Tilted by 1°", tilted(photo, 1.0)),
        ("Tilted by 3°", tilted(photo, 3.0)),
        ("Crop, 2% removed", cropped(photo, [0.98, 0.98])),
        ("Crop, 5% removed", cropped(photo, [0.95, 0.95])),
        ("Crop, 10% removed", cropped(photo, [0.9, 0.9])),
        ("Crop, 20% removed", cropped(photo, [0.8, 0.8])),
        (
            "Crop, 15% of the height removed",
            cropped(photo, [1.0, 0.85]),
        ),
        ("Turned by 90°", jpeg(&imageops::rotate90(photo), 80)),
        ("Turned by 180°", jpeg(&imageops::rotate180(photo), 80)),
        ("Mirrored", jpeg(&imageops::flip_horizontal(photo), 80)),
    ]
}

fn jpeg(photo: &RgbaImage, quality: u8) -> RgbaImage {
    let mut file = Vec::new();
    let photo = DynamicImage::from(photo.clone()).into_rgb8();
    let encoder = JpegEncoder::new_with_quality(&mut file, quality);
    photo
        .write_with_encoder(encoder)
        .expect("writing to memory");
    let photo = image::load_from_memory(&file).expect("a valid file");
    photo.into_rgba8()
}

fn toned(photo: &RgbaImage, curve: fn(f32) -> f32) -> RgbaImage {
    let mut photo = photo.clone();
    for pixel in photo.pixels_mut() {
        for value in &mut pixel.0[..3] {
            *value = (curve(f32::from(*value) / 255.0) * 255.0).round() as u8;
        }
    }
    photo
}

fn gray(photo: &RgbaImage) -> RgbaImage {
    let gray = DynamicImage::from(photo.clone()).into_luma8();
    DynamicImage::from(gray).into_rgba8()
}

/// More is removed on one side than on the other, as in most crops.
fn cropped(photo: &RgbaImage, parts: [f32; 2]) -> RgbaImage {
    let size = [photo.width(), photo.height()];
    let new = [0, 1].map(|i| ((size[i] as f32 * parts[i]) as u32).max(1));
    let start = [0, 1].map(|i| ((size[i] - new[i]) as f32 * 0.7) as u32);
    imageops::crop_imm(photo, start[0], start[1], new[0], new[1]).to_image()
}

/// Turn the photo, and cut off the empty corners.
fn tilted(photo: &RgbaImage, degrees: f32) -> RgbaImage {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let [width, height] = [photo.width() as f32, photo.height() as f32];
    let scale = 1.0 / (cos + sin * (width / height).max(height / width));
    let mut result = RgbaImage::new((width * scale) as u32, (height * scale) as u32);
    let center = [result.width() as f32 / 2.0, result.height() as f32 / 2.0];
    for (x, y, pixel) in result.enumerate_pixels_mut() {
        let [x, y] = [x as f32 - center[0], y as f32 - center[1]];
        let position = [
            x * cos - y * sin + width / 2.0,
            x * sin + y * cos + height / 2.0,
        ];
        *pixel = imageops::interpolate_bilinear(photo, position[0], position[1])
            .unwrap_or(Rgba([0, 0, 0, 255]));
    }
    result
}
