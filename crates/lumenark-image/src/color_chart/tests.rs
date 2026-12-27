use std::sync::Arc;

use flashraw::CameraProfile as ProfileData;
use half::f16;
use lumenark_core::{CameraProfile, EditGraph, ImageId, WhiteBalance};

use super::*;
use crate::camera_profile::CameraResponse;
use crate::color::inverse;
use crate::linear_image::LinearImage;
use crate::look::Look;
use crate::renderer::Renderer;

const SIZE: [u32; 2] = [1200, 800];

/// How a camera sees CIE XYZ, which is not what its decoder expects.
const CAMERA: Matrix = [[0.85, -0.05, -0.08], [-0.3, 1.2, 0.12], [-0.02, 0.3, 0.6]];
/// What the decoder believes.
const DECODER: Matrix = [[0.7, -0.2, -0.06], [-0.45, 1.25, 0.21], [-0.1, 0.25, 0.7]];

fn response() -> CameraResponse {
    // The white balance of the photo is almost right.
    let neutral = multiply(&CAMERA, WHITE);
    let neutral = [neutral[0] * 1.06, neutral[1], neutral[2] * 0.96];
    let white = multiply(&DECODER, WHITE);
    let from_srgb = product(&DECODER, &inverse(&srgb_from_xyz()).unwrap());
    CameraResponse {
        from_srgb: std::array::from_fn(|i| from_srgb[i].map(|value| value / white[i])),
        neutral,
        from_xyz: Some(DECODER),
        embedded: None,
    }
}

/// How the decoder shows a color in CIE XYZ.
fn shown(xyz: Rgb) -> Rgb {
    let response = response();
    let seen = multiply(&CAMERA, xyz);
    let balanced = std::array::from_fn(|i| seen[i] / response.neutral[i]);
    multiply(&inverse(&response.from_srgb).unwrap(), balanced)
}

/// Numbers between -1 and 1 that look random.
fn noise(x: u32, y: u32) -> f32 {
    let mixed = (x.wrapping_mul(73_856_093) ^ y.wrapping_mul(19_349_663)).wrapping_mul(83_492_791);
    (mixed >> 8) as f32 / (1 << 23) as f32 - 1.0
}

/// A photo of a chart in front of a background with other things.
fn photo_of(area: &ChartArea, exposure: f32) -> Photo {
    let places = Places::for_corners(area.corners).unwrap();
    // From the photo to the chart.
    let back = {
        let points = [[0.0, 0.0], [6.0, 0.0], [6.0, 4.0], [0.0, 4.0]];
        Places::fit(points.into_iter().map(|[x, y]| {
            let place = places.at([x, y]).map(f64::from);
            (place, [x as f32, y as f32])
        }))
        .unwrap()
    };
    let patches = PATCHES.map(|lab| shown(xyz_from_lab(lab)));
    let mut image = LinearImage::new(SIZE[0], SIZE[1]);
    image.for_each_row(|y, row, _: &mut ()| {
        for (x, pixel) in (0..).zip(row) {
            let place = [x as f64 / SIZE[0] as f64, y as f64 / SIZE[1] as f64];
            let [u, v] = back.at(place);
            let is_in_patch = |value: f32| (0.07..0.93).contains(&value.rem_euclid(1.0));
            let mut color = if (0.0..6.0).contains(&u) && (0.0..4.0).contains(&v) {
                if is_in_patch(u) && is_in_patch(v) {
                    patches[v as usize * 6 + u as usize]
                } else {
                    [0.02; 3]
                }
            } else if (-0.4..6.4).contains(&u) && (-0.4..4.4).contains(&v) {
                [0.02; 3]
            } else if x < 260
                && y < 200
                && is_in_patch(x as f32 / 32.0)
                && is_in_patch(y as f32 / 32.0)
            {
                // Another grid with other colors.
                [
                    0.3 + (x / 32) as f32 * 0.05,
                    0.35,
                    0.5 - (y / 32) as f32 * 0.05,
                ]
            } else {
                let wave = (x as f32 / 90.0).sin() * (y as f32 / 70.0).cos();
                [0.3 + 0.2 * wave, 0.32 + 0.1 * wave, 0.2 - 0.1 * wave]
            };
            let grain = 1.0 + 0.03 * noise(x, y);
            color = color.map(|light| light * grain * exposure);
            *pixel = [color[0], color[1], color[2], 1.0].map(f16::from_f32);
        }
    });
    let mut look = Look::new(&[[0.0, 0.0], [1.0, 1.0]]).unwrap();
    look.camera = Some(Arc::new(response()));
    Photo::new(image, Some(look))
}

fn tilted() -> ChartArea {
    ChartArea {
        corners: [[0.3, 0.25], [0.72, 0.31], [0.7, 0.74], [0.27, 0.7]],
    }
}

fn assert_same_place(found: &ChartArea, expected: &ChartArea) {
    for (a, b) in found.corners.iter().zip(&expected.corners) {
        let distance = (a[0] - b[0]).hypot(a[1] - b[1]);
        assert!(distance < 0.01, "{found:?} instead of {expected:?}");
    }
}

#[test]
fn test_find_charts() {
    let small = ChartArea {
        corners: [[0.6, 0.6], [0.78, 0.6], [0.78, 0.78], [0.6, 0.78]],
    };
    let upright = ChartArea {
        corners: [[0.6, 0.2], [0.6, 0.8], [0.35, 0.8], [0.35, 0.2]],
    };
    let lens = LensCorrection::default();
    for area in [
        tilted(),
        tilted().turned(2),
        small,
        upright,
        upright.turned(2),
    ] {
        for exposure in [0.9, 0.15] {
            let found = photo_of(&area, exposure).find_color_chart(&lens);
            assert_same_place(&found.unwrap().expect("found"), &area);
        }
    }
}

#[test]
fn test_photos_without_chart() {
    let image = LinearImage::new(300, 200);
    let lens = LensCorrection::default();
    let photo = Photo::new(image, None);
    assert_eq!(photo.find_color_chart(&lens).unwrap(), None);
    let area = ChartArea::in_middle([300, 200]);
    let problem = photo.read_color_chart(&area, &lens).unwrap();
    assert_eq!(problem, Err(ChartProblem::NotFound));

    // Something else than the chart.
    let photo = photo_of(&tilted(), 1.0);
    let elsewhere = ChartArea {
        corners: [[0.02, 0.02], [0.15, 0.02], [0.15, 0.15], [0.02, 0.15]],
    };
    let problem = photo.read_color_chart(&elsewhere, &lens).unwrap();
    assert_eq!(problem, Err(ChartProblem::NotFound));
    // Outside of the photo, and with crossed sides.
    for corners in [
        [[0.5, 0.5], [1.5, 0.5], [1.5, 1.0], [0.5, 1.0]],
        [[0.3, 0.3], [0.6, 0.6], [0.6, 0.3], [0.3, 0.6]],
    ] {
        let problem = photo.read_color_chart(&ChartArea { corners }, &lens);
        assert_eq!(problem.unwrap(), Err(ChartProblem::NotFound));
    }
}

#[test]
fn test_profile_from_chart() {
    let photo = photo_of(&tilted(), 0.5);
    let lens = LensCorrection::default();
    // It does not matter where the user starts.
    for by in 0..4 {
        let reading = photo.read_color_chart(&tilted().turned(by), &lens);
        assert_eq!(reading.unwrap().unwrap().area, tilted());
    }
    let reading = photo.read_color_chart(&tilted(), &lens).unwrap().unwrap();
    let made = photo.chart_profile(&reading, "Studio", Some("Test Camera"));
    let made = made.unwrap();
    assert!(made.before > 2.0, "{}", made.before);
    assert!(made.after < 0.6, "{}", made.after);

    let profile = ProfileData::from_dcp(&made.file).unwrap();
    assert_eq!(profile.name.as_deref(), Some("Studio"));
    assert_eq!(profile.unique_camera_model.as_deref(), Some("Test Camera"));
    // Colors that are not on the chart become right too.
    let table = response().table(&profile).unwrap();
    let from_srgb = inverse(&srgb_from_xyz()).unwrap();
    let grey = table.apply(shown(WHITE));
    for color in [[0.4, 0.2, 0.1], [0.1, 0.3, 0.5], [0.3, 0.32, 0.28]] {
        let xyz = multiply(&from_srgb, color);
        let result = table.apply(shown(xyz));
        let balanced: Rgb = std::array::from_fn(|i| result[i] / grey[i]);
        let is_close = (0..3).all(|i| (balanced[i] - color[i]).abs() < 0.025);
        assert!(is_close, "{balanced:?} instead of {color:?}");
    }
    // The photo has half of the light, apart from the white of the camera.
    let exposure = made.exposure.unwrap();
    assert!((exposure - 1.0).abs() < 0.25, "{exposure}");
    assert!(made.white_balance.is_some() && !made.has_cast);
}

/// Picking a grey sees what the profile does to it.
#[test]
fn test_pick_grey_with_a_profile() {
    let photo = photo_of(&tilted(), 0.5);
    let reading = photo.read_color_chart(&tilted(), &LensCorrection::default());
    let made = photo.chart_profile(&reading.unwrap().unwrap(), "Studio", None);
    let mut profile = ProfileData::from_dcp(&made.unwrap().file).unwrap();
    // A profile for another light, which gives greys a color.
    let matrix = &mut profile.color_matrices[0].values;
    matrix[..3].iter_mut().for_each(|value| *value *= 1.3);
    profile.forward_matrices.clear();

    let mut response = response();
    response.embedded = Some(Arc::new(profile));
    let mut look = Look::new(&[[0.0, 0.0], [1.0, 1.0]]).unwrap();
    look.camera = Some(Arc::new(response));
    let photo = Photo::new(photo.image().clone(), Some(look));
    let mut graph = EditGraph::new(ImageId::new());
    let [start, _, end, _] = tilted().outlines(true).unwrap()[MIDDLE_GREYS.start];
    let place = [0, 1].map(|axis| (start[axis] + end[axis]) / 2.0);
    let standard = photo.grey_sample(place, &graph, WhiteBalance::default());
    graph.profile = CameraProfile::Embedded;
    let before = photo.grey_sample(place, &graph, WhiteBalance::default());
    let found = before.unwrap().white_balance.unwrap();
    assert_ne!(Ok(found), standard.unwrap().white_balance);

    graph.base.white_balance = found;
    let rendered = Renderer::cpu()
        .render_full(&photo, &graph)
        .unwrap()
        .to_rgba8();
    let [x, y] = [0, 1].map(|axis| (place[axis] * SIZE[axis] as f32) as u32);
    let mut sums = [0_u32; 3];
    for (dx, dy) in (0..5).flat_map(|dy| (0..5).map(move |dx| (dx, dy))) {
        let pixel = rendered.get_pixel(x + dx - 2, y + dy - 2).0;
        sums = std::array::from_fn(|i| sums[i] + u32::from(pixel[i]));
    }
    let [red, green, blue] = sums.map(|sum| sum / 25);
    let is_grey = red.abs_diff(green) <= 1 && green.abs_diff(blue) <= 1;
    assert!(is_grey, "{red} {green} {blue}");
}

/// The profile stays as good, but the photo is less exact.
#[test]
fn test_wrong_white_balance_of_camera() {
    let photo = photo_of(&tilted(), 0.5);
    let reading = photo.read_color_chart(&tilted(), &LensCorrection::default());
    let mut reading = reading.unwrap().unwrap();
    let from_srgb = response().from_srgb;
    let to_srgb = inverse(&from_srgb).unwrap();
    for color in &mut reading.colors {
        let [red, green, blue] = multiply(&from_srgb, *color);
        *color = multiply(&to_srgb, [red * 1.7, green, blue * 0.5]);
    }
    let made = photo.chart_profile(&reading, "Studio", None).unwrap();
    assert!(made.best < 0.6, "{}", made.best);
    assert!(
        made.has_cast && made.after > made.best + 1.0,
        "{}",
        made.after
    );
}

/// No matrix is right for all colors of a real camera.
#[test]
fn test_table_corrects_a_part_of_the_rest() {
    let patches = (0..).zip(PATCHES).map(|(index, [lightness, a, b])| {
        let strange = if index < WHITE_PATCH {
            [0.0, 4.0, -5.0][index % 3]
        } else {
            0.0
        };
        shown(xyz_from_lab([lightness, a + strange, b - strange]))
    });
    let colors: Vec<Rgb> = patches.collect();
    let reading = ChartReading::new(tilted(), colors.try_into().unwrap()).unwrap();
    let made = reading.fit(&response(), "Studio", None).unwrap();
    let profile = ProfileData::from_dcp(&made.file).unwrap();
    let mut only_matrix = profile.clone();
    let map = only_matrix.hue_sat_map.take().unwrap();
    let difference = |profile: &ProfileData| {
        let table = response().table(profile).unwrap();
        let white = table.apply(reading.average_grey(&reading.colors));
        fit::average_difference(&reading.colors.map(|color| {
            let color = table.apply(color);
            std::array::from_fn(|i| color[i] / white[i])
        }))
    };
    let (with, without) = (difference(&profile), difference(&only_matrix));
    assert!(with < without * 0.8, "{with} instead of {without}");

    // Grey stays grey, and steps next to each other are similar.
    let (entries, _) = map.data.as_chunks::<3>();
    let saturations = map.dims[1] as usize;
    for (index, [hue, saturation, value]) in entries.iter().enumerate() {
        if index % saturations == 0 {
            assert_eq!([*hue, *saturation, *value], [0.0, 1.0, 1.0]);
            continue;
        }
        let before = entries[index - 1];
        assert!((hue - before[0]).abs() < 8.0, "{index}: {hue} {before:?}");
        assert!((saturation - before[1]).abs() < 0.12 && (value - before[2]).abs() < 0.12);
    }
}

#[test]
fn test_unusable_light() {
    let lens = LensCorrection::default();
    let problem = photo_of(&tilted(), 0.01).read_color_chart(&tilted(), &lens);
    assert_eq!(problem.unwrap(), Err(ChartProblem::TooDark));

    // White and the grey next to it are cut off.
    let mut colors = reference_light();
    colors[WHITE_PATCH] = colors[WHITE_PATCH + 1];
    let problem = ChartReading::new(tilted(), colors);
    assert_eq!(problem, Err(ChartProblem::TooBright));
    // Photos without a camera have no profiles.
    let reading = ChartReading::new(tilted(), reference_light()).unwrap();
    let photo = Photo::new(LinearImage::new(8, 8), None);
    let problem = photo.chart_profile(&reading, "Studio", None);
    assert_eq!(problem, Err(ChartProblem::Unusable));
}

#[test]
fn test_values_of_the_chart() {
    for lab in PATCHES {
        let back = lab_from_xyz(xyz_from_lab(lab));
        assert!((0..3).all(|i| (back[i] - lab[i]).abs() < 0.01), "{back:?}");
    }
    let colors = ChartArea::colors();
    // Published by the manufacturer for sRGB, rounded.
    for (index, expected) in [
        (0, [115, 82, 68]),
        (14, [175, 54, 60]),
        (21, [120, 120, 120]),
    ] {
        let is_close = (0..3).all(|i| colors[index][i].abs_diff(expected[i]) < 6);
        assert!(is_close, "{:?} instead of {expected:?}", colors[index]);
    }
}
