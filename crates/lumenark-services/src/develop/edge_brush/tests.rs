use image::{Rgba, RgbaImage};
use lumenark_core::{ImageFormat, ImageRef, Layer, ManualLens};
use lumenark_image::{Metadata, Renderer};

use super::*;
use crate::develop::history::History;
use crate::develop::layers::{
    add_layer, clear_brush_strokes, duplicate_layer, extend_brush_stroke, remove_layer,
    remove_mask_component,
};
use crate::develop::pen_pressure::PenFactors;

const SIZE: [u32; 2] = [200, 100];

/// A bright sky above a dark roof, which begins at `roof`, as a part of the height.
fn session(roof: f32) -> ImageSession {
    let image = RgbaImage::from_fn(SIZE[0], SIZE[1], |_, y| {
        let is_sky = (y as f32) < roof * SIZE[1] as f32;
        let grey = if is_sky { 210 } else { 50 };
        Rgba([grey, grey, grey, 255])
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

fn stroke(at: [f32; 2], erase: bool) -> BrushStroke {
    BrushStroke {
        points: vec![at],
        radius: 0.1,
        hardness: 1.0,
        strength: 1.0,
        erase,
        builds_up: false,
        sizes: Vec::new(),
        strengths: Vec::new(),
    }
}

fn layer(session: &mut ImageSession) -> LayerId {
    add_layer(session, Layer::exposure(2.0))
}

fn paint(session: &mut ImageSession, layer: LayerId, edited: usize, stroke: BrushStroke) -> usize {
    start_edge_stroke(session, layer, edited, stroke, EdgeSettings::default()).unwrap()
}

/// End the stroke, and wait for its area.
fn finish(session: &mut ImageSession) {
    session.finish_step();
    session.finish_edge_search();
}

fn strokes(session: &ImageSession, layer: LayerId) -> usize {
    components(session, layer)[0].shape.strokes().unwrap().len()
}

fn components(session: &ImageSession, layer: LayerId) -> &[MaskComponent] {
    let layer = session.graph().layer(layer).unwrap();
    layer.mask.as_ref().map_or(&[], |mask| &mask.components)
}

/// What the whole mask selects at a place, as it is rendered.
fn selected(session: &ImageSession, layer: LayerId, [x, y]: [f32; 2]) -> bool {
    let mut graph = session.graph().clone();
    graph.layer_mut(layer).unwrap().enabled = true;
    let image = Renderer::cpu().render_full(&session.photo, &graph).unwrap();
    let mut without = graph.clone();
    without.layer_mut(layer).unwrap().enabled = false;
    let before = Renderer::cpu()
        .render_full(&session.photo, &without)
        .unwrap();
    let [x, y] = [x * SIZE[0] as f32, y * SIZE[1] as f32].map(|value| value as u32);
    image.get(x, y)[0] > before.get(x, y)[0] * 1.5
}

#[test]
fn test_stroke_over_a_roof_line_selects_only_the_sky() {
    let mut session = session(0.5);
    let layer = layer(&mut session);
    let index = paint(&mut session, layer, 0, stroke([0.3, 0.45], false));
    assert!(session.needs_edge_search());
    // The user goes on to the roof.
    let pen = PenFactors::default();
    assert!(extend_brush_stroke(&mut session, layer, index, [0.6, 0.6], pen).unwrap());
    finish(&mut session);

    assert!(!session.needs_edge_search());
    assert!(selected(&session, layer, [0.3, 0.45]));
    assert!(selected(&session, layer, [0.5, 0.45]));
    assert!(!selected(&session, layer, [0.5, 0.55]));
    assert!(!selected(&session, layer, [0.6, 0.6]));
    assert!(!selected(&session, layer, [0.9, 0.45]), "beside the brush");

    // Edits below do not move it.
    let before = components(&session, layer).to_vec();
    session.graph_mut().base.light.exposure = -2.0;
    session.finish_step();
    assert_eq!(components(&session, layer), before);
}

/// The next stroke can begin, and the user can undo, before the area of the first one is there.
#[test]
fn test_every_stroke_is_a_step_and_gets_its_area_later() {
    let mut session = session(0.5);
    let layer = layer(&mut session);
    session.finish_step();
    paint(&mut session, layer, 0, stroke([0.3, 0.4], false));
    session.finish_step();
    paint(&mut session, layer, 0, stroke([0.7, 0.4], false));
    session.finish_step();
    assert!(session.needs_edge_search());

    assert!(session.undo());
    assert_eq!(strokes(&session, layer), 1);
    assert!(session.needs_edge_search(), "undoing does not wait for it");
    while let Some(search) = session.edge_search() {
        session.use_edge_area(search.run().unwrap());
    }
    assert!(selected(&session, layer, [0.3, 0.4]) && !selected(&session, layer, [0.7, 0.4]));
    assert!(session.redo());
    assert!(selected(&session, layer, [0.3, 0.4]) && selected(&session, layer, [0.7, 0.4]));
    assert!(!session.needs_edge_search());
    assert!(session.undo() && session.undo());
    assert!(components(&session, layer).is_empty());
}

/// The first area comes after the release, and must not look like another edit.
#[test]
fn test_late_areas_are_no_steps() {
    let mut session = session(0.5);
    let layer = layer(&mut session);
    session.finish_step();
    paint(&mut session, layer, 0, stroke([0.3, 0.4], false));
    let early = session.edge_search().unwrap();
    let pen = PenFactors::default();
    extend_brush_stroke(&mut session, layer, 0, [0.5, 0.4], pen).unwrap();
    session.finish_step();
    let steps = session.history().log().len();

    assert!(session.use_edge_area(early.run().unwrap()));
    session.finish_step();
    finish(&mut session);
    session.finish_step();
    assert_eq!(session.history().log().len(), steps);
    assert!(selected(&session, layer, [0.5, 0.4]));
}

#[test]
fn test_deleted_layers_and_copies_without_areas() {
    let mut session = session(0.5);
    let first = layer(&mut session);
    paint(&mut session, first, 0, stroke([0.3, 0.4], false));
    let copy = duplicate_layer(&mut session, first).unwrap();
    let search = session.edge_search().unwrap();
    assert!(session.use_edge_area(search.run().unwrap()));
    assert!(
        !session.needs_edge_search(),
        "one search is enough for both"
    );
    assert_eq!(components(&session, copy), components(&session, first));

    paint(&mut session, first, 0, stroke([0.7, 0.4], false));
    remove_layer(&mut session, first).unwrap();
    // The app would wait for it forever, and not save.
    assert!(!session.needs_edge_search());
}

#[test]
fn test_clearing_searches_nothing() {
    let mut session = session(0.5);
    let layer = layer(&mut session);
    paint(&mut session, layer, 0, stroke([0.3, 0.4], false));
    clear_brush_strokes(&mut session, layer, 0).unwrap();
    assert!(!session.needs_edge_search());
    assert!(!selected(&session, layer, [0.3, 0.4]));
}

#[test]
fn test_late_areas_do_not_replace_others() {
    let mut session = session(0.5);
    let layer = layer(&mut session);
    paint(&mut session, layer, 0, stroke([0.3, 0.4], false));
    let first = session.edge_search().unwrap();
    let pen = PenFactors::default();
    extend_brush_stroke(&mut session, layer, 0, [0.5, 0.4], pen).unwrap();

    // It is shown, but the longer stroke still needs another one.
    assert!(session.use_edge_area(first.run().unwrap()));
    assert!(selected(&session, layer, [0.3, 0.4]));
    let second = session.edge_search().unwrap();
    let late = session.edge_search().unwrap();
    assert!(session.use_edge_area(second.run().unwrap()));
    assert!(!session.needs_edge_search() && session.edge_search().is_none());
    assert!(selected(&session, layer, [0.5, 0.4]));

    // The same one comes again, after all was cleared.
    clear_brush_strokes(&mut session, layer, 0).unwrap();
    assert!(!session.use_edge_area(late.run().unwrap()));
    assert!(!selected(&session, layer, [0.3, 0.4]));

    // The component is gone before its area is found.
    paint(&mut session, layer, 0, stroke([0.3, 0.4], false));
    let search = session.edge_search().unwrap();
    remove_mask_component(&mut session, layer, 0).unwrap();
    assert!(!session.use_edge_area(search.run().unwrap()));
}

#[test]
fn test_known_strokes_are_not_painted_twice() {
    let mut session = session(0.5);
    let layer = layer(&mut session);
    for (x, erase) in [(0.2, false), (0.4, false), (0.3, true), (0.8, false)] {
        paint(&mut session, layer, 0, stroke([x, 0.4], erase));
        finish(&mut session);
    }
    let step_by_step = components(&session, layer).to_vec();
    session.edge_brushes.known = KnownEdges::default();
    session.edge_strokes_changed(layer, 0);
    finish(&mut session);
    assert_eq!(components(&session, layer), step_by_step);
    assert!(!selected(&session, layer, [0.3, 0.4]));
}

#[test]
fn test_settings_search_again() {
    let mut session = session(0.5);
    let layer = layer(&mut session);
    paint(&mut session, layer, 0, stroke([0.3, 0.45], false));
    finish(&mut session);
    assert!(!selected(&session, layer, [0.3, 0.55]));

    let settings = EdgeSettings {
        strength: 2.0,
        softness: -1.0,
    };
    set_edge_settings(&mut session, layer, 0, settings).unwrap();
    finish(&mut session);
    let changed = EdgeSettings::of(&components(&session, layer)[0].shape).unwrap();
    assert_eq!((changed.strength, changed.softness), (1.0, 0.0));
    assert!(
        selected(&session, layer, [0.3, 0.55]),
        "no edge is that strong"
    );
    assert!(set_edge_settings(&mut session, layer, 7, settings).is_err());
}

/// Erasing must remove from everything that the mask selects, and painting must be visible.
#[test]
fn test_erase_from_other_areas() {
    let mut session = session(0.5);
    let layer = layer(&mut session);
    let whole = MaskShape::LuminanceRange {
        min: 0.0,
        max: 1.0,
        smoothness: 0.0,
    };
    add_mask_component(&mut session, layer, MaskCombine::Add, whole).unwrap();
    let erased = paint(&mut session, layer, 0, stroke([0.3, 0.45], true));
    finish(&mut session);
    assert_eq!(erased, 1);
    assert!(!selected(&session, layer, [0.3, 0.45]));
    assert!(
        selected(&session, layer, [0.3, 0.55]),
        "only up to the edge"
    );

    let again = paint(&mut session, layer, erased, stroke([0.6, 0.45], true));
    finish(&mut session);
    assert_eq!(again, 1);
    assert!(!selected(&session, layer, [0.6, 0.45]));

    let painted = paint(&mut session, layer, again, stroke([0.3, 0.45], false));
    finish(&mut session);
    assert_eq!(painted, 2);
    assert!(selected(&session, layer, [0.3, 0.45]) && !selected(&session, layer, [0.6, 0.45]));
    // The one that was edited before would be below what was erased.
    assert_eq!(paint(&mut session, layer, 2, stroke([0.6, 0.45], false)), 2);
}

#[test]
fn test_erase_own_strokes() {
    let mut session = session(0.5);
    let layer = layer(&mut session);
    paint(&mut session, layer, 0, stroke([0.3, 0.45], false));
    assert_eq!(paint(&mut session, layer, 0, stroke([0.3, 0.45], true)), 0);
    finish(&mut session);
    assert_eq!(components(&session, layer).len(), 1);
    assert!(!selected(&session, layer, [0.3, 0.45]));
}

#[test]
fn test_places_for_strokes() {
    let edge = |combine| MaskComponent {
        combine,
        shape: EdgeSettings::default().shape(),
    };
    let round = || MaskComponent {
        combine: MaskCombine::Add,
        shape: MaskShape::Brush { strokes: vec![] },
    };
    use MaskCombine::{Add, Intersect, Subtract};
    for (components, edited, erase, expected) in [
        (vec![], 0, false, Place::New(Add)),
        (vec![], 0, true, Place::New(Add)),
        (vec![edge(Add)], 0, true, Place::Existing(0)),
        (vec![round()], 0, false, Place::New(Add)),
        (vec![round()], 0, true, Place::New(Subtract)),
        // It was added when the user chose the brush.
        (vec![round(), edge(Add)], 1, true, Place::Removing(1)),
        (vec![edge(Add), round()], 0, false, Place::Existing(0)),
        (vec![edge(Add), edge(Subtract)], 0, false, Place::New(Add)),
        (vec![edge(Add), edge(Subtract)], 0, true, Place::Removing(1)),
        (vec![round(), edge(Intersect)], 1, true, Place::Existing(1)),
        (vec![round(), edge(Intersect)], 1, false, Place::Existing(1)),
    ] {
        let place = place_for(&components, edited, erase, &|c| is_edge_brush(&c.shape));
        assert_eq!(place, expected);
    }
}

#[test]
fn test_area_moves_with_the_lens_correction() {
    let mut session = session(0.5);
    let layer = layer(&mut session);
    paint(&mut session, layer, 0, stroke([0.2, 0.3], false));
    let before = session.graph().clone();
    session
        .set_lens(LensCorrection {
            manual: ManualLens {
                distortion: 60.0,
                ..ManualLens::default()
            },
            ..LensCorrection::default()
        })
        .unwrap();
    assert!(!session.needs_edge_search());
    let MaskShape::EdgeBrush { strokes, image, .. } = &components(&session, layer)[0].shape else {
        panic!("another shape");
    };
    let MaskShape::EdgeBrush { strokes: old, .. } = &before
        .layer(layer)
        .unwrap()
        .mask
        .as_ref()
        .unwrap()
        .components[0]
        .shape
    else {
        panic!("another shape");
    };
    assert_ne!(strokes[0].points, old[0].points);
    let [x, y] = strokes[0].points[0];
    let place = [x * image.width() as f32, y * image.height() as f32].map(|v| v as usize);
    assert!(image.values()[place[1] * image.width() as usize + place[0]] > 250);
}

#[test]
fn test_edges_are_known_before_the_first_stroke() {
    let mut session = session(0.5);
    let preparation = session.edge_preparation().unwrap();
    assert!(session.edge_preparation().is_none(), "once is enough");
    let found = preparation.run().unwrap();
    assert!(session.edge_brushes.known.0.lock().unwrap().edges.is_some());
    assert!(!session.use_edge_area(found), "there is no stroke yet");
}

/// A long stroke gets many areas that are outdated at once, and each is as large as the photo.
#[test]
fn test_long_strokes_keep_few_areas() {
    let mut session = session(0.5);
    let layer = layer(&mut session);
    paint(&mut session, layer, 0, stroke([0.1, 0.4], false));
    for step in 1..20 {
        let search = session.edge_search().unwrap();
        let place = [0.1 + step as f32 * 0.03, 0.4];
        let pen = PenFactors::default();
        extend_brush_stroke(&mut session, layer, 0, place, pen).unwrap();
        assert!(session.use_edge_area(search.run().unwrap()));
        assert!(session.edge_brushes.outdated.len() <= 2, "{step}");
    }
    assert!(session.needs_edge_search());
}

#[test]
fn test_prints_have_finished_areas() {
    let mut session = session(0.5);
    let layer = layer(&mut session);
    paint(&mut session, layer, 0, stroke([0.3, 0.4], false));
    assert!(!session.take_found_at_once());
    let printed = session.print_photo();
    assert_eq!(printed.graph, *session.graph());
    assert!(!session.needs_edge_search());
    // The app has to draw the photo again.
    assert!(session.take_found_at_once() && !session.take_found_at_once());
}
