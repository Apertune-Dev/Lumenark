//! Compares the GPU renderer with the CPU renderer on every adapter found.

use std::sync::LazyLock;

use apertune_core::{BlendMode, Layer, Mask, MaskCombine, MaskComponent, MaskShape};
use image::Rgba;

use super::*;
use crate::cpu::render_view;
use crate::source::Source;
use crate::test_support::{complex_graph, graph, photo};

/// One renderer per adapter, with the adapter's name.
///
/// Without an adapter the tests pass without checking anything, unless
/// `APERTUNE_REQUIRE_GPU` is set, as it is in CI.
static RENDERERS: LazyLock<Vec<(String, GpuRenderer)>> = LazyLock::new(|| {
    let renderers: Vec<_> = wgpu::Instance::default()
        .enumerate_adapters(wgpu::Backends::PRIMARY)
        .iter()
        .map(|adapter| {
            let info = adapter.get_info();
            let name = format!("{} ({})", info.name, info.backend);
            eprintln!("testing on {name}");
            (name, GpuRenderer::from_adapter(adapter).unwrap())
        })
        .collect();
    assert!(
        !renderers.is_empty() || std::env::var_os("APERTUNE_REQUIRE_GPU").is_none(),
        "no graphics adapter found"
    );
    renderers
});

fn assert_close(name: &str, case: &str, gpu: &RgbaImage, cpu: &RgbaImage, tolerance: u8) {
    assert_eq!(gpu.dimensions(), cpu.dimensions());
    for (x, y, actual) in gpu.enumerate_pixels() {
        let expected = cpu.get_pixel(x, y);
        let difference = (0..4).map(|i| actual[i].abs_diff(expected[i])).max();
        assert!(
            difference <= Some(tolerance),
            "{case} on {name}: {actual:?} instead of {expected:?} at {x},{y}"
        );
    }
}

/// Check that both renderers agree on `image`.
///
/// Full-size results may differ by 1. Reduced views start from 8-bit mipmaps,
/// where a tie can round either way, and an edit can amplify that to 2.
fn compare(case: &str, image: &RgbaImage, graph: &EditGraph, view: View) {
    let expected = render_view(&Source::new(image.clone()), graph, view).unwrap();
    let is_reduced = view.mip_level(u32::MAX) > 0;
    let is_edited = !graph.layers.is_empty();
    let tolerance = if is_reduced && is_edited { 2 } else { 1 };
    for (name, renderer) in RENDERERS.iter() {
        let source = renderer.upload(image).unwrap();
        let actual = renderer.render_to_image(&source, graph, view).unwrap();
        assert_close(name, case, &actual, &expected, tolerance);
    }
}

fn compare_whole(case: &str, graph: &EditGraph) {
    compare(case, &photo(61, 47), graph, View::full([61, 47]));
}

#[test]
fn test_known_exposure_values() {
    let white = RgbaImage::from_pixel(1, 1, Rgba([255, 255, 255, 128]));
    let mut graph = graph(vec![]);
    graph.base.exposure = -1.0;
    for (name, renderer) in RENDERERS.iter() {
        let source = renderer.upload(&white).unwrap();
        let view = View::full([1, 1]);
        let result = renderer.render_to_image(&source, &graph, view).unwrap();
        assert_eq!(
            result.get_pixel(0, 0),
            &Rgba([188, 188, 188, 128]),
            "{name}"
        );
    }
}

#[test]
fn test_display_multiplies_encoded_color_by_alpha() {
    // Encoded 200 at 50% alpha must become encoded 100.
    let image = RgbaImage::from_pixel(1, 1, Rgba([200, 200, 200, 128]));
    let view = View::full([1, 1]);
    for (name, renderer) in RENDERERS.iter() {
        let source = renderer.upload(&image).unwrap();
        let shown = renderer
            .render_for_display(&source, &graph(vec![]), view)
            .unwrap();
        let (buffer, bytes_per_row) = renderer.encode(&shown);
        let result = renderer.read_back(&buffer, bytes_per_row, [1, 1]).unwrap();
        assert_eq!(
            result.get_pixel(0, 0),
            &Rgba([100, 100, 100, 128]),
            "{name}"
        );
    }
}

#[test]
fn test_extreme_exposure() {
    // 2^20 is more than a half float can hold.
    let layers = vec![Layer::exposure(4.0); 5];
    compare_whole("extreme exposure", &graph(layers));
}

#[test]
fn test_every_blend_mode() {
    for blend_mode in [
        BlendMode::Normal,
        BlendMode::Multiply,
        BlendMode::Screen,
        BlendMode::Overlay,
        BlendMode::SoftLight,
        BlendMode::HardLight,
        BlendMode::Color,
        BlendMode::Luminosity,
        BlendMode::Hue,
        BlendMode::Saturation,
        BlendMode::Difference,
        BlendMode::LighterColor,
        BlendMode::DarkerColor,
    ] {
        for ev in [-1.0, 1.5] {
            let mut layer = Layer::exposure(ev);
            layer.blend_mode = blend_mode;
            layer.opacity = 0.8;
            compare_whole(&format!("{blend_mode:?} at {ev} EV"), &graph(vec![layer]));
        }
    }
}

#[test]
fn test_every_mask_shape_and_combination() {
    let shapes = [
        MaskShape::LinearGradient {
            start: [0.2, 0.1],
            end: [0.7, 0.8],
        },
        MaskShape::RadialGradient {
            center: [0.4, 0.6],
            radius: [0.4, 0.2],
            rotation_degrees: 25.0,
        },
        MaskShape::LuminanceRange {
            min: 0.3,
            max: 0.6,
            smoothness: 0.1,
        },
        MaskShape::ColorRange {
            color: [0.8, 0.3, 0.5],
            tolerance: 0.2,
        },
    ];
    for (first, second) in shapes.iter().zip(shapes.iter().cycle().skip(1)) {
        for combine in [
            MaskCombine::Add,
            MaskCombine::Subtract,
            MaskCombine::Intersect,
        ] {
            let mut mask = Mask::new(vec![
                MaskComponent {
                    combine: MaskCombine::Add,
                    shape: first.clone(),
                },
                MaskComponent {
                    combine,
                    shape: second.clone(),
                },
            ]);
            mask.feather = 0.2;
            mask.density = 0.9;
            mask.inverted = combine == MaskCombine::Intersect;

            let mut layer = Layer::exposure(-2.0);
            layer.mask = Some(mask);
            compare_whole(
                &format!("{combine:?} of {first:?} and {second:?}"),
                &graph(vec![layer]),
            );
        }
    }
}

#[test]
fn test_masks_without_shapes() {
    for inverted in [false, true] {
        let mut layer = Layer::exposure(-2.0);
        let mut mask = Mask::new(vec![]);
        mask.inverted = inverted;
        layer.mask = Some(mask);
        compare_whole("mask without shapes", &graph(vec![layer]));
    }
}

#[test]
fn test_nested_groups() {
    let mut inner = Layer::group("Inner", vec![Layer::exposure(1.0), Layer::exposure(-0.3)]);
    inner.blend_mode = BlendMode::Overlay;
    let empty = Layer::group("Empty", vec![]);
    let mut outer = Layer::group("Outer", vec![Layer::exposure(-0.5), inner, empty]);
    outer.opacity = 0.6;
    let mut graph = complex_graph();
    graph.add_layer(outer);
    graph.add_layer(Layer::exposure(0.2));
    compare_whole("nested groups", &graph);
}

#[test]
fn test_views() {
    let image = photo(97, 64);
    let graph = complex_graph();
    let unedited = EditGraph::new(graph.image_id);
    let views = [
        ("crop", [20.0, 11.0], [30.0, 25.0], [30, 25]),
        ("enlarged", [20.5, 11.25], [10.0, 8.0], [40, 32]),
        ("reduced", [0.0, 0.0], [97.0, 64.0], [31, 20]),
        ("tiny", [0.0, 0.0], [97.0, 64.0], [2, 1]),
        ("outside", [-20.0, -10.0], [140.0, 90.0], [70, 45]),
    ];
    for (case, origin, size, output) in views {
        let view = View {
            origin,
            size,
            output,
        };
        compare(case, &image, &graph, view);
        compare(&format!("{case}, unedited"), &image, &unedited, view);
    }
}

#[test]
fn test_tiled_photo_matches_whole_photo() {
    let image = photo(97, 64);
    let graph = complex_graph();
    for (name, renderer) in RENDERERS.iter() {
        let whole = renderer.upload(&image).unwrap();
        let tiled = GpuSource::upload_tiles(
            &renderer.device,
            &renderer.queue,
            &renderer.pipelines,
            &image,
            [16, 16],
        );
        assert_eq!(tiled.texture.depth_or_array_layers(), 7 * 4);
        for output in [[97, 64], [40, 26], [13, 9]] {
            let view = View {
                output,
                ..View::full([97, 64])
            };
            let expected = renderer.render_to_image(&whole, &graph, view).unwrap();
            let actual = renderer.render_to_image(&tiled, &graph, view).unwrap();
            assert_eq!(actual, expected, "{name} at {output:?}");
        }
    }
}

#[test]
fn test_errors_are_returned_and_do_not_break_the_renderer() {
    let image = photo(8, 8);
    let graph = complex_graph();
    for (_, renderer) in RENDERERS.iter() {
        let source = renderer.upload(&image).unwrap();
        let render = |output| {
            let view = View {
                output,
                ..View::full([8, 8])
            };
            renderer.render_to_image(&source, &graph, view)
        };
        assert!(matches!(
            render([0, 8]),
            Err(ImageError::InvalidDimensions { .. })
        ));
        assert!(matches!(render([1_000_000, 8]), Err(ImageError::Gpu(_))));
        assert!(render([8, 8]).is_ok());
    }
}
