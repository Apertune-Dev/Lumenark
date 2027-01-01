//! Tests with generated pictures. The evaluation with real bursts is `examples/sharpness`.

use image::imageops;
use image::{Rgba, RgbaImage};

use super::*;

/// Numbers that look random, below `limit`.
fn random(state: &mut u32, limit: u32) -> u32 {
    *state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    (*state >> 8) % limit
}

/// Rectangles of all sizes on top of each other. Photos have similar edges and details.
fn scene(mut state: u32) -> RgbaImage {
    let (width, height) = (480, 330);
    let mut photo = RgbaImage::from_pixel(width, height, Rgba([120, 120, 120, 255]));
    for step in 0..3000 {
        // The large ones come first.
        let side = 3 + 1200 / (step / 12 + 8);
        let [x, y] = [width, height].map(|length| random(&mut state, length));
        let color = [(); 3].map(|()| 30 + random(&mut state, 180) as u8);
        for y in y..(y + side).min(height) {
            for x in x..(x + side * 3 / 2).min(width) {
                photo.put_pixel(x, y, Rgba([color[0], color[1], color[2], 255]));
            }
        }
    }
    photo
}

fn scenes() -> [RgbaImage; 2] {
    [1, 2].map(scene)
}

fn sharpness(photo: &RgbaImage) -> Sharpness {
    Sharpness::new(&photo.clone().into()).unwrap()
}

#[test]
fn test_blurred_photos_are_less_sharp() {
    for scene in scenes() {
        let blurred = sharpness(&imageops::blur(&scene, 2.5));
        let more = sharpness(&imageops::blur(&scene, 4.0));
        let scene = sharpness(&scene);
        let difference = scene.compared_to(&blurred).unwrap();
        assert!(difference > Sharpness::CLEAR_DIFFERENCE, "{difference}");
        assert_eq!(blurred.compared_to(&scene), Some(-difference));
        assert!(scene.compared_to(&more).unwrap() > difference);
        assert_eq!(scene.compared_to(&scene), Some(0.0));
    }
}

#[test]
fn test_light_noise_and_small_crops_do_not_count() {
    for scene in scenes() {
        let original = sharpness(&scene);
        let mut darker = scene.clone();
        let mut noisy = scene.clone();
        let mut state = 1;
        for (dark, noise) in darker.pixels_mut().zip(noisy.pixels_mut()) {
            let Rgba([red, green, blue, _]) = *dark;
            *dark = Rgba([red, green, blue, 0].map(|value| (f32::from(value) * 0.8) as u8));
            dark.0[3] = u8::MAX;
            let change = random(&mut state, 9) as i16 - 4;
            for value in &mut noise.0[..3] {
                *value = (i16::from(*value) + change).clamp(0, 255) as u8;
            }
        }
        let (width, height) = scene.dimensions();
        let crop = imageops::crop_imm(&scene, 9, 7, width - 20, height - 15).to_image();
        for (name, other) in [("darker", darker), ("noisy", noisy), ("crop", crop)] {
            let difference = original.compared_to(&sharpness(&other)).unwrap();
            assert!(
                difference.abs() < Sharpness::CLEAR_DIFFERENCE,
                "{name} {difference}"
            );
        }
    }
}

#[test]
fn test_photos_that_cannot_be_compared() {
    let photo = &scene(1);
    let (width, height) = photo.dimensions();
    let part = imageops::crop_imm(photo, 0, 0, width * 2 / 3, height).to_image();
    assert_eq!(sharpness(photo).compared_to(&sharpness(&part)), None);

    let empty = RgbaImage::from_pixel(width, height, Rgba([90, 90, 90, 255]));
    assert_eq!(sharpness(photo).compared_to(&sharpness(&empty)), None);
    assert_eq!(sharpness(&empty).compared_to(&sharpness(&empty)), None);
    for [width, height] in [[1000, 100], [10, 10], [5000, 30]] {
        let narrow = RgbaImage::new(width, height).into();
        assert_eq!(Sharpness::new(&narrow), None);
        assert_eq!(Sharpness::of_areas(&narrow, &[([5.0; 2], 8.0)]), [None]);
    }
}

#[test]
fn test_large_photos_are_reduced() {
    let light = Plane::of(&RgbaImage::new(6000, 4000).into(), MAX_SIDE);
    assert_eq!([light.width, light.height], [2000, 1333]);
    let light = Plane::of(&RgbaImage::new(2048, 300).into(), MAX_SIDE);
    assert_eq!([light.width, light.height], [2048, 300]);
}

#[test]
fn test_areas_are_compared_without_the_rest() {
    let of_area = |photo: &RgbaImage, center: [f32; 2], side: f32| {
        let mut areas = Sharpness::of_areas(&photo.clone().into(), &[(center, side)]);
        areas.pop().unwrap()
    };
    for mut scene in scenes() {
        // Like most photos, it has places without details, which show how much noise there is.
        for (x, _, pixel) in scene.enumerate_pixels_mut().filter(|(_, y, _)| *y >= 270) {
            let grey = (30 + x / 16 * 6) as u8;
            *pixel = Rgba([grey, grey, grey, 255]);
        }
        let (center, side) = ([200.0, 150.0], 160.0);
        let area = of_area(&scene, center, side).unwrap();
        // Only the surroundings are blurred, or only the area.
        let blurred = imageops::blur(&scene, 2.5);
        let [x, y, size] = [110, 60, 180];
        let paste = |to: &RgbaImage, from: &RgbaImage| {
            let mut photo = to.clone();
            let part = imageops::crop_imm(from, x, y, size, size).to_image();
            imageops::replace(&mut photo, &part, i64::from(x), i64::from(y));
            photo
        };
        let surroundings = of_area(&paste(&blurred, &scene), center, side).unwrap();
        let difference = area.compared_to(&surroundings).unwrap();
        assert!(
            difference.abs() < Sharpness::CLEAR_DIFFERENCE,
            "{difference}"
        );
        let less = of_area(&paste(&scene, &blurred), center, side).unwrap();
        let difference = area.compared_to(&less).unwrap();
        assert!(difference > Sharpness::CLEAR_DIFFERENCE, "{difference}");
        assert_eq!(less.compared_to(&area), Some(-difference));

        // Nothing is left to compare after strong blur.
        let empty = of_area(&imageops::blur(&scene, 20.0), center, side).unwrap();
        assert!(area.compared_to(&empty).unwrap() > Sharpness::CLEAR_DIFFERENCE);
        assert!(empty.compared_to(&area).unwrap() < -Sharpness::CLEAR_DIFFERENCE);

        // The face is a little larger in the other photo, or much.
        assert!(
            area.compared_to(&of_area(&scene, center, 170.0).unwrap())
                .is_some()
        );
        assert!(
            area.compared_to(&of_area(&scene, center, 240.0).unwrap())
                .is_none()
        );
        assert_eq!(of_area(&scene, center, 40.0), None, "too small");
        assert_eq!(of_area(&scene, [60.0, 150.0], side), None, "not inside");
        assert_eq!(of_area(&scene, [460.0, 150.0], side), None, "not inside");
    }
    assert!(Sharpness::of_areas(&scene(1).into(), &[]).is_empty());
}
