use super::*;
use apertune_core::{BlendMode, ImageId, Layer, Mask, MaskCombine, MaskComponent, MaskShape};
use image::Rgba;

fn graph(layers: Vec<Layer>) -> EditGraph {
    let mut graph = EditGraph::new(ImageId::new());
    graph.layers = layers;
    graph
}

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
    graph.base.exposure = ev;
    render_grey(value, &graph)
}

/// A mask that selects everything, which rules out the uniform shortcut.
fn full_mask() -> Mask {
    let mut mask = Mask::new(vec![]);
    mask.inverted = true;
    mask
}

/// A photo with different values everywhere.
fn photo(width: u32, height: u32) -> RgbaImage {
    RgbaImage::from_fn(width, height, |x, y| {
        Rgba([
            (x * 255 / width) as u8,
            (y * 255 / height) as u8,
            ((x * 7 + y * 13) % 256) as u8,
            255,
        ])
    })
}

/// An edit that uses position, color, blending, and nesting.
fn complex_graph() -> EditGraph {
    let mut sky = Layer::exposure(-1.5);
    let mut mask = Mask::new(vec![
        MaskComponent {
            combine: MaskCombine::Add,
            shape: MaskShape::LinearGradient {
                start: [0.5, 0.1],
                end: [0.4, 0.8],
            },
        },
        MaskComponent {
            combine: MaskCombine::Subtract,
            shape: MaskShape::RadialGradient {
                center: [0.6, 0.4],
                radius: [0.2, 0.3],
                rotation_degrees: 30.0,
            },
        },
    ]);
    mask.feather = 0.3;
    sky.mask = Some(mask);

    let mut contrast = Layer::exposure(0.5);
    contrast.blend_mode = BlendMode::SoftLight;
    contrast.opacity = 0.7;

    let mut graph = graph(vec![Layer::group("Group", vec![sky, contrast])]);
    graph.base.exposure = 0.3;
    graph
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
    assert!(Plan::new(&simple).unwrap().uniform_gain().is_some());

    let mut full = simple.clone();
    full.layers[0].mask = Some(full_mask());
    assert!(Plan::new(&full).unwrap().uniform_gain().is_none());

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
    graph.base.exposure = -1.0;
    // White stays selected although the base already darkened it.
    assert_eq!(render_grey(255, &graph), 137);
}

#[test]
fn test_unsupported_edit_leaves_image_unchanged() {
    let mut layer = Layer::exposure(1.0);
    let mut mask = full_mask();
    mask.edge_smoothness = 0.5;
    layer.mask = Some(mask);

    let mut img = photo(4, 4);
    let result = apply_edit_graph(&mut img, &graph(vec![layer]));
    assert!(matches!(result, Err(ImageError::UnsupportedEdit(_))));
    assert_eq!(img, photo(4, 4));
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
    };
    let result = render_view(&source, &graph(vec![]), view).unwrap();
    assert!(result.pixels().all(|p| p == &Rgba([90, 90, 90, 255])));
}
