use image::{Rgba, RgbaImage};
mod file_tests;

use lumenark_core::{BrushStroke, ImageFormat, ImageRef, LensProfile, MaskCombine, MaskComponent};
use lumenark_image::{ImageError, Metadata};

use super::*;
use crate::develop::history::History;
use crate::develop::layers::{add_brush_stroke, add_layer, add_mask_component, group_layers};
use crate::preset_store::PresetStore;

const CIRCLE: MaskShape = MaskShape::RadialGradient {
    center: [0.25, 0.4],
    radius: [0.1, 0.15],
    rotation_degrees: 20.0,
};

/// A grey photo with a red square in the middle of the left half.
fn picture([width, height]: [u32; 2], has_subject: bool) -> RgbaImage {
    RgbaImage::from_fn(width, height, |x, y| {
        let is_inside = |value: u32, from: f32, to: f32, side: u32| {
            (from..to).contains(&(value as f32 / side as f32))
        };
        if has_subject && is_inside(x, 0.15, 0.35, width) && is_inside(y, 0.35, 0.65, height) {
            Rgba([200, 30, 30, 255])
        } else {
            Rgba([120, 120, 120, 255])
        }
    })
}

fn session(size: [u32; 2], geometry: Geometry, has_subject: bool) -> ImageSession {
    session_with(picture(size, has_subject), geometry)
}

fn session_with(image: RgbaImage, geometry: Geometry) -> ImageSession {
    let size = [image.width(), image.height()];
    let image_ref = ImageRef::new(
        "a.png".into(),
        size[0],
        size[1],
        ImageFormat::Png,
        String::new(),
    );
    let mut graph = EditGraph::new(image_ref.id);
    graph.geometry = geometry;
    ImageSession::new(
        image_ref,
        graph.clone(),
        Renderer::cpu().prepare(image, None),
        Metadata::default(),
        None,
        History::fresh(&graph),
    )
}

fn turned(quarter_turns: u8, flipped: bool) -> Geometry {
    Geometry {
        quarter_turns,
        flipped,
        ..Geometry::default()
    }
}

fn add_shape(session: &mut ImageSession, shape: MaskShape) -> LayerId {
    let id = add_layer(session, Layer::exposure(1.0));
    add_mask_component(session, id, MaskCombine::Add, shape).unwrap();
    id
}

fn template(session: &ImageSession, ids: &[LayerId]) -> LayerTemplate {
    LayerTemplate::from_session("Test".into(), session, ids)
        .unwrap()
        .unwrap()
}

fn apply(template: &LayerTemplate, session: &mut ImageSession) -> Vec<(LayerId, MaskDoubt)> {
    let placed = session.template_search(template).unwrap().run().unwrap();
    let doubts = placed.doubts.clone();
    add_placed_layers(session, placed);
    doubts
}

fn shape(layer: &Layer) -> &MaskShape {
    &layer.mask.as_ref().unwrap().components[0].shape
}

fn assert_near(a: [f32; 2], b: [f32; 2]) {
    let is_near = (a[0] - b[0]).abs() < 1e-4 && (a[1] - b[1]).abs() < 1e-4;
    assert!(is_near, "{a:?} is not {b:?}");
}

#[test]
fn test_whole_stack_is_recreated() {
    let mut source = session([30, 20], Geometry::default(), false);
    let circle = add_shape(&mut source, CIRCLE);
    let other = add_layer(&mut source, Layer::exposure(-1.0));
    let group = group_layers(&mut source, &[circle, other], "Skin").unwrap();
    source.graph.layer_mut(group).unwrap().opacity = 0.5;
    source.graph.layer_mut(other).unwrap().enabled = false;
    add_layer(&mut source, Layer::exposure(2.0));

    let template = template(&source, &[]);
    assert_eq!(template.layer_count(), 4);
    let mut target = session([60, 40], Geometry::default(), false);
    add_layer(&mut target, Layer::exposure(0.1));
    assert_eq!(apply(&template, &mut target), []);

    // It is added above what is there, and has IDs of its own.
    assert_eq!(target.graph.layers.len(), 3);
    let mut added = target.graph.layers[1..].to_vec();
    assert_ne!(added[0].id, group);
    let same_ids = |layer: &mut Layer, id: LayerId| layer.id = id;
    let expected = source.graph.layers.clone();
    same_ids(&mut added[0], expected[0].id);
    same_ids(&mut added[1], expected[1].id);
    if let LayerType::Group { layers } = &mut added[0].layer_type {
        same_ids(&mut layers[0], circle);
        same_ids(&mut layers[1], other);
        let MaskShape::RadialGradient { radius, .. } =
            &mut layers[0].mask.as_mut().unwrap().components[0].shape
        else {
            panic!("another shape");
        };
        assert_near(*radius, [0.1, 0.15]);
        *radius = [0.1, 0.15];
    }
    assert_eq!(added, expected);

    // It can be undone in one step.
    target.finish_step();
    assert!(target.undo());
    assert!(target.graph.layers.is_empty());
}

#[test]
fn test_only_chosen_layers() {
    let mut source = session([30, 20], Geometry::default(), false);
    assert_eq!(
        LayerTemplate::from_session("Empty".into(), &source, &[]).unwrap(),
        None
    );
    let below = add_shape(&mut source, CIRCLE);
    add_layer(&mut source, Layer::exposure(1.0));
    let layers = template(&source, &[below]).layers().unwrap();
    assert_eq!(layers.len(), 1);
    assert_eq!(shape(&layers[0]), &CIRCLE);
}

#[test]
fn test_circles_stay_circles() {
    let mut source = session([400, 200], Geometry::default(), false);
    let round = MaskShape::RadialGradient {
        center: [0.25, 0.4],
        radius: [0.1, 0.2],
        rotation_degrees: 0.0,
    };
    add_shape(&mut source, round);
    let mut target = session([200, 400], Geometry::default(), false);
    apply(&template(&source, &[]), &mut target);
    let MaskShape::RadialGradient { center, radius, .. } = shape(&target.graph.layers[0]) else {
        panic!("another shape");
    };
    assert_near(*center, [0.25, 0.4]);
    // 40 pixels in both directions.
    assert_near(*radius, [0.2, 0.1]);
}

/// The strength of a mask at a place that is a fraction of what is shown.
fn shown_strength(session: &ImageSession, place: [f32; 2]) -> f32 {
    let photo = session.photo_size();
    let [x, y] = session.graph.geometry.frame(photo).to_photo([
        place[0] * session.size()[0] as f32,
        place[1] * session.size()[1] as f32,
    ]);
    let size = photo.map(|side| side as f32);
    match shape(&session.graph.layers[0]) {
        MaskShape::LinearGradient { start, end } => {
            let step = [0, 1].map(|axis| (end[axis] - start[axis]) * size[axis]);
            let offset = [x - start[0] * size[0], y - start[1] * size[1]];
            (offset[0] * step[0] + offset[1] * step[1]) / (step[0].powi(2) + step[1].powi(2))
        }
        MaskShape::RadialGradient {
            center,
            radius,
            rotation_degrees,
        } => {
            let offset = [x - center[0] * size[0], y - center[1] * size[1]];
            let (sin, cos) = rotation_degrees.to_radians().sin_cos();
            let across = (offset[0] * cos + offset[1] * sin) / (radius[0] * size[0]);
            let down = (offset[1] * cos - offset[0] * sin) / (radius[1] * size[1]);
            across.hypot(down)
        }
        _ => panic!("another shape"),
    }
}

#[test]
fn test_masks_look_the_same_in_turned_photos() {
    let sky = MaskShape::LinearGradient {
        start: [0.1, 0.0],
        end: [0.2, 0.5],
    };
    for shape in [sky, CIRCLE] {
        let mut source = session([400, 300], Geometry::default(), false);
        add_shape(&mut source, shape);
        let original = template(&source, &[]);
        for quarter_turns in 0..4 {
            for flipped in [false, true] {
                let geometry = turned(quarter_turns, flipped);
                let size = geometry.turned_size([400, 300]).map(|side| side as u32);
                let mut target = session(size, geometry, false);
                apply(&original, &mut target);
                // And back into a template.
                let mut last = session([400, 300], Geometry::default(), false);
                apply(&template(&target, &[]), &mut last);
                for place in [[0.1, 0.2], [0.6, 0.3], [0.4, 0.9]] {
                    let expected = shown_strength(&source, place);
                    for session in [&target, &last] {
                        let found = shown_strength(session, place);
                        let difference = (found - expected).abs();
                        assert!(difference < 0.02, "{geometry:?}: {found} is not {expected}");
                    }
                }
            }
        }
    }
}

#[test]
fn test_painted_masks_should_be_checked() {
    let mut source = session([400, 200], Geometry::default(), false);
    let id = add_layer(&mut source, Layer::exposure(1.0));
    let stroke = BrushStroke {
        points: vec![[0.2, 0.3]],
        radius: 0.05,
        hardness: 0.5,
        strength: 1.0,
        erase: false,
        builds_up: false,
        sizes: Vec::new(),
        strengths: Vec::new(),
    };
    add_mask_component(
        &mut source,
        id,
        MaskCombine::Add,
        MaskShape::Brush {
            strokes: Vec::new(),
        },
    )
    .unwrap();
    add_brush_stroke(&mut source, id, 0, stroke).unwrap();
    let mut target = session([200, 400], turned(1, false), false);
    let doubts = apply(&template(&source, &[]), &mut target);
    let layer = &target.graph.layers[0];
    assert_eq!(doubts, [(layer.id, MaskDoubt::Painted)]);
    let MaskShape::Brush { strokes } = shape(layer) else {
        panic!("another shape");
    };
    assert_near(strokes[0].points[0], [0.3, 0.8]);
    assert_near([strokes[0].radius, 0.0], [0.1, 0.0]);
}

fn session_with_subject() -> ImageSession {
    let mut source = session([120, 80], Geometry::default(), true);
    let subject = source.subject_search([[0.05, 0.2], [0.45, 0.8]]).run();
    add_shape(&mut source, subject.unwrap());
    source
}

/// Which part of the mask is selected at a fraction of the photo.
fn selected(layer: &Layer, [x, y]: [f32; 2]) -> u8 {
    let MaskShape::Subject { image, .. } = shape(layer) else {
        panic!("another shape");
    };
    let column = (x * image.width() as f32) as usize;
    let row = (y * image.height() as f32) as usize;
    image.values()[row * image.width() as usize + column]
}

#[test]
fn test_subjects_are_searched_for_again() {
    let source = session_with_subject();
    let template = template(&source, &[]);
    // Nothing of the photo is in the template.
    let layers = template.layers().unwrap();
    assert_eq!(selected(&layers[0], [0.0, 0.0]), 0);

    let mut target = session([240, 160], Geometry::default(), true);
    let doubts = apply(&template, &mut target);
    let layer = &target.graph.layers[0];
    assert_eq!(doubts, [(layer.id, MaskDoubt::FoundSubject)]);
    assert!(layer.enabled);
    assert!(selected(layer, [0.25, 0.5]) > 200);
    assert!(selected(layer, [0.75, 0.5]) < 50);
}

/// A mask as it is stored after finding hair.
fn hair() -> MaskShape {
    MaskShape::People {
        parts: vec![PersonPart::Hair],
        people: vec![[0.25, 0.5]],
        image: Arc::new(MaskImage::new(2, 1, vec![255, 0]).unwrap()),
    }
}

#[test]
fn test_layer_without_people_is_hidden() {
    let mut source = session([120, 80], Geometry::default(), false);
    add_shape(&mut source, hair());
    let template = template(&source, &[]);
    // Nothing of the photo is in the template.
    let MaskShape::People { image, .. } = shape(&template.layers().unwrap()[0]).clone() else {
        panic!("another shape");
    };
    assert_eq!(image.values(), [0]);

    let mut target = session([120, 80], Geometry::default(), false);
    let doubts = apply(&template, &mut target);
    let layer = &target.graph.layers[0];
    assert_eq!(doubts, [(layer.id, MaskDoubt::MissingSubject)]);
    assert!(!layer.enabled);
}

/// Blue sky above dark ground, up to a part of the height.
fn landscape(horizon: f32) -> ImageSession {
    let image = RgbaImage::from_fn(300, 200, |x, y| {
        let height = y as f32 / 200.0;
        if height < horizon {
            let light = (height * 90.0) as u8;
            Rgba([90 + light, 140 + light, 215, 255])
        } else {
            // Grass is not smooth.
            let noise = ((x as f32 * 12.9898 + y as f32 * 78.233).sin() * 43_758.547).fract();
            let noise = (noise.abs() * 40.0) as u8;
            Rgba([40 + noise, 65 + noise, 20 + noise, 255])
        }
    });
    session_with(image, Geometry::default())
}

#[test]
fn test_sky_is_searched_for_again() {
    let mut source = landscape(0.4);
    let sky = source.sky_search().run().unwrap();
    // Several layers can use it.
    add_shape(&mut source, sky.clone());
    add_shape(&mut source, sky);
    let template = template(&source, &[]);
    let image = |layer: &Layer| match shape(layer) {
        MaskShape::Sky { image } => Arc::clone(image),
        _ => panic!("another shape"),
    };
    // Nothing of the photo is in the template.
    assert_eq!(image(&template.layers().unwrap()[0]).values(), [0]);

    let mut target = landscape(0.7);
    let doubts = apply(&template, &mut target);
    assert_eq!(doubts.len(), 2);
    for (layer, (id, doubt)) in target.graph.layers.iter().zip(doubts) {
        assert_eq!((id, doubt), (layer.id, MaskDoubt::FoundSubject));
        let image = image(layer);
        let row = |part: f32| {
            let row = (part * image.height() as f32) as usize;
            image.values()[row * image.width() as usize + image.width() as usize / 2]
        };
        assert!(layer.enabled && row(0.55) > 200 && row(0.85) < 50);
    }

    let mut target = landscape(0.0);
    assert!(matches!(
        target.sky_search().run(),
        Err(ServiceError::NoSky)
    ));
    let doubts = apply(&template, &mut target);
    assert!(
        doubts
            .iter()
            .all(|(_, doubt)| *doubt == MaskDoubt::MissingSubject)
    );
    assert!(target.graph.layers.iter().all(|layer| !layer.enabled));
}

#[test]
fn test_edges_are_searched_for_again() {
    use crate::develop::edge_brush::{EdgeSettings, start_edge_stroke};

    let photo = |roof: u32| {
        RgbaImage::from_fn(120, 80, |_, y| {
            let grey = if y < roof { 210 } else { 50 };
            Rgba([grey, grey, grey, 255])
        })
    };
    let mut source = session_with(photo(40), Geometry::default());
    let id = add_layer(&mut source, Layer::exposure(1.0));
    let stroke = BrushStroke {
        points: vec![[0.5, 0.4]],
        radius: 0.25,
        hardness: 1.0,
        strength: 1.0,
        erase: false,
        builds_up: false,
        sizes: Vec::new(),
        strengths: Vec::new(),
    };
    start_edge_stroke(&mut source, id, 0, stroke, EdgeSettings::default()).unwrap();
    source.finish_edge_search();
    let selected = |layer: &Layer, row: usize| {
        let MaskShape::EdgeBrush { image, .. } = shape(layer) else {
            panic!("another shape");
        };
        image.values()[row * 120 + 60] > 128
    };
    let layer = source.graph.layer(id).unwrap();
    assert!(selected(layer, 38) && !selected(layer, 42));

    // Nothing of the photo is in the template.
    let template = template(&source, &[]);
    let MaskShape::EdgeBrush { image, strokes, .. } = shape(&template.layers().unwrap()[0]).clone()
    else {
        panic!("another shape");
    };
    assert_eq!((image.values(), strokes.len()), (&[0][..], 1));

    let mut target = session_with(photo(50), Geometry::default());
    let doubts = apply(&template, &mut target);
    let layer = &target.graph.layers[0];
    assert_eq!(doubts, [(layer.id, MaskDoubt::Painted)]);
    assert!(layer.enabled && selected(layer, 48) && !selected(layer, 52));
}

#[test]
fn test_similarity_brush_keeps_its_colors_in_other_photos() {
    use crate::develop::color_brush::{SimilaritySettings, start_color_stroke};

    let photo = || RgbaImage::from_pixel(120, 80, Rgba([200, 30, 35, 255]));
    let mut source = session_with(photo(), Geometry::default());
    let id = add_layer(&mut source, Layer::exposure(1.0));
    let stroke = BrushStroke {
        points: vec![[0.25, 0.4]],
        radius: 0.1,
        hardness: 1.0,
        strength: 1.0,
        erase: false,
        builds_up: false,
        sizes: Vec::new(),
        strengths: Vec::new(),
    };
    start_color_stroke(&mut source, id, 0, stroke, SimilaritySettings::default()).unwrap();
    let painted = shape(source.graph.layer(id).unwrap()).clone();

    // Flipped, so that the stroke is on the other side.
    let flipped = Geometry {
        flipped: true,
        ..Geometry::default()
    };
    let mut target = session_with(photo(), flipped);
    let doubts = apply(&template(&source, &[]), &mut target);
    let layer = &target.graph.layers[0];
    assert_eq!(doubts, [(layer.id, MaskDoubt::Painted)]);
    let [before, after] = [&painted, shape(layer)].map(|shape| match shape {
        MaskShape::ColorBrush {
            strokes, colors, ..
        } => (strokes[0].points[0], colors.clone()),
        other => panic!("{other:?}"),
    });
    assert_eq!(after.1, before.1);
    assert!((after.0[0] - 0.75).abs() < 1e-3, "{:?}", after.0);
}

#[test]
fn test_layer_without_subject_is_hidden() {
    let source = session_with_subject();
    let mut target = session([120, 80], Geometry::default(), false);
    let doubts = apply(&template(&source, &[]), &mut target);
    let layer = &target.graph.layers[0];
    assert_eq!(doubts, [(layer.id, MaskDoubt::MissingSubject)]);
    assert!(!layer.enabled);
    assert_eq!(
        layer.mask.as_ref().unwrap().components,
        [] as [MaskComponent; 0]
    );
}

#[test]
fn test_invalid_lens_is_not_reported_as_a_missing_subject() {
    let template = template(&session_with_subject(), &[]);
    let mut target = session([120, 80], Geometry::default(), true);
    target.graph_mut().lens.profile = Some(LensProfile {
        lens: "Damaged saved profile".into(),
        is_embedded: false,
        focal_length: 25.0,
        aperture: Some(2.8),
        distortion: None,
        fringes: None,
        vignetting: Some([3.4e38, 1e38, -3.4e38]),
    });
    target.graph_mut().lens.vignetting_amount = 200.0;

    let result = target.template_search(&template).unwrap().run();
    assert!(matches!(
        result,
        Err(ServiceError::Image(ImageError::LensCorrection))
    ));
}

#[test]
fn test_photos_that_are_not_open() {
    let dir = tempfile::tempdir().unwrap();
    let catalog = Catalog::open_or_create(&dir.path().join("a.lumcat")).unwrap();
    let mut ids = Vec::new();
    for (name, has_file) in [("a.png", true), ("b.png", false)] {
        let path = dir.path().join(name);
        if has_file {
            picture([240, 160], true).save(&path).unwrap();
        }
        let image = ImageRef::new(path, 240, 160, ImageFormat::Png, name.into());
        catalog
            .insert_image_with_graph(&image, &EditGraph::new(image.id))
            .unwrap();
        ids.push(image.id);
    }
    let run = |template: LayerTemplate| {
        let report = TemplateJob::new(&catalog, template, &ids).unwrap().run();
        let result = (report.photos.len(), report.failed);
        for (id, placed) in report.photos {
            finish_template(&catalog, id, placed).unwrap();
        }
        result
    };
    let layers = |id| catalog.get_image(id).unwrap().1.layers;

    // Subjects need the photo.
    assert_eq!(run(template(&session_with_subject(), &[])), (1, 1));
    assert!(selected(&layers(ids[0])[0], [0.25, 0.5]) > 200);
    assert!(layers(ids[1]).is_empty());

    let mut source = session([30, 20], Geometry::default(), false);
    add_shape(&mut source, CIRCLE);
    assert_eq!(run(template(&source, &[])), (2, 0));
    assert_eq!(layers(ids[0]).len(), 2);
    assert_eq!(layers(ids[1]).len(), 1);

    // It is a step in the history.
    let (_, graph) = catalog.get_image(ids[1]).unwrap();
    let mut history = History::load_from(&catalog, ids[1], &graph).unwrap();
    assert!(history.undo().unwrap().layers.is_empty());
}

#[test]
fn test_template_of_a_newer_version_does_not_affect_others() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("layer-templates.json");
    let mut source = session([30, 20], Geometry::default(), false);
    add_shape(&mut source, CIRCLE);
    let good = template(&source, &[]);
    let mut newer = good.clone();
    newer.name = "Newer".into();
    newer.edits["version"] = 1000.into();

    let mut store = PresetStore::load(path.clone());
    store.upsert(good.clone());
    store.upsert(newer.clone());
    store.save().unwrap();
    let store = PresetStore::<LayerTemplate>::load(path);
    assert_eq!(store.presets(), [good, newer]);
    let use_in = |name| source.template_search(store.find(name).unwrap()).is_ok();
    assert!(use_in("Test"));
    assert!(!use_in("Newer"));
}
