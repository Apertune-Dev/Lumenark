use image::{Rgba, RgbaImage};
use lumenark_core::{EditGraph, ImageFormat, ImageRef, Layer, Mask};
use lumenark_image::{Metadata, Renderer};

use super::*;
use crate::develop::history::History;
use crate::develop::layers::{add_layer, clear_brush_strokes, extend_brush_stroke};
use crate::develop::pen_pressure::PenFactors;

const SIZE: [u32; 2] = [200, 100];
const BRIGHT_JACKET: [f32; 2] = [0.15, 0.25];
const DARK_JACKET: [f32; 2] = [0.15, 0.75];
const WALL: [f32; 2] = [0.4, 0.25];
const CAR: [f32; 2] = [0.65, 0.25];
const SKY: [f32; 2] = [0.9, 0.25];

/// A red jacket that is in the shadow below, a grey wall, a car as red as the jacket, and a blue sky.
fn session() -> ImageSession {
    let image = RgbaImage::from_fn(SIZE[0], SIZE[1], |x, y| {
        let [r, g, b] = match x {
            0..60 if y >= 50 => [90, 12, 15],
            0..60 | 100..160 => [200, 30, 35],
            60..100 => [130, 130, 130],
            _ => [60, 110, 210],
        };
        Rgba([r, g, b, 255])
    });
    let name = "a.png".into();
    let image_ref = ImageRef::new(name, SIZE[0], SIZE[1], ImageFormat::Png, String::new());
    let graph = EditGraph::new(image_ref.id);
    ImageSession::new(
        image_ref,
        graph.clone(),
        Renderer::cpu().prepare(image, None),
        Metadata::default(),
        None,
        History::fresh(&graph),
    )
}

fn layer(session: &mut ImageSession) -> LayerId {
    add_layer(session, Layer::exposure(2.0))
}

fn mask(session: &mut ImageSession, layer: LayerId) -> &mut Mask {
    let layer = session.graph_mut().layer_mut(layer).unwrap();
    layer.mask.as_mut().unwrap()
}

fn colors(session: &ImageSession, layer: LayerId, index: usize) -> usize {
    let mask = session.graph().layer(layer).unwrap().mask.as_ref().unwrap();
    match &mask.components[index].shape {
        MaskShape::ColorBrush { colors, .. } => colors.len(),
        other => panic!("{other:?}"),
    }
}

/// Paint a straight line after selecting the last component, as it is after most strokes.
fn paint(session: &mut ImageSession, layer: LayerId, path: [[f32; 2]; 2], erase: bool) -> usize {
    let mask = session.graph().layer(layer).unwrap().mask.as_ref();
    let edited = mask.map_or(0, |mask| mask.components.len().saturating_sub(1));
    paint_in(session, layer, edited, path, erase)
}

fn paint_in(
    session: &mut ImageSession,
    layer: LayerId,
    edited: usize,
    path: [[f32; 2]; 2],
    erase: bool,
) -> usize {
    let stroke = BrushStroke {
        points: vec![path[0]],
        radius: 0.06,
        hardness: 1.0,
        strength: 1.0,
        erase,
        builds_up: false,
        sizes: Vec::new(),
        strengths: Vec::new(),
    };
    let settings = SimilaritySettings::default();
    let index = start_color_stroke(session, layer, edited, stroke, settings).unwrap();
    extend_brush_stroke(session, layer, index, path[1], PenFactors::default()).unwrap();
    session.finish_step();
    index
}

/// Whether the whole mask selects these places, as it is rendered.
fn selected<const N: usize>(
    session: &ImageSession,
    layer: LayerId,
    places: [[f32; 2]; N],
) -> [bool; N] {
    let mut without = session.graph().clone();
    without.layer_mut(layer).unwrap().enabled = false;
    let [after, before] = [session.graph(), &without]
        .map(|graph| Renderer::cpu().render_full(&session.photo, graph).unwrap());
    places.map(|[x, y]| {
        let [x, y] = [x * SIZE[0] as f32, y * SIZE[1] as f32].map(|value| value as u32);
        after.get(x, y)[2] > before.get(x, y)[2] * 1.5
    })
}

#[test]
fn test_stroke_selects_only_the_color_where_it_starts() {
    let mut session = session();
    let layer = layer(&mut session);
    // From the jacket over the wall. The car has the same color, but is not painted.
    paint(&mut session, layer, [BRIGHT_JACKET, WALL], false);
    let places = [BRIGHT_JACKET, WALL, CAR, DARK_JACKET];
    assert_eq!(
        selected(&session, layer, places),
        [true, false, false, false]
    );

    // Edits below do not change it.
    session.graph_mut().base.light.exposure = -2.0;
    assert_eq!(
        selected(&session, layer, places),
        [true, false, false, false]
    );
}

#[test]
fn test_stroke_selects_light_and_shadow() {
    let mut session = session();
    let layer = layer(&mut session);
    paint(&mut session, layer, [BRIGHT_JACKET, DARK_JACKET], false);
    assert_eq!(
        selected(&session, layer, [BRIGHT_JACKET, DARK_JACKET]),
        [true; 2]
    );
}

#[test]
fn test_higher_tolerance_selects_more_below_the_same_strokes() {
    let mut session = session();
    let layer = layer(&mut session);
    paint(&mut session, layer, [BRIGHT_JACKET, WALL], false);
    let shape = &mut mask(&mut session, layer).components[0].shape;
    let MaskShape::ColorBrush { tolerance, .. } = shape else {
        panic!("{shape:?}");
    };
    *tolerance = 1.0;
    assert_eq!(
        selected(&session, layer, [BRIGHT_JACKET, WALL, CAR]),
        [true, true, false]
    );
}

/// Otherwise, the second stroke would select the wall next to the jacket, too.
#[test]
fn test_strokes_on_other_colors_do_not_change_earlier_ones() {
    let mut session = session();
    let layer = layer(&mut session);
    assert_eq!(paint(&mut session, layer, [BRIGHT_JACKET, WALL], false), 0);
    let wall_below = [0.4, 0.8];
    assert_eq!(
        paint(&mut session, layer, [wall_below, [0.45, 0.8]], false),
        1
    );
    let places = [BRIGHT_JACKET, WALL, wall_below];
    assert_eq!(selected(&session, layer, places), [true, false, true]);

    // The same color again belongs to the first one.
    assert_eq!(paint(&mut session, layer, [CAR, CAR], false), 0);
    assert_eq!(colors(&session, layer, 0), 1);
    assert_eq!(selected(&session, layer, [CAR, WALL]), [true, false]);

    // Each stroke is one step.
    assert!(session.undo() && session.undo());
    assert_eq!(
        session
            .graph()
            .layer(layer)
            .unwrap()
            .mask
            .as_ref()
            .unwrap()
            .components
            .len(),
        1
    );
    assert_eq!(selected(&session, layer, places), [true, false, false]);
}

#[test]
fn test_erasing_removes_the_color_where_the_stroke_starts() {
    let mut session = session();
    let layer = layer(&mut session);
    paint(&mut session, layer, [BRIGHT_JACKET, BRIGHT_JACKET], false);
    paint(&mut session, layer, [CAR, CAR], false);
    assert_eq!(paint(&mut session, layer, [CAR, CAR], true), 0);
    assert_eq!(
        selected(&session, layer, [BRIGHT_JACKET, CAR]),
        [true, false]
    );

    // From a mask that another tool made, also over several colors.
    let whole = MaskShape::RadialGradient {
        center: [0.5; 2],
        radius: [5.0; 2],
        rotation_degrees: 0.0,
    };
    mask(&mut session, layer).components = vec![MaskComponent {
        combine: MaskCombine::Add,
        shape: whole,
    }];
    assert_eq!(paint(&mut session, layer, [CAR, SKY], true), 1);
    let places = [CAR, SKY, BRIGHT_JACKET];
    assert_eq!(selected(&session, layer, places), [false, true, true]);
    assert_eq!(paint(&mut session, layer, [SKY, CAR], true), 2);
    assert_eq!(selected(&session, layer, places), [false, false, true]);
}

#[test]
fn test_erasing_in_a_mask_with_a_chosen_color_keeps_that_one() {
    let mut session = session();
    let layer = layer(&mut session);
    paint(&mut session, layer, [CAR, SKY], false);
    let shape = &mut mask(&mut session, layer).components[0].shape;
    let MaskShape::ColorBrush { colors, .. } = shape else {
        panic!("{shape:?}");
    };
    colors.push([60, 110, 210].map(|value| value as f32 / 255.0));
    assert_eq!(selected(&session, layer, [CAR, SKY]), [true; 2]);
    paint(&mut session, layer, [CAR, SKY], true);
    assert_eq!(selected(&session, layer, [CAR, SKY]), [false, true]);
}

#[test]
fn test_cleared_strokes_take_their_colors_along() {
    let mut session = session();
    let layer = layer(&mut session);
    paint(&mut session, layer, [BRIGHT_JACKET, WALL], false);
    clear_brush_strokes(&mut session, layer, 0).unwrap();
    assert_eq!(colors(&session, layer, 0), 0);
    assert_eq!(paint(&mut session, layer, [SKY, CAR], false), 0);
    assert_eq!(
        selected(&session, layer, [SKY, CAR, BRIGHT_JACKET]),
        [true, false, false]
    );
}

#[test]
fn test_strokes_can_start_beside_the_photo() {
    let mut session = session();
    let layer = layer(&mut session);
    paint(&mut session, layer, [[-0.1, 0.25], WALL], false);
    assert_eq!(
        selected(&session, layer, [BRIGHT_JACKET, WALL]),
        [true, false]
    );
}

#[test]
fn test_going_back_to_earlier_colors_adds_no_components() {
    let mut session = session();
    let layer = layer(&mut session);
    let mut edited = 0;
    for (start, expected) in [
        (BRIGHT_JACKET, 0),
        (WALL, 1),
        (SKY, 2),
        (CAR, 0),
        (WALL, 1),
        (SKY, 2),
    ] {
        edited = paint_in(&mut session, layer, edited, [start; 2], false);
        assert_eq!(edited, expected);
    }
    // The same for erasing.
    let places = [BRIGHT_JACKET, CAR, WALL, SKY];
    for (start, expected, erase) in [
        (CAR, 0, true),
        (WALL, 1, true),
        (CAR, 0, false),
        (CAR, 0, true),
    ] {
        edited = paint_in(&mut session, layer, edited, [start; 2], erase);
        assert_eq!(edited, expected);
    }
    assert_eq!(
        selected(&session, layer, places),
        [true, false, false, true]
    );

    // Other shapes select these colors, too, so erasing needs components of its own.
    mask(&mut session, layer).components.insert(
        0,
        MaskComponent {
            combine: MaskCombine::Add,
            shape: MaskShape::RadialGradient {
                center: [0.5; 2],
                radius: [5.0; 2],
                rotation_degrees: 0.0,
            },
        },
    );
    for (start, expected) in [(CAR, 4), (WALL, 5), (CAR, 4)] {
        edited = paint_in(&mut session, layer, edited, [start; 2], true);
        assert_eq!(edited, expected);
    }
    assert_eq!(
        selected(&session, layer, places),
        [true, false, false, true]
    );
}

#[test]
fn test_erasing_after_a_high_tolerance_keeps_other_colors() {
    let mut session = session();
    let layer = layer(&mut session);
    paint(&mut session, layer, [BRIGHT_JACKET, WALL], false);
    let shape = &mut mask(&mut session, layer).components[0].shape;
    let MaskShape::ColorBrush { tolerance, .. } = shape else {
        panic!("{shape:?}");
    };
    *tolerance = 1.0;
    let stroke = BrushStroke {
        points: vec![WALL, BRIGHT_JACKET],
        radius: 0.06,
        hardness: 1.0,
        strength: 1.0,
        erase: true,
        builds_up: false,
        sizes: Vec::new(),
        strengths: Vec::new(),
    };
    // The app uses the settings of the edited component for new ones.
    let settings = SimilaritySettings {
        tolerance: 1.0,
        smoothness: 0.2,
    };
    start_color_stroke(&mut session, layer, 0, stroke, settings).unwrap();
    assert_eq!(
        selected(&session, layer, [BRIGHT_JACKET, WALL]),
        [true, false]
    );
}

#[test]
fn test_barely_similar_colors_do_not_change_earlier_strokes() {
    let of = |color| {
        let component = MaskComponent {
            combine: MaskCombine::Add,
            shape: MaskShape::ColorBrush {
                strokes: vec![BrushStroke {
                    points: vec![WALL],
                    radius: 0.1,
                    hardness: 1.0,
                    strength: 1.0,
                    erase: false,
                    builds_up: false,
                    sizes: Vec::new(),
                    strengths: Vec::new(),
                }],
                colors: vec![[0.8, 0.1, 0.1]],
                tolerance: 0.2,
                smoothness: 0.2,
            },
        };
        let similar = color_similarity(&[[0.8, 0.1, 0.1]], 0.2, 0.2, color);
        (similar, place_for(&[component], 0, color, false))
    };
    // From red to orange.
    let mut is_checked = [false; 2];
    for green in 10..70_u8 {
        let (similar, place) = of([0.8, f32::from(green) / 100.0, 0.1]);
        if similar >= 0.5 {
            assert_eq!(place, Place::Existing(0));
        } else {
            assert_eq!(place, Place::New(MaskCombine::Add));
        }
        is_checked[0] |= (0.01..0.5).contains(&similar);
        is_checked[1] |= (0.5..1.0).contains(&similar);
    }
    assert_eq!(is_checked, [true; 2]);
}

#[test]
fn test_strokes_in_a_component_that_intersects() {
    let mut session = session();
    let layer = layer(&mut session);
    paint(&mut session, layer, [BRIGHT_JACKET, WALL], false);
    let whole = MaskShape::RadialGradient {
        center: [0.5; 2],
        radius: [5.0; 2],
        rotation_degrees: 0.0,
    };
    let components = &mut mask(&mut session, layer).components;
    components[0].combine = MaskCombine::Intersect;
    components.insert(
        0,
        MaskComponent {
            combine: MaskCombine::Add,
            shape: whole,
        },
    );
    let places = [BRIGHT_JACKET, WALL, SKY];
    assert_eq!(selected(&session, layer, places), [true, false, false]);
    // Another component could not select more, so its color counts for all of this one.
    assert_eq!(paint(&mut session, layer, [SKY; 2], false), 1);
    assert_eq!(selected(&session, layer, places), [true, false, true]);
    // Erasing still goes by color.
    assert_eq!(paint(&mut session, layer, [WALL, BRIGHT_JACKET], true), 2);
    assert_eq!(selected(&session, layer, places), [true, false, true]);
    assert_eq!(paint(&mut session, layer, [SKY; 2], true), 3);
    assert_eq!(selected(&session, layer, places), [true, false, false]);
}

fn set_tolerance(session: &mut ImageSession, layer: LayerId, value: f32) {
    let shape = &mut mask(session, layer).components[0].shape;
    let MaskShape::ColorBrush { tolerance, .. } = shape else {
        panic!("{shape:?}");
    };
    *tolerance = value;
}

/// Erasing takes back what the same stroke paints, with the same tolerance.
#[test]
fn test_erasing_undoes_the_same_stroke_with_any_tolerance() {
    for tolerance in [0.1, 0.2, 1.0] {
        let mut session = session();
        let layer = layer(&mut session);
        paint(&mut session, layer, [BRIGHT_JACKET, WALL], false);
        set_tolerance(&mut session, layer, tolerance);
        let places = [BRIGHT_JACKET, WALL];
        assert_eq!(selected(&session, layer, places), [true, tolerance > 0.5]);
        assert_eq!(paint(&mut session, layer, [BRIGHT_JACKET, WALL], true), 0);
        assert_eq!(selected(&session, layer, places), [false; 2]);
    }
}

#[test]
fn test_erasing_a_shade_that_is_not_selected_keeps_the_rest() {
    let red = [0.8, 0.1, 0.1];
    let orange = [0.8, 0.2, 0.1];
    let shape = |tolerance| MaskComponent {
        combine: MaskCombine::Add,
        shape: MaskShape::ColorBrush {
            strokes: vec![BrushStroke {
                points: vec![WALL],
                radius: 0.1,
                hardness: 1.0,
                strength: 1.0,
                erase: false,
                builds_up: false,
                sizes: Vec::new(),
                strengths: Vec::new(),
            }],
            colors: vec![red],
            tolerance,
            smoothness: 0.0,
        },
    };
    assert_eq!(
        place_for(&[shape(0.2)], 0, orange, true),
        Place::Existing(0)
    );
    assert_eq!(
        place_for(&[shape(0.001)], 0, orange, true),
        Place::New(MaskCombine::Subtract)
    );
}

#[test]
fn test_first_erasing_stroke_has_a_limited_tolerance() {
    let mut session = session();
    let layer = layer(&mut session);
    let wide = SimilaritySettings {
        tolerance: 1.0,
        smoothness: 1.0,
    };
    let whole = MaskShape::RadialGradient {
        center: [0.5; 2],
        radius: [5.0; 2],
        rotation_degrees: 0.0,
    };
    add_mask_component(&mut session, layer, MaskCombine::Add, whole).unwrap();
    // As when the user chooses the brush.
    add_mask_component(&mut session, layer, MaskCombine::Add, wide.shape()).unwrap();
    let stroke = BrushStroke {
        points: vec![WALL, BRIGHT_JACKET],
        radius: 0.06,
        hardness: 1.0,
        strength: 1.0,
        erase: true,
        builds_up: false,
        sizes: Vec::new(),
        strengths: Vec::new(),
    };
    assert_eq!(
        start_color_stroke(&mut session, layer, 1, stroke, wide).unwrap(),
        1
    );
    assert_eq!(
        selected(&session, layer, [BRIGHT_JACKET, WALL]),
        [true, false]
    );
}
