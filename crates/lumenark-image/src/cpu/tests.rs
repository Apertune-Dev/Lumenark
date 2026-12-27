use super::*;
use crate::test_support::{apply_edit_graph, complex_graph, graph, photo, render_view};
use image::{Rgba, RgbaImage};
use lumenark_core::{
    BlendMode, EditGraph, Layer, LensCorrection, ManualLens, Mask, MaskCombine, MaskComponent,
    MaskShape,
};

use crate::lens::Warp;

/// Render one grey pixel and return its value.
fn render_grey(value: u8, graph: &EditGraph) -> u8 {
    let mut img = RgbaImage::from_pixel(1, 1, Rgba([value, value, value, 128]));
    apply_edit_graph(&mut img, graph).unwrap();
    let pixel = img.get_pixel(0, 0);
    assert_eq!(pixel[3], 128, "alpha must not change");
    pixel[0]
}

fn exposed(value: u8, ev: f32) -> u8 {
    let mut graph = graph(vec![]);
    graph.base.light.exposure = ev;
    render_grey(value, &graph)
}

/// A mask that selects everything, which rules out the uniform shortcut.
fn full_mask() -> Mask {
    let mut mask = Mask::new(vec![]);
    mask.inverted = true;
    mask
}

#[test]
fn test_exposure_is_measured_in_light() {
    // Known sRGB values: 50% light is 188, 25% is 137.
    assert_eq!(exposed(255, -1.0), 188);
    assert_eq!(exposed(255, -2.0), 137);
    assert_eq!(exposed(137, 1.0), 188);
    assert_eq!(exposed(0, 4.0), 0);
    assert_eq!(exposed(200, 4.0), 255);
}

#[test]
fn test_no_edits_change_nothing() {
    let mut masked = Layer::exposure(0.0);
    masked.mask = Some(full_mask());
    for value in 0..=255 {
        assert_eq!(render_grey(value, &graph(vec![])), value);
        assert_eq!(render_grey(value, &graph(vec![masked.clone()])), value);
    }
}

#[test]
fn test_shortcut_matches_full_evaluation() {
    let mut layer = Layer::exposure(1.3);
    layer.opacity = 0.6;
    let mut group = Layer::group("Group", vec![layer, Layer::exposure(-2.0)]);
    group.opacity = 0.5;
    let simple = graph(vec![group]);
    assert!(Plan::new(&simple, None).unwrap().uniform_gain().is_some());

    let mut full = simple.clone();
    full.layers[0].mask = Some(full_mask());
    assert!(Plan::new(&full, None).unwrap().uniform_gain().is_none());

    for value in 0..=255 {
        let difference = render_grey(value, &simple).abs_diff(render_grey(value, &full));
        assert!(difference <= 1, "differs at {value}");
    }
}

#[test]
fn test_opacity_blends_light() {
    // Half of (100% light and 6.25% light) is 53%, which is 193 in sRGB.
    let mut layer = Layer::exposure(-4.0);
    layer.opacity = 0.5;
    assert_eq!(render_grey(255, &graph(vec![layer])), 193);
}

#[test]
fn test_blend_modes_work_on_encoded_values() {
    // A neutral layer blends each pixel with itself: 0.251 * 0.251 = 0.063.
    let blended = |blend_mode| {
        let mut layer = Layer::exposure(0.0);
        layer.blend_mode = blend_mode;
        render_grey(64, &graph(vec![layer]))
    };
    assert_eq!(blended(BlendMode::Multiply), 16);
    assert_eq!(blended(BlendMode::Screen), 112);
    assert_eq!(blended(BlendMode::Overlay), 32);
    assert_eq!(blended(BlendMode::SoftLight), 40);
    assert_eq!(blended(BlendMode::Difference), 0);
    assert_eq!(blended(BlendMode::Luminosity), 64);
}

#[test]
fn test_range_masks_ignore_edits_below() {
    let mut layer = Layer::exposure(-1.0);
    layer.mask = Some(Mask::new(vec![MaskComponent {
        combine: MaskCombine::Add,
        shape: MaskShape::LuminanceRange {
            min: 0.9,
            max: 1.0,
            smoothness: 0.0,
        },
    }]));
    let mut graph = graph(vec![layer]);
    graph.base.light.exposure = -1.0;
    // White stays selected although the base already darkened it.
    assert_eq!(render_grey(255, &graph), 137);
}

#[test]
fn test_edge_smoothness_ignores_noise_in_ranges() {
    // Every other pixel is too dark for the range.
    let mut noisy = photo(64, 64);
    for (x, y, pixel) in noisy.enumerate_pixels_mut() {
        let grey = if (x + y) % 2 == 0 { 140 } else { 116 };
        *pixel = image::Rgba([grey, grey, grey, 255]);
    }
    let mut mask = Mask::new(vec![MaskComponent {
        combine: MaskCombine::Add,
        shape: MaskShape::LuminanceRange {
            min: 0.48,
            max: 1.0,
            smoothness: 0.0,
        },
    }]);
    let brightest_change = |mask: &Mask| {
        let mut layer = Layer::exposure(-1.0);
        layer.mask = Some(mask.clone());
        let mut result = noisy.clone();
        apply_edit_graph(&mut result, &graph(vec![layer])).unwrap();
        [32, 33].map(|x| noisy.get_pixel(x, 32)[0] - result.get_pixel(x, 32)[0])
    };
    let [bright, dark] = brightest_change(&mask);
    assert!(bright > 20 && dark == 0, "{bright} {dark}");
    mask.edge_smoothness = 1.0;
    let [bright, dark] = brightest_change(&mask);
    assert!(bright > 20 && dark > 20, "{bright} {dark}");
}

#[test]
fn test_view_of_whole_photo_equals_direct_render() {
    let graph = complex_graph();
    let mut expected = photo(61, 47);
    apply_edit_graph(&mut expected, &graph).unwrap();

    let view = View {
        origin: [0.0, 0.0],
        size: [61.0, 47.0],
        output: [61, 47],
        full_detail: false,
    };
    let actual = render_view(&Source::new(photo(61, 47)), &graph, view).unwrap();
    assert_eq!(actual, expected);
}

#[test]
fn test_view_of_a_part_equals_that_part() {
    let graph = complex_graph();
    let mut whole = photo(61, 47);
    apply_edit_graph(&mut whole, &graph).unwrap();

    let view = View {
        origin: [20.0, 11.0],
        size: [30.0, 25.0],
        output: [30, 25],
        full_detail: false,
    };
    let part = render_view(&Source::new(photo(61, 47)), &graph, view).unwrap();
    let expected = image::imageops::crop_imm(&whole, 20, 11, 30, 25).to_image();
    assert_eq!(part, expected);
}

#[test]
fn test_downscaled_view_averages_light() {
    let checker = RgbaImage::from_fn(64, 64, |x, y| {
        let value = if (x + y) % 2 == 0 { 255 } else { 0 };
        Rgba([value, value, value, 255])
    });
    let view = View {
        origin: [0.0, 0.0],
        size: [64.0, 64.0],
        output: [16, 16],
        full_detail: false,
    };
    let result = render_view(&Source::new(checker), &graph(vec![]), view).unwrap();
    assert!(result.pixels().all(|p| p == &Rgba([188, 188, 188, 255])));
}

#[test]
fn test_view_outside_the_photo_repeats_edges() {
    let source = Source::new(RgbaImage::from_pixel(4, 4, Rgba([90, 90, 90, 255])));
    let view = View {
        origin: [-10.0, -10.0],
        size: [24.0, 24.0],
        output: [24, 24],
        full_detail: false,
    };
    let result = render_view(&source, &graph(vec![]), view).unwrap();
    assert!(result.pixels().all(|p| p == &Rgba([90, 90, 90, 255])));
}

#[test]
fn test_turning_and_cropping_moves_whole_pixels() {
    let image = photo(9, 6);
    let mut graph = graph(vec![]);
    graph.geometry.turn(true);
    let mut turned = image.clone();
    apply_edit_graph(&mut turned, &graph).unwrap();
    assert_eq!(turned, image::imageops::rotate90(&image));

    graph.geometry = Default::default();
    graph.geometry.flip();
    let mut flipped = image.clone();
    apply_edit_graph(&mut flipped, &graph).unwrap();
    assert_eq!(flipped, image::imageops::flip_horizontal(&image));

    graph.geometry = Default::default();
    graph.geometry.size = [5.0 / 9.0, 0.5];
    let mut cropped = image.clone();
    apply_edit_graph(&mut cropped, &graph).unwrap();
    assert_eq!(cropped.dimensions(), (5, 3));
    let corner = graph.geometry.frame([9, 6]).origin.map(|v| v as u32);
    assert_eq!(
        cropped.get_pixel(0, 0),
        image.get_pixel(corner[0], corner[1])
    );
}

/// Straight lines that a lens bent become straight again, and stay sharp.
#[test]
fn test_correcting_a_lens() {
    const SIZE: u32 = 200;
    let lens = LensCorrection {
        manual: ManualLens {
            distortion: 60.0,
            ..ManualLens::default()
        },
        ..LensCorrection::default()
    };
    let warp = Warp::new(&lens, [SIZE; 2]).unwrap().unwrap();
    // A vertical edge at `EDGE` in the corrected photo.
    const EDGE: f32 = 170.0;
    let mut bent = RgbaImage::from_pixel(SIZE, SIZE, Rgba([0, 0, 0, 255]));
    for y in 0..=SIZE * 4 {
        for x in (EDGE as u32 * 4)..=SIZE * 5 {
            let ([_, [x, y], _], _) = warp.source([x as f32 / 4.0, y as f32 / 4.0]).unwrap();
            if x >= 0.0 && y >= 0.0 && (x as u32) < SIZE && (y as u32) < SIZE {
                bent.put_pixel(x as u32, y as u32, Rgba([255; 4]));
            }
        }
    }
    let edge = |image: &RgbaImage, y: u32| (0..SIZE).find(|x| image.get_pixel(*x, y)[0] > 127);
    assert_ne!(edge(&bent, 5), edge(&bent, 100));

    let mut graph = graph(vec![]);
    graph.lens = lens;
    let mut straight = bent.clone();
    apply_edit_graph(&mut straight, &graph).unwrap();
    assert_eq!(straight.dimensions(), bent.dimensions());
    for y in (0..SIZE).step_by(10) {
        let found = edge(&straight, y).unwrap() as f32;
        assert!((found - EDGE).abs() <= 1.5, "{found} at {y}");
    }

    graph.lens.is_enabled = false;
    let mut same = bent.clone();
    apply_edit_graph(&mut same, &graph).unwrap();
    assert_eq!(same, bent);
}

#[test]
fn test_sharp_sampling_keeps_values() {
    let sample =
        |image: &LinearImage, x, y| sample_sharp(image, x, y, |pixel| pixel.map(f16::to_f32));
    let image: LinearImage = photo(20, 20).into();
    // Exactly on a pixel.
    for (actual, expected) in sample(&image, 5.5, 8.5).iter().zip(image.get(5, 8)) {
        assert!((actual - expected).abs() < 1e-4);
    }
    // Between equal pixels.
    let grey: LinearImage = RgbaImage::from_pixel(9, 9, Rgba([90, 90, 90, 255])).into();
    let expected = grey.get(0, 0);
    for position in [0.0, 0.2, 4.3, 8.9, 12.0] {
        for (actual, expected) in sample(&grey, position, 3.7).iter().zip(expected) {
            assert!((actual - expected).abs() < 1e-3);
        }
    }
}

/// A grey edge with noise of up to `noise` on both sides.
fn noisy_edge(noise: i32) -> RgbaImage {
    let mut seed = 1_u32;
    RgbaImage::from_fn(200, 120, |x, _| {
        let middle = if x < 100 { 90 } else { 170 };
        Rgba(std::array::from_fn(|i| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let offset = (seed >> 16) as i32 % (2 * noise + 1) - noise;
            if i == 3 { 255 } else { (middle + offset) as u8 }
        }))
    })
}

/// Standard deviation of green in the middle of the left side.
fn noise_of(image: &RgbaImage) -> f32 {
    let values: Vec<f32> = (20..80)
        .flat_map(|x| (20..100).map(move |y| (x, y)))
        .map(|(x, y)| f32::from(image.get_pixel(x, y)[1]))
        .collect();
    let mean = values.iter().sum::<f32>() / values.len() as f32;
    let squares: f32 = values.iter().map(|value| (value - mean).powi(2)).sum();
    (squares / values.len() as f32).sqrt()
}

/// Average of green in a column.
fn column(image: &RgbaImage, x: u32) -> f32 {
    let sum: f32 = (20..100).map(|y| f32::from(image.get_pixel(x, y)[1])).sum();
    sum / 80.0
}

#[test]
fn test_noise_reduction_keeps_edges() {
    let mut photo = noisy_edge(15);
    let before = photo.clone();
    let mut graph = graph(vec![]);
    graph.base.noise_reduction.luminance = 50.0;
    graph.base.noise_reduction.color = 50.0;
    apply_edit_graph(&mut photo, &graph).unwrap();

    assert!(noise_of(&photo) < noise_of(&before) / 4.0);
    // Not blurred.
    assert!((column(&photo, 98) - 90.0).abs() < 5.0);
    assert!((column(&photo, 101) - 170.0).abs() < 5.0);
}

#[test]
fn test_smooth_skin_keeps_pores_and_edges() {
    // Coarse unevenness, fine structure, and the edge of something else.
    let photo = RgbaImage::from_fn(200, 120, |x, y| {
        let coarse = 4.0 * (x as f32 / 5.0).sin() * (y as f32 / 5.0).sin();
        let fine = f32::from(u8::from((x + y) % 2 == 0)) * 6.0;
        let base = if x < 100 { 170.0 } else { 90.0 };
        let value = (base + coarse + fine) as u8;
        Rgba([value, value, value, 255])
    });
    let mut smooth = photo.clone();
    let mut graph = graph(vec![]);
    graph.base.skin.amount = 100.0;
    graph.base.skin.texture = 100.0;
    apply_edit_graph(&mut smooth, &graph).unwrap();

    // Pairs of pixels have no fine structure.
    let coarse = |image: &RgbaImage| {
        let pair = |x, y| {
            let [a, b] = [x, x + 1].map(|x| f32::from(image.get_pixel(x, y)[1]));
            (a + b) / 2.0
        };
        (pair(23, 23) - pair(39, 23)).abs()
    };
    let fine = |image: &RgbaImage| {
        let [a, b] = [50, 51].map(|x| f32::from(image.get_pixel(x, 50)[1]));
        (a - b).abs()
    };
    assert!(coarse(&photo) > 6.0);
    assert!(coarse(&smooth) < coarse(&photo) / 2.0);
    assert!((fine(&smooth) - fine(&photo)).abs() <= 1.5);
    assert!(column(&smooth, 97) - column(&smooth, 102) > 70.0);
}

#[test]
fn test_sharpening_makes_edges_steeper_but_not_noise() {
    let mut photo = noisy_edge(2);
    let before = photo.clone();
    let mut graph = graph(vec![]);
    graph.base.sharpening.amount = 60.0;
    graph.base.sharpening.threshold = 50.0;
    apply_edit_graph(&mut photo, &graph).unwrap();
    assert!(column(&photo, 99) < column(&before, 99) - 5.0);
    assert!(column(&photo, 100) > column(&before, 100) + 5.0);
    assert_eq!(noise_of(&photo), noise_of(&before));

    // Without a threshold, noise gets stronger as well.
    let mut photo = before.clone();
    graph.base.sharpening.threshold = 0.0;
    apply_edit_graph(&mut photo, &graph).unwrap();
    assert!(noise_of(&photo) > noise_of(&before) * 1.3);
}

#[test]
fn test_removing_fringes() {
    const PURPLE: Rgba<u8> = Rgba([120, 60, 190, 255]);
    const GREEN: Rgba<u8> = Rgba([60, 150, 90, 255]);
    // Dark on the left and bright on the right, with a fringe between them. A flower of the same
    // color is further away.
    let photo = |fringe| {
        RgbaImage::from_fn(100, 40, |x, _| match x {
            0..=20 => fringe,
            21..=49 => Rgba([30, 30, 30, 255]),
            50..=52 => fringe,
            _ => Rgba([240, 240, 240, 255]),
        })
    };
    let mut graph = graph(vec![]);
    graph.lens.defringe.purple = 100.0;
    let edited = |fringe| {
        let mut photo = photo(fringe);
        apply_edit_graph(&mut photo, &graph).unwrap();
        photo
    };
    let result = edited(PURPLE);
    for x in 50..=52 {
        let [r, g, b, _] = result.get_pixel(x, 20).0;
        assert!(r.abs_diff(g) <= 1 && b.abs_diff(g) <= 1, "{r} {g} {b}");
        assert!((60..120).contains(&g), "{g}");
    }
    assert_eq!(*result.get_pixel(5, 20), PURPLE);
    assert_eq!(*result.get_pixel(60, 20), Rgba([240, 240, 240, 255]));
    assert_eq!(*edited(GREEN).get_pixel(51, 20), GREEN);

    graph.lens.is_enabled = false;
    let mut unchanged = photo(PURPLE);
    apply_edit_graph(&mut unchanged, &graph).unwrap();
    assert_eq!(unchanged, photo(PURPLE));
}

#[test]
fn test_view_with_filters_equals_that_part_of_the_photo() {
    let photo = noisy_edge(15);
    let mut graph = graph(vec![]);
    graph.base.noise_reduction.luminance = 50.0;
    graph.base.sharpening.amount = 50.0;
    let mut whole = photo.clone();
    apply_edit_graph(&mut whole, &graph).unwrap();

    let view = View {
        origin: [80.0, 30.0],
        size: [40.0, 50.0],
        output: [40, 50],
        full_detail: false,
    };
    let part = render_view(&Source::new(photo), &graph, view).unwrap();
    for (x, y, pixel) in part.enumerate_pixels() {
        assert_eq!(pixel, whole.get_pixel(x + 80, y + 30));
    }
}
