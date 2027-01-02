use image::{Rgba, RgbaImage};

use super::*;
use crate::crop::Pixels;
use crate::models::{FACES, LANDMARKS, Model, PARTS, SKY};

const SIZE: u32 = 600;
/// The eyes and the mouth of the drawing.
const EYES: [[f32; 2]; 2] = [[266.0, 225.0], [334.0, 225.0]];
const MOUTH: [f32; 2] = [300.0, 300.0];

fn is_in_ellipse([x, y]: [f32; 2], center: [f32; 2], radius: [f32; 2]) -> bool {
    ((x - center[0]) / radius[0]).hypot((y - center[1]) / radius[1]) < 1.0
}

/// A simple drawing of a person that looks at the camera.
fn color(at: [f32; 2]) -> [u8; 3] {
    let is_in = |center, radius| is_in_ellipse(at, center, radius);
    for eye in EYES {
        if is_in(eye, [8.0; 2]) {
            return [60, 40, 30];
        } else if is_in(eye, [17.0, 8.0]) {
            return [245; 3];
        } else if is_in([eye[0], eye[1] - 23.0], [22.0, 4.0]) || is_in(eye, [20.0, 11.0]) {
            return [70, 45, 30];
        }
    }
    let shapes: [([f32; 2], [f32; 2], [u8; 3]); 7] = [
        (MOUTH, [28.0, 1.5], [120, 40, 45]),
        (MOUTH, [30.0, 10.0], [180, 70, 75]),
        ([299.0, 268.0], [8.0, 3.0], [190, 135, 110]),
        ([300.0, 240.0], [85.0, 112.0], [224, 172, 140]),
        ([300.0, 215.0], [112.0, 130.0], [70, 45, 30]),
        ([300.0, 560.0], [210.0, 180.0], [40, 70, 140]),
        ([300.0, 350.0], [38.0, 60.0], [205, 150, 120]),
    ];
    let shape = shapes
        .iter()
        .find(|(center, radius, _)| is_in(*center, *radius));
    shape.map_or([150, 170, 190], |(.., color)| *color)
}

fn drawing(place: impl Fn(u32, u32) -> [f32; 2]) -> LinearImage {
    drawing_of(color, place)
}

fn drawing_of(
    color: impl Fn([f32; 2]) -> [u8; 3],
    place: impl Fn(u32, u32) -> [f32; 2],
) -> LinearImage {
    let image = RgbaImage::from_fn(SIZE, SIZE, |x, y| {
        let [red, green, blue] = color(place(x, y));
        Rgba([red, green, blue, 255])
    });
    image.into()
}

/// How far the middle of the points in `numbers` is from a place.
fn distance(face: &Face, numbers: [usize; 2], [x, y]: [f32; 2]) -> f32 {
    let [a, b] = numbers.map(|number| face.points[number]);
    ((a[0] + b[0]) / 2.0 - x).hypot((a[1] + b[1]) / 2.0 - y)
}

#[test]
fn test_finds_a_face() {
    let picture = Picture::new(&drawing(|x, y| [x as f32, y as f32]), MASK_SIDE);
    let faces = faces::find(&picture, 0).unwrap();
    assert_eq!(faces.len(), 1);
    let face = &faces[0];
    assert!((face.center[0] - 300.0).abs() < 15.0, "{:?}", face.center);
    assert!((170.0..300.0).contains(&face.size), "{}", face.size);
    assert!(face.angle.abs() < 0.1);
    for (corners, eye) in [[33, 133], [362, 263]].into_iter().zip(EYES) {
        assert!(distance(face, corners, eye) < 8.0);
    }
    assert!(distance(face, [61, 291], MOUTH) < 12.0);
    assert_eq!(face.portrait.len(), faces::PORTRAIT_SIDE.pow(2) * 3);

    let mut canvas = Canvas::new([SIZE as usize; 2]);
    face.eyes(&mut canvas);
    let at = |[x, y]: [f32; 2]| canvas.values[y as usize * SIZE as usize + x as usize];
    assert_eq!([at(EYES[0]), at(EYES[1]), at(MOUTH)], [1.0, 1.0, 0.0]);
}

#[test]
fn test_tells_how_far_eyes_are_open() {
    let open = drawing(|x, y| [x as f32, y as f32]);
    // The upper eyelid reaches down to the lashes.
    let closed = drawing_of(
        |[x, y]| {
            for [across, down] in EYES {
                let lid = [across, down + 2.0];
                if is_in_ellipse([x, y], lid, [19.0, 7.0]) {
                    return [205, 150, 120];
                } else if y > down && is_in_ellipse([x, y], lid, [20.0, 10.0]) {
                    return [50, 30, 20];
                } else if is_in_ellipse([x, y], [across, down], [20.0, 11.0]) {
                    return [224, 172, 140];
                }
            }
            color([x, y])
        },
        |x, y| [x as f32, y as f32],
    );
    let [open, closed] = [open, closed].map(|image| {
        let faces = find_faces(&image).unwrap();
        assert_eq!(faces.len(), 1);
        faces[0]
    });
    assert!((open.center[0] - 0.5).abs() < 0.03 && (0.25..0.5).contains(&open.size));
    let [open, closed] = [open, closed].map(|face| face.openness.unwrap());
    assert!(are_eyes_closed(closed, open), "{closed} {open}");
    assert!(!are_eyes_closed(open, open), "{open}");

    // The same face is small in a wide photo.
    let small = LinearImage::from(RgbaImage::from_fn(SIZE * 12, SIZE, |x, y| {
        let [red, green, blue] = color([x as f32, y as f32]);
        Rgba([red, green, blue, 255])
    }));
    let faces = find_faces(&small).unwrap();
    assert!(faces.iter().all(|face| face.openness.is_none()));
}

#[test]
fn test_finds_a_face_in_a_photo_that_has_to_be_turned() {
    // Its left side has to be at the top.
    let last = SIZE - 1;
    let image = drawing(|x, y| [(last - y) as f32, x as f32]);
    let picture = Picture::new(&image, MASK_SIDE);
    let faces = faces::find(&picture, 1).unwrap();
    assert_eq!(faces.len(), 1);
    let mouth = [MOUTH[1], last as f32 - MOUTH[0]];
    assert!(distance(&faces[0], [61, 291], mouth) < 12.0);
}

#[test]
fn test_nobody_in_an_empty_photo() {
    let grey = LinearImage::from(RgbaImage::from_pixel(90, 60, Rgba([90, 90, 90, 255])));
    let people = People::find(&grey, 0).unwrap();
    assert_eq!(people.portraits().count(), 0);
    assert!(
        people
            .mask(&[PersonPart::Eyes, PersonPart::Hair], &[])
            .is_none()
    );
}

/// The networks calculate the same as with the runtime that they were made for (LiteRT, and
/// ONNX Runtime for the sky).
#[test]
fn test_networks_are_converted_correctly() {
    let check = |model: &Model, side: usize, expected: [f32; 3], tolerance: f32| {
        let places = (0..side).flat_map(|y| (0..side).map(move |x| (x, y)));
        let value = |x: usize, y: usize, c: usize| ((x * x / 9 + y * 7 + c * 40) % 256) as f32;
        let values = places.map(|(x, y)| std::array::from_fn(|c| value(x, y, c) / 255.0));
        let pixels = Pixels {
            side,
            values: values.collect(),
        };
        let results = model.run(&pixels).unwrap();
        let longest = results.iter().max_by_key(|values| values.len()).unwrap();
        let places = [100, longest.len() / 2, longest.len() - 7];
        for (place, expected) in places.into_iter().zip(expected) {
            let found = longest[place];
            assert!((found - expected).abs() < tolerance, "{found} {expected}");
        }
    };
    check(&FACES, 192, [-5.66, -3.134, 3.08], 0.02);
    check(&LANDMARKS, 256, [124.615, 85.532, 8.083], 0.1);
    check(&PARTS, 256, [-0.127, 2.487, -1.764], 0.1);
    check(&SKY, 256, [0.0024, 0.9322, 0.0059], 0.01);
}

/// Blue sky above hills, and its reflection in a lake below.
fn landscape(at: [f32; 2]) -> [u8; 3] {
    let [x, y] = at.map(|part| part / SIZE as f32);
    let sky = |height: f32| [90.0 + 100.0 * height, 140.0 + 75.0 * height, 215.0];
    let shore = 0.42 + 0.06 * (x * 9.0).sin();
    let color = if y < shore {
        sky(y)
    } else if y < 0.6 {
        // Grass is not smooth.
        let noise = ((at[0] * 12.9898 + at[1] * 78.233).sin() * 43_758.547).fract();
        [50.0, 75.0, 30.0].map(|value| value + noise * 15.0)
    } else {
        sky(1.2 - y).map(|value| value * 0.7)
    };
    color.map(|value| value as u8)
}

#[test]
fn test_finds_the_sky_above_the_horizon() {
    let last = SIZE - 1;
    let upright = drawing_of(landscape, |x, y| [x as f32, y as f32]);
    // Its left side has to be at the top.
    let turned = drawing_of(landscape, |x, y| [(last - y) as f32, x as f32]);
    for (image, quarter_turns) in [(upright, 0), (turned, 1)] {
        let mask = find_sky(&image, quarter_turns).unwrap().unwrap();
        let at = |x: f32, y: f32| {
            let [x, y] = if quarter_turns == 0 {
                [x, y]
            } else {
                [y, 1.0 - x]
            };
            let [column, row] = [(x, mask.width()), (y, mask.height())]
                .map(|(part, side)| (part * side as f32) as usize);
            mask.values()[row * mask.width() as usize + column]
        };
        for x in [0.1, 0.5, 0.9] {
            assert!(at(x, 0.1) > 230 && at(x, 0.3) > 230, "{quarter_turns} {x}");
            assert!(at(x, 0.55) < 25 && at(x, 0.8) < 25, "{quarter_turns} {x}");
        }
    }
}

#[test]
fn test_no_sky_in_a_photo_of_grass() {
    // The part of the drawing with the hills.
    let grass = |[x, y]: [f32; 2]| landscape([x, SIZE as f32 * 0.5 + y * 0.09]);
    let image = drawing_of(grass, |x, y| [x as f32, y as f32]);
    assert!(find_sky(&image, 0).unwrap().is_none());
}

/// The color of each place, if something is there.
type Background = dyn Fn([f32; 2]) -> Option<[u8; 3]>;

/// The drawing of a person with something in the background, and with twice as many pixels.
fn person(background: impl Fn([f32; 2]) -> Option<[u8; 3]>) -> LinearImage {
    let image = RgbaImage::from_fn(2 * SIZE, 2 * SIZE, |x, y| {
        let at = [x as f32 / 2.0, y as f32 / 2.0];
        let color = color(at);
        let is_background = color == [150, 170, 190];
        let [red, green, blue] = background(at).filter(|_| is_background).unwrap_or(color);
        Rgba([red, green, blue, 255])
    });
    image.into()
}

/// Find the person of the drawing, with its hair, face, and clothes.
fn find_drawn() -> People {
    let mut people = People::find(&drawing(|x, y| [x as f32, y as f32]), 0).unwrap();
    assert_eq!(people.portraits().count(), 1);
    people.areas = Areas::known([SIZE as usize; 2], |at| {
        let at = at.map(|value| value as f32);
        if is_in_ellipse(at, [300.0, 240.0], [85.0, 112.0]) {
            Some(Class::FaceSkin)
        } else if is_in_ellipse(at, [300.0, 215.0], [112.0, 130.0]) {
            Some(Class::Hair)
        } else {
            is_in_ellipse(at, [300.0, 560.0], [210.0, 180.0]).then_some(Class::Clothes)
        }
    });
    people
}

#[test]
fn test_soft_areas_of_a_face() {
    let people = find_drawn();
    let mask = |part| people.mask(&[part], &[]).unwrap();
    let parts = [
        PersonPart::UnderEyes,
        PersonPart::FaceHighlights,
        PersonPart::FaceShadows,
    ];
    let masks = parts.map(mask);
    let at = |number: usize, [x, y]: [f32; 2]| {
        let mask: &MaskImage = &masks[number];
        mask.values()[y as usize * mask.width() as usize + x as usize]
    };
    for [x, y] in EYES {
        assert!(at(0, [x, y + 20.0]) > 100, "below the eye");
        assert_eq!(at(0, [x, y]), 0, "the eye");
        assert_eq!(at(0, [x, y - 23.0]), 0, "the eyebrow");
    }
    assert!(at(1, [300.0, 170.0]) > 100, "forehead");
    let side = |number: usize, from: f32, to: f32| {
        let places = (from as u32..to as u32).map(|x| at(number, [x as f32, 285.0]));
        places.max().unwrap()
    };
    assert!(side(2, 215.0, 260.0) > 60 && side(2, 340.0, 385.0) > 60);
    assert!(side(1, 290.0, 310.0) == 0);
    for number in 0..parts.len() {
        for place in [[300.0, 100.0], [30.0, 30.0], [300.0, 560.0], MOUTH] {
            assert_eq!(at(number, place), 0, "{number} {place:?}");
        }
    }
    // Without people, there is nothing to select.
    let grey = LinearImage::from(RgbaImage::from_pixel(90, 60, Rgba([90, 90, 90, 255])));
    let nobody = People::find(&grey, 0).unwrap();
    assert!(nobody.mask(&parts, &[]).is_none());
    assert!(nobody.stray_hairs(&grey, 1.0).unwrap().is_empty());
}

/// Two bent hairs at the sides of the hair.
fn two_hairs([x, y]: [f32; 2]) -> Option<[u8; 3]> {
    let left = (y - 120.0 - (x - 200.0).powi(2) / 180.0).abs() < 0.7;
    let right = (y - 130.0 - (x - 400.0).powi(2) / 220.0).abs() < 0.7;
    let is_hair = (left && (165.0..225.0).contains(&x)) || (right && (375.0..440.0).contains(&x));
    is_hair.then_some([70, 45, 30])
}

#[test]
fn test_finds_hairs_that_stick_out() {
    let image = person(two_hairs);
    let people = find_drawn();
    let found = people.stray_hairs(&image, 0.5).unwrap();
    for [x, y] in [[185.0, 121.25], [425.0, 132.8]] {
        let is_near = |line: &Line| {
            line.points.windows(2).any(|pair| {
                (0..=20).any(|step| {
                    let part = step as f32 / 20.0;
                    let [a, b] = [0, 1].map(|axis| {
                        let [from, to] = [pair[0][axis], pair[1][axis]];
                        (from + (to - from) * part) * SIZE as f32
                    });
                    (a - x).hypot(b - y) < 4.0
                })
            })
        };
        assert!(found.iter().any(is_near), "{x} {y} {found:?}");
    }
    assert!(found.len() <= 4, "{found:?}");
    assert!(found.iter().all(|line| line.radius * (SIZE as f32) < 5.0));
}

#[test]
fn test_hairs_in_front_of_skin_and_clothes_stay() {
    let image = person(two_hairs);
    let mut people = find_drawn();
    assert!(!people.stray_hairs(&image, 0.5).unwrap().is_empty());
    // The same lines, but what is behind them is not the background.
    for class in [Class::FaceSkin, Class::BodySkin, Class::Clothes] {
        people.areas = Areas::known([SIZE as usize; 2], |at| {
            let at = at.map(|value| value as f32);
            let is_hair = is_in_ellipse(at, [300.0, 215.0], [112.0, 130.0]);
            Some(if is_hair { Class::Hair } else { class })
        });
        let found = people.stray_hairs(&image, 0.5).unwrap();
        assert!(found.is_empty(), "{class:?}: {found:?}");
    }
}

#[test]
fn test_other_lines_are_no_hairs() {
    // Each drawing has only one reason why its lines are no hairs.
    let leaves = |[x, y]: [f32; 2]| {
        let bent = y + 7.0 * (x / 12.0).sin();
        let is_line = bent.rem_euclid(16.0) < 1.5 && x.rem_euclid(60.0) < 50.0;
        is_line.then_some([70, 45, 30])
    };
    let edge = |[x, y]: [f32; 2]| {
        let is_line = (y - 150.0 - 0.1 * x).abs() < 0.7 && x > 140.0;
        is_line.then_some([70, 45, 30])
    };
    let away = |[x, y]: [f32; 2]| {
        let line = (y - 60.0 - (x - 60.0).powi(2) / 150.0).abs() < 0.7;
        (line && x < 100.0).then_some([70, 45, 30])
    };
    // The mask of the hair can end a bit before the hair.
    let outline = |at: [f32; 2]| {
        let is_within = |more: f32| is_in_ellipse(at, [300.0, 215.0], [112.0 + more, 130.0 + more]);
        let is_part = (205.0..270.0).contains(&at[0]) && at[1] < 215.0;
        (is_part && is_within(4.7) && !is_within(3.3)).then_some([70, 45, 30])
    };
    let short = |[x, y]: [f32; 2]| {
        let is_line = (y - 150.0 - 0.15 * x).abs() < 0.7 && (170.0..205.0).contains(&x);
        is_line.then_some([70, 45, 30])
    };
    let empty = |_: [f32; 2]| None;
    let backgrounds: [(&str, &Background); 6] = [
        ("nothing", &empty),
        ("leaves", &leaves),
        ("an edge", &edge),
        ("a short edge", &short),
        ("a line that is not at the head", &away),
        ("a strand along the hair", &outline),
    ];
    let people = find_drawn();
    for (name, background) in backgrounds {
        let found = people.stray_hairs(&person(background), 0.5).unwrap();
        assert!(found.is_empty(), "{name}: {found:?}");
    }
}
