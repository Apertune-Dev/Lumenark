//! Tests with drawings. The evaluation with real photos is the example `faces` of `lumenark-people`.

use image::{Rgb, RgbImage, imageops};
use lumenark_core::ImageFormat;

use super::*;

const SIZE: u32 = 600;
/// What people look like in [`photo_of`].
const OPEN: [f32; 2] = [0.3; 2];
const CLOSED: [f32; 2] = [0.05; 2];

/// A simple drawing of somebody who looks at the camera, in front of a wall with a pattern.
pub(crate) fn portrait(has_closed_eyes: bool) -> RgbImage {
    let is_in = |[x, y]: [f32; 2], center: [f32; 2], radius: [f32; 2]| {
        ((x - center[0]) / radius[0]).hypot((y - center[1]) / radius[1]) < 1.0
    };
    RgbImage::from_fn(SIZE, SIZE, |x, y| {
        let at = [x as f32, y as f32];
        for eye in [[260.0, 225.0], [340.0, 225.0]] {
            if has_closed_eyes {
                // The upper eyelid reaches down to the lashes.
                let lid = [eye[0], eye[1] + 2.0];
                if is_in(at, lid, [19.0, 7.0]) {
                    return Rgb([205, 150, 120]);
                } else if at[1] > eye[1] && is_in(at, lid, [20.0, 10.0]) {
                    return Rgb([50, 30, 20]);
                }
            } else if is_in(at, eye, [8.0; 2]) {
                return Rgb([60, 40, 30]);
            } else if is_in(at, eye, [17.0, 8.0]) {
                return Rgb([245; 3]);
            } else if is_in(at, eye, [20.0, 11.0]) {
                return Rgb([70, 45, 30]);
            }
            if is_in(at, [eye[0], eye[1] - 23.0], [22.0, 4.0]) {
                return Rgb([70, 45, 30]);
            }
        }
        let mouth = [300.0, 300.0];
        let shapes: [([f32; 2], [f32; 2], [u8; 3]); 7] = [
            (mouth, [28.0, 1.5], [120, 40, 45]),
            (mouth, [30.0, 10.0], [180, 70, 75]),
            ([299.0, 268.0], [8.0, 3.0], [190, 135, 110]),
            ([300.0, 240.0], [85.0, 112.0], [224, 172, 140]),
            ([300.0, 215.0], [112.0, 130.0], [70, 45, 30]),
            ([300.0, 560.0], [210.0, 180.0], [40, 70, 140]),
            ([300.0, 350.0], [38.0, 60.0], [205, 150, 120]),
        ];
        let mut shapes = shapes.iter();
        let shape = shapes.find(|(center, radius, _)| is_in(at, *center, *radius));
        // A part without a pattern shows how much noise there is, like in most photos.
        let wall = match x {
            0..100 => 150,
            _ => 120 + 60 * ((x / 9 + y / 7) % 2) as u8,
        };
        Rgb(shape.map_or([wall, wall, wall + 20], |(.., color)| *color))
    })
}

/// Blur only the head, or everything else.
fn blurred(photo: &RgbImage, is_head: bool) -> RgbImage {
    let blurred = imageops::blur(photo, 3.0);
    RgbImage::from_fn(SIZE, SIZE, |x, y| {
        let is_in_head = (x as f32 - 300.0).hypot(y as f32 - 220.0) < 150.0;
        let from = if is_in_head == is_head {
            &blurred
        } else {
            photo
        };
        *from.get_pixel(x, y)
    })
}

fn face(x: f32, size: f32, openness: f32) -> MeasuredFace {
    MeasuredFace {
        look: FaceLook {
            center: [x, 0.4],
            size,
            openness: Some(openness),
        },
        sharpness: None,
    }
}

/// People from left to right, with how far their eyes are open. `moved` is how far the camera moved.
fn photo_of(openness: &[f32], moved: f32) -> Measured {
    let faces = openness.iter().zip(1_u8..);
    Measured {
        is_known: true,
        shape: [1.0, 0.75],
        faces: faces
            .map(|(openness, number)| face(f32::from(number) * 0.2 + moved, 0.1, *openness))
            .collect(),
        ..Measured::default()
    }
}

fn closed_eyes(hints: &[PhotoHint]) -> Vec<usize> {
    hints.iter().map(|hint| hint.closed_eyes).collect()
}

fn best(hints: &[PhotoHint]) -> Vec<bool> {
    hints.iter().map(|hint| hint.is_best).collect()
}

#[test]
fn test_files_with_closed_eyes_and_blurred_faces() {
    let dir = tempfile::tempdir().unwrap();
    let photo = |name: &str, picture: &RgbImage| {
        let path = dir.path().join(name);
        picture.save(&path).unwrap();
        ImageRef::new(path, SIZE, SIZE, ImageFormat::Png, name.into())
    };
    let photos = [
        photo("closed.png", &portrait(true)),
        photo("blurred.png", &blurred(&portrait(false), true)),
        photo("good.png", &blurred(&portrait(false), false)),
    ];
    let progress = ImportProgress::default();
    let hints = photo_hints(&photos, true, &progress).unwrap();
    assert_eq!(closed_eyes(&hints), [1, 0, 0]);
    assert_eq!(best(&hints), [false, false, true]);
    // The background is sharper in the other one.
    let sharper = [1, 2].map(|index| hints[index].sharper);
    assert_eq!(sharper, [None, Some(SharpPart::Faces)]);
    let [x, y] = hints[2].faces[0].center;
    assert!((x - 0.5).abs() < 0.03 && (y - 0.4).abs() < 0.04, "{x} {y}");

    let hints = photo_hints(&photos, false, &progress).unwrap();
    let is_unknown = |hint: &PhotoHint| hint.faces.is_empty() && hint.closed_eyes == 0;
    assert!(hints.iter().all(is_unknown));

    let mut missing = photos[2].clone();
    (missing.path, missing.file_hash) = (dir.path().join("missing.png"), "missing".into());
    let hints = photo_hints(&[photos[1].clone(), missing], true, &progress).unwrap();
    assert!(hints.iter().all(|hint| hint.sharper.is_none()));
    let same = [photos[0].clone(), photos[0].clone()];
    assert_eq!(
        photo_hints(&same, true, &progress),
        Some(vec![PhotoHint::default(); 2])
    );
    progress.cancel();
    assert_eq!(photo_hints(&photos, true, &progress), None);
}

#[test]
fn test_eyes_of_blurred_faces_are_not_judged() {
    let closed = portrait(true);
    let photos = [blurred(&closed, true), closed.clone(), portrait(false)].map(|photo| {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.png");
        photo.save(&path).unwrap();
        Measured::new(&path, false, true)
    });
    let openness = |photo: &Measured| photo.faces[0].look.openness.unwrap();
    assert!(are_eyes_closed(openness(&photos[0]), openness(&photos[2])));
    assert_eq!(closed_eyes(&compare(&photos)), [0, 1, 0]);
    // Nobody knows about the blurred one, so it is no better start.
    assert_eq!(best(&compare(&photos)), [false, false, true]);
    assert_eq!(best(&compare(&photos[..2])), [false, true]);
}

#[test]
fn test_photos_of_other_sizes_do_not_hide_blurred_faces() {
    let sharp = portrait(false);
    let filter = imageops::FilterType::Lanczos3;
    let large = imageops::resize(&blurred(&sharp, true), 1000, 1000, filter);
    let photos = [large, blurred(&sharp, true), sharp].map(|photo| {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.png");
        photo.save(&path).unwrap();
        Measured::new(&path, false, true)
    });
    let hints = compare(&photos);
    let sharper: Vec<_> = hints.iter().map(|hint| hint.sharper).collect();
    assert_eq!(sharper, [None, None, Some(SharpPart::Faces)]);
    assert_eq!(
        best(&hints),
        [false, false, true],
        "nobody knows about the large one"
    );
}

#[test]
fn test_closed_eyes_of_several_people() {
    let [open, closed] = [OPEN[0], CLOSED[0]];
    // Nobody has open eyes in all photos.
    let photos = [
        [closed, closed, open],
        [open, open, closed],
        [closed, open, closed],
    ];
    let hints = compare(&photos.map(|photo| photo_of(&photo, 0.0)));
    assert_eq!(closed_eyes(&hints), [2, 1, 2]);
    assert_eq!(best(&hints), [false, true, false]);

    let hints = compare(&[OPEN, OPEN].map(|photo| photo_of(&photo, 0.0)));
    assert_eq!(best(&hints), [false, false], "both are equally good");
    assert_eq!(compare(&[]), []);
}

#[test]
fn test_narrow_eyes_are_compared_with_the_same_person() {
    // The camera moved by nearly the distance of two people.
    let photos = [photo_of(&[0.11, 0.3], 0.0), photo_of(&[0.12, 0.11], 0.12)];
    let hints = compare(&photos);
    assert_eq!(closed_eyes(&hints), [0, 1]);
    let people = |hint: &PhotoHint| {
        hint.faces
            .iter()
            .map(|face| face.person)
            .collect::<Vec<_>>()
    };
    assert_eq!([people(&hints[0]), people(&hints[1])], [[0, 1], [0, 1]]);
}

#[test]
fn test_people_in_the_background_and_crowds_do_not_count() {
    let mut photos = [photo_of(&OPEN, 0.0), photo_of(&OPEN, 0.0)];
    photos[1].faces.push(face(0.8, 0.03, CLOSED[0]));
    assert_eq!(closed_eyes(&compare(&photos)), [0, 0]);

    let crowd = |openness: f32| Measured {
        is_known: true,
        shape: [1.0, 0.75],
        faces: (0..30)
            .map(|i| face(i as f32 / 30.0, 0.03, openness))
            .collect(),
        ..Measured::default()
    };
    assert_eq!(
        closed_eyes(&compare(&[crowd(OPEN[0]), crowd(CLOSED[0])])),
        [0, 0]
    );
}

#[test]
fn test_somebody_who_is_hidden_is_not_better_than_closed_eyes() {
    let hidden = photo_of(&OPEN[..1], 0.0);
    let photos = [hidden, photo_of(&OPEN, 0.0), photo_of(&OPEN, 0.0)];
    assert_eq!(best(&compare(&photos)), [false, true, true]);
    // Nor if there are only two photos.
    let photos = [photo_of(&CLOSED[..1], 0.0), photo_of(&[], 0.0)];
    assert_eq!(best(&compare(&photos)), [false; 2]);
    // A file that cannot be read is no start at all.
    let photos = [Measured::default(), photo_of(&CLOSED[..1], 0.0)];
    assert_eq!(best(&compare(&photos)), [false, true]);
    // A face that only one photo has is probably none.
    let photos = [
        photo_of(&OPEN[..1], 0.0),
        photo_of(&OPEN, 0.0),
        photo_of(&OPEN[..1], 0.0),
    ];
    assert_eq!(best(&compare(&photos)), [false; 3]);
}

#[test]
fn test_whole_photos_count_without_faces() {
    let dir = tempfile::tempdir().unwrap();
    // Stripes with soft or hard edges.
    let photo = |name: &str, blur: f32| {
        let path = dir.path().join(name);
        let picture = RgbImage::from_fn(600, 400, |x, y| {
            let stripe = (x % 24) as f32 + (y % 7) as f32 / 7.0;
            let edge = ((stripe - 12.0).abs() - 6.0) / blur;
            Rgb([(40.0 + 160.0 * (0.5 + edge).clamp(0.0, 1.0)) as u8; 3])
        });
        picture.save(&path).unwrap();
        ImageRef::new(path, 600, 400, ImageFormat::Png, name.into())
    };
    let [soft, sharp] = [photo("soft.png", 9.0), photo("sharp.png", 1.0)];
    let mut missing = sharp.clone();
    (missing.path, missing.file_hash) = (dir.path().join("missing.png"), "missing".into());
    let find = |photos: &[&ImageRef]| {
        let photos: Vec<_> = photos.iter().map(|photo| (*photo).clone()).collect();
        let hints = photo_hints(&photos, true, &ImportProgress::default()).unwrap();
        let hints = hints.into_iter().map(|hint| (hint.sharper, hint.is_best));
        hints.collect::<Vec<_>>()
    };
    let (marked, nothing) = ((Some(SharpPart::Photo), true), (None, false));
    assert_eq!(find(&[&soft, &sharp]), [nothing, marked]);
    assert_eq!(find(&[&soft, &missing, &sharp]), [nothing, nothing, marked]);
    assert_eq!(find(&[&missing, &soft, &sharp]), [nothing, nothing, marked]);
    assert_eq!(find(&[&missing, &sharp]), [nothing, (None, true)]);
}
