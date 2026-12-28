use image::{Rgba, RgbaImage};
use lumenark_core::{
    Adjustments, EditGraph, Geometry, ImageFormat, ImageId, ImageRef, WhiteBalance,
};
use lumenark_image::{Metadata, Renderer};

use super::*;

/// A session with one exposure layer per name, bottom first.
fn session(names: &[&str]) -> ImageSession {
    let image = RgbaImage::from_pixel(8, 4, Rgba([100, 100, 100, 255]));
    let image_ref = ImageRef::new("a.png".into(), 8, 4, ImageFormat::Png, String::new());
    let graph = EditGraph::new(ImageId::new());
    let mut session = ImageSession::new(
        image_ref,
        graph.clone(),
        Renderer::cpu().prepare(image, None),
        Metadata::default(),
        None,
        crate::History::fresh(&graph),
    );
    for name in names {
        let mut layer = Layer::exposure(0.0);
        layer.name = (*name).to_string();
        add_layer(&mut session, layer);
    }
    session
}

/// The stack as text, bottom first, with the content of groups in brackets.
fn outline(session: &ImageSession) -> String {
    fn describe(layers: &[Layer]) -> String {
        let names = layers.iter().map(|layer| match &layer.layer_type {
            LayerType::Group { layers } => format!("{}[{}]", layer.name, describe(layers)),
            LayerType::Adjustments(_) | LayerType::Effect(_) => layer.name.clone(),
        });
        names.collect::<Vec<_>>().join(" ")
    }
    describe(&session.graph().layers)
}

fn id(session: &ImageSession, name: &str) -> LayerId {
    fn find(layers: &[Layer], name: &str) -> Option<LayerId> {
        layers.iter().find_map(|layer| {
            (layer.name == name)
                .then_some(layer.id)
                .or_else(|| find(layer.children(), name))
        })
    }
    find(&session.graph().layers, name).unwrap()
}

fn group(session: &mut ImageSession, names: &[&str], name: &str) {
    let ids: Vec<_> = names.iter().map(|name| id(session, name)).collect();
    group_layers(session, &ids, name).unwrap();
}

/// `a G[b c] d`
fn session_with_group() -> ImageSession {
    let mut session = session(&["a", "b", "c", "d"]);
    group(&mut session, &["b", "c"], "G");
    session
}

fn layer<'a>(session: &'a ImageSession, name: &str) -> &'a Layer {
    session.graph().layer(id(session, name)).unwrap()
}

fn stroke(points: Vec<[f32; 2]>) -> BrushStroke {
    BrushStroke {
        points,
        radius: 0.1,
        hardness: 0.5,
        strength: 1.0,
        erase: false,
        builds_up: false,
        sizes: Vec::new(),
        strengths: Vec::new(),
    }
}

#[test]
fn unknown_layers_are_reported() {
    let mut session = session(&["a"]);
    let unknown = LayerId::new();
    assert!(matches!(
        remove_layer(&mut session, unknown),
        Err(ServiceError::LayerNotFound(id)) if id == unknown
    ));
    assert!(rename_layer(&mut session, unknown, "x").is_err());
    let a = id(&session, "a");
    assert!(move_layer_to(&mut session, a, unknown).is_err());
    assert_eq!(outline(&session), "a");
}

#[test]
fn properties_can_be_changed_inside_groups() {
    let mut session = session_with_group();
    let b = id(&session, "b");
    set_layer_enabled(&mut session, b, false).unwrap();
    set_layer_opacity(&mut session, b, 1.5).unwrap();
    set_layer_blend_mode(&mut session, b, BlendMode::Multiply).unwrap();
    set_layer_color_tag(&mut session, b, Some(ColorTag::Blue)).unwrap();
    set_layer_adjustments(&mut session, b, Adjustments::with_exposure(-1.0)).unwrap();
    rename_layer(&mut session, b, "sky").unwrap();

    let sky = layer(&session, "sky");
    assert!(!sky.enabled);
    assert_eq!(sky.opacity, 1.0);
    assert_eq!(sky.blend_mode, BlendMode::Multiply);
    assert_eq!(sky.color_tag, Some(ColorTag::Blue));
    assert_eq!(
        sky.layer_type,
        LayerType::Adjustments(Adjustments::with_exposure(-1.0))
    );
}

#[test]
fn layers_can_be_removed_inside_groups() {
    let mut session = session_with_group();
    let b = id(&session, "b");
    remove_layer(&mut session, b).unwrap();
    assert_eq!(outline(&session), "a G[c] d");
}

#[test]
fn reordering_stays_within_the_group() {
    let mut session = session_with_group();
    let (a, b) = (id(&session, "a"), id(&session, "b"));
    reorder_layer(&mut session, b, 1).unwrap();
    assert_eq!(outline(&session), "a G[c b] d");
    reorder_layer(&mut session, b, 2).unwrap(); // no such position
    assert_eq!(outline(&session), "a G[c b] d");
    reorder_layer(&mut session, a, 2).unwrap();
    assert_eq!(outline(&session), "G[c b] d a");
}

#[test]
fn layers_can_be_moved_between_groups() {
    let mut session = session_with_group();
    let [a, b, d, group_id] = ["a", "b", "d", "G"].map(|name| id(&session, name));
    move_layer_to(&mut session, a, b).unwrap();
    assert_eq!(outline(&session), "G[b a c] d");
    move_layer_to(&mut session, b, d).unwrap();
    assert_eq!(outline(&session), "G[a c] d b");
    move_layer_to(&mut session, b, group_id).unwrap();
    assert_eq!(outline(&session), "b G[a c] d");

    // A group cannot be moved into itself.
    move_layer_to(&mut session, group_id, a).unwrap();
    move_layer_to(&mut session, group_id, group_id).unwrap();
    assert_eq!(outline(&session), "b G[a c] d");
}

#[test]
fn layers_can_be_moved_into_an_empty_group() {
    let mut session = session(&["a"]);
    add_layer(&mut session, Layer::group("G", vec![]));
    let (a, group_id) = (id(&session, "a"), id(&session, "G"));
    move_layer_to(&mut session, a, group_id).unwrap();
    assert_eq!(outline(&session), "G[a]");
}

#[test]
fn duplicates_have_ids_of_their_own() {
    let mut session = session_with_group();
    let (b, group_id) = (id(&session, "b"), id(&session, "G"));
    let copy = duplicate_layer(&mut session, group_id).unwrap();
    assert_eq!(outline(&session), "a G[b c] G copy[b c] d");

    let copied_b = session.graph().layer(copy).unwrap().children()[0].id;
    assert_ne!(copied_b, b);
    set_layer_adjustments(&mut session, copied_b, Adjustments::with_exposure(2.0)).unwrap();
    let original = session.graph().layer(b).unwrap();
    assert_eq!(
        original.layer_type,
        LayerType::Adjustments(Adjustments::with_exposure(0.0))
    );

    duplicate_layer(&mut session, b).unwrap();
    assert_eq!(outline(&session), "a G[b b copy c] G copy[b c] d");
}

#[test]
fn a_group_takes_the_place_of_its_topmost_layer() {
    let mut session = session(&["a", "b", "c", "d"]);
    group(&mut session, &["c", "a"], "G"); // the order of selection is ignored
    assert_eq!(outline(&session), "b G[a c] d");
}

#[test]
fn layers_of_different_groups_can_be_grouped() {
    let mut session = session_with_group();
    group(&mut session, &["a", "b"], "H");
    assert_eq!(outline(&session), "G[H[a b] c] d");
    // "a" moves together with its group.
    group(&mut session, &["a", "H", "d"], "I");
    assert_eq!(outline(&session), "G[c] I[H[a b] d]");
    assert!(matches!(
        group_layers(&mut session, &[], "J"),
        Err(ServiceError::NothingToGroup)
    ));
}

#[test]
fn ungrouping_keeps_position_and_order() {
    let mut session = session_with_group();
    group(&mut session, &["G", "d"], "H");
    assert_eq!(outline(&session), "a H[G[b c] d]");
    let (b, group_id) = (id(&session, "b"), id(&session, "G"));
    let released = ungroup_layers(&mut session, group_id).unwrap();
    assert_eq!(released.len(), 2);
    assert_eq!(outline(&session), "a H[b c d]");
    assert!(matches!(
        ungroup_layers(&mut session, b),
        Err(ServiceError::NotAGroup(_))
    ));
    assert_eq!(outline(&session), "a H[b c d]");
}

#[test]
fn masks_can_be_edited_inside_groups() {
    let mut session = session_with_group();
    let b = id(&session, "b");
    assert!(set_mask_feather(&mut session, b, 0.5).is_err()); // no mask yet

    let gradient = |end| MaskShape::LinearGradient {
        start: [0.0, 0.0],
        end,
    };
    add_mask_component(&mut session, b, MaskCombine::Add, gradient([1.0, 0.0])).unwrap();
    set_mask_component_shape(&mut session, b, 0, gradient([0.0, 1.0])).unwrap();
    set_mask_component_combine(&mut session, b, 0, MaskCombine::Subtract).unwrap();
    set_mask_feather(&mut session, b, 2.0).unwrap();
    set_mask_density(&mut session, b, -1.0).unwrap();
    set_mask_edge_smoothness(&mut session, b, 2.0).unwrap();
    let mask = session.graph().layer(b).unwrap().mask.as_ref().unwrap();
    assert_eq!(mask.edge_smoothness, 1.0);
    set_mask_inverted(&mut session, b, true).unwrap();

    let mask = layer(&session, "b").mask.clone().unwrap();
    assert_eq!(mask.components[0].shape, gradient([0.0, 1.0]));
    assert_eq!(mask.components[0].combine, MaskCombine::Subtract);
    assert_eq!((mask.feather, mask.density), (1.0, 0.0));
    assert!(mask.inverted);

    assert!(remove_mask_component(&mut session, b, 1).is_err());
    remove_mask_component(&mut session, b, 0).unwrap();
    assert_eq!(layer(&session, "b").mask, None);
}

#[test]
fn pressure_is_kept_at_each_point() {
    let mut session = session(&["a"]);
    let a = id(&session, "a");
    let brush = MaskShape::Brush { strokes: vec![] };
    add_mask_component(&mut session, a, MaskCombine::Add, brush).unwrap();
    let start = BrushStroke {
        strengths: vec![0.1],
        ..stroke(vec![[0.1, 0.1]])
    };
    add_brush_stroke(&mut session, a, 0, start).unwrap();
    let mut extend = |x: f32, strength: Option<f32>| {
        let factors = PenFactors {
            size: Some(0.5), // Not used by this stroke.
            strength,
        };
        extend_brush_stroke(&mut session, a, 0, [x, 0.1], factors).unwrap()
    };
    assert!(!extend(0.1, Some(0.12)));
    assert!(extend(0.1, Some(0.5)), "pressed harder without moving");
    assert!(extend(0.3, Some(0.5)));
    assert!(!extend(0.3, None));
    assert!(extend(0.5, None));

    let mask = layer(&session, "a").mask.as_ref().unwrap();
    let MaskShape::Brush { strokes } = &mask.components[0].shape else {
        panic!("not a brush");
    };
    assert_eq!(strokes[0].strengths, [0.1, 0.5, 0.5, 0.5]);
    assert_eq!(strokes[0].points.len(), 4);
    assert!(strokes[0].sizes.is_empty());

    // A quick stroke has no visible steps.
    let stronger = PenFactors {
        size: None,
        strength: Some(1.0),
    };
    assert!(extend_brush_stroke(&mut session, a, 0, [0.9, 0.1], stronger).unwrap());
    let mask = layer(&session, "a").mask.as_ref().unwrap();
    let MaskShape::Brush { strokes } = &mask.components[0].shape else {
        panic!("not a brush");
    };
    let stroke = &strokes[0];
    assert_eq!(stroke.points.len(), stroke.strengths.len());
    let steps = stroke.strengths[3..].windows(2);
    assert!(steps.clone().count() >= 16);
    assert!(steps.map(|pair| pair[1] - pair[0]).all(|step| step < 0.032));
    assert_eq!(stroke.points.last(), Some(&[0.9, 0.1]));
}

#[test]
fn brush_strokes_go_to_the_chosen_component() {
    let mut session = session(&["a"]);
    let a = id(&session, "a");
    let brush = || MaskShape::Brush { strokes: vec![] };
    add_mask_component(&mut session, a, MaskCombine::Add, brush()).unwrap();
    add_mask_component(&mut session, a, MaskCombine::Subtract, brush()).unwrap();

    add_brush_stroke(&mut session, a, 1, stroke(vec![[0.1, 0.1]])).unwrap();
    // 8×4 pixels: 0.012 of the height is only 0.006 of the width.
    assert!(!extend_brush_stroke(&mut session, a, 1, [0.1, 0.112], PenFactors::default()).unwrap());
    assert!(extend_brush_stroke(&mut session, a, 1, [0.112, 0.1], PenFactors::default()).unwrap());

    let strokes_of = |session: &ImageSession, index: usize| {
        let mask = layer(session, "a").mask.as_ref().unwrap();
        match &mask.components[index].shape {
            MaskShape::Brush { strokes } => strokes.clone(),
            _ => panic!("not a brush"),
        }
    };
    assert!(strokes_of(&session, 0).is_empty());
    let painted = stroke(vec![[0.1, 0.1], [0.112, 0.1]]);
    assert_eq!(strokes_of(&session, 1), [painted]);
    clear_brush_strokes(&mut session, a, 1).unwrap();
    assert!(strokes_of(&session, 1).is_empty());

    let range = MaskShape::LuminanceRange {
        min: 0.0,
        max: 1.0,
        smoothness: 0.0,
    };
    add_mask_component(&mut session, a, MaskCombine::Add, range).unwrap();
    assert!(matches!(
        add_brush_stroke(&mut session, a, 2, stroke(vec![])),
        Err(ServiceError::NotABrush(2))
    ));
}

#[test]
fn a_painted_mask_limits_the_layer() {
    let mut session = session(&["a"]);
    let a = id(&session, "a");
    set_layer_adjustments(&mut session, a, Adjustments::with_exposure(-2.0)).unwrap();
    let shape = MaskShape::Brush {
        strokes: vec![stroke(vec![[0.0, 0.0], [0.0, 1.0]])],
    };
    add_mask_component(&mut session, a, MaskCombine::Add, shape).unwrap();
    let rendered = session.render_full(&Renderer::cpu()).unwrap().to_rgba8();
    assert!(rendered.get_pixel(0, 1)[0] < 100);
    assert_eq!(rendered.get_pixel(7, 1)[0], 100);
}

#[test]
fn deleting_a_masked_layer_is_undone_in_one_step() {
    let mut session = session_with_group();
    session.finish_step();
    let before = session.graph().clone();
    let b = id(&session, "b");
    remove_layer(&mut session, b).unwrap();
    session.finish_step();

    assert!(session.undo());
    assert_eq!(session.graph(), &before);
    assert!(session.redo());
    assert_eq!(outline(&session), "a G[c] d");
    assert!(!session.redo());
}

#[test]
fn a_drag_is_one_step_and_a_new_edit_drops_undone_ones() {
    let mut session = session(&[]);
    for ev in [0.1, 0.2, 0.3] {
        session.set_adjustments(Adjustments::with_exposure(ev));
    }
    session.finish_step();
    session.finish_step(); // nothing changed
    session.set_adjustments(Adjustments::with_exposure(1.0)); // not finished yet, still undone on its own

    assert!(session.can_undo());
    assert!(session.undo());
    assert_eq!(session.graph().base.light.exposure, 0.3);
    assert!(session.undo());
    assert_eq!(session.graph().base.light.exposure, 0.0);
    assert!(!session.undo());

    assert!(session.can_redo());
    session.set_adjustments(Adjustments::with_exposure(-1.0));
    assert!(!session.can_redo());
    assert!(!session.redo());
    assert_eq!(session.graph().base.light.exposure, -1.0);
}

#[test]
fn test_layers_combine_adjustments_independently() {
    let mut session = session(&["warm", "dark"]);
    let (a, b) = (id(&session, "warm"), id(&session, "dark"));
    session.set_adjustments(Adjustments::with_exposure(0.5));

    let mut warm = Adjustments {
        white_balance: WhiteBalance {
            temperature: 40.0,
            tint: 0.0,
        },
        ..Adjustments::default()
    };
    warm.color.vibrance = 20.0;
    set_layer_adjustments(&mut session, a, warm.clone()).unwrap();
    set_layer_adjustments(&mut session, b, Adjustments::with_exposure(-1.0)).unwrap();

    let adjustments = |id| match &session.graph().layer(id).unwrap().layer_type {
        LayerType::Adjustments(adjustments) => adjustments.clone(),
        LayerType::Group { .. } | LayerType::Effect(_) => panic!("not a group"),
    };
    assert_eq!(adjustments(a), warm);
    assert_eq!(adjustments(b), Adjustments::with_exposure(-1.0));
    assert_eq!(session.graph().base, Adjustments::with_exposure(0.5));
}

#[test]
fn test_crop_changes_the_size_and_can_be_undone() {
    let mut session = session(&[]);
    let mut geometry = Geometry::default();
    geometry.turn(true);
    geometry.size = [0.5, 0.5];
    session.set_geometry(geometry);
    session.finish_step();
    assert_eq!(session.size(), [2, 4]);
    assert_eq!(session.photo_size(), [8, 4]);
    let rendered = session.render_full(&Renderer::cpu()).unwrap();
    assert_eq!(rendered.dimensions(), (2, 4));

    // A crop must not reach beyond the photo.
    geometry.center = [1.0, 1.0];
    session.set_geometry(geometry);
    assert!(session.graph().geometry.size[0] < 0.1);

    session.undo();
    session.undo();
    assert_eq!(session.size(), [8, 4]);
}

#[test]
fn test_move_mask() {
    let mut session = session_with_group();
    let (a, b) = (id(&session, "a"), id(&session, "b"));
    let shape = |min| MaskShape::LuminanceRange {
        min,
        max: 1.0,
        smoothness: 0.1,
    };
    add_mask_component(&mut session, a, MaskCombine::Add, shape(0.2)).unwrap();
    set_mask_feather(&mut session, a, 0.7).unwrap();
    let mask = |session: &ImageSession, id| session.graph().layer(id).unwrap().mask.clone();
    let first = mask(&session, a);

    // Also into a group.
    assert!(!move_mask(&mut session, a, b).unwrap());
    assert_eq!(
        (mask(&session, a), mask(&session, b)),
        (None, first.clone())
    );

    add_mask_component(&mut session, a, MaskCombine::Add, shape(0.5)).unwrap();
    let second = mask(&session, a);
    assert!(move_mask(&mut session, b, a).unwrap());
    assert_eq!(
        (mask(&session, a), mask(&session, b)),
        (first.clone(), second.clone())
    );

    // A failure or the same layer changes nothing.
    assert!(move_mask(&mut session, a, LayerId::new()).is_err());
    assert!(move_mask(&mut session, LayerId::new(), b).is_err());
    move_mask(&mut session, a, a).unwrap();
    assert_eq!((mask(&session, a), mask(&session, b)), (first, second));
}

#[test]
fn test_settings_of_effects() {
    let mut session = session(&["a"]);
    let effect = lumenark_core::PluginEffect {
        plugin: "org.example.glow".into(),
        name: "Glow".into(),
        values: [("amount".to_string(), 1.0)].into(),
    };
    let glow = add_layer(&mut session, Layer::effect(effect.clone()));
    set_effect_value(&mut session, glow, "radius", Some(2.0)).unwrap();
    set_effect_value(&mut session, glow, "amount", None).unwrap();
    let values = [("radius".to_string(), 2.0)].into();
    let changed = LayerType::Effect(lumenark_core::PluginEffect { values, ..effect });
    assert_eq!(session.graph().layer(glow).unwrap().layer_type, changed);

    let other = id(&session, "a");
    assert!(set_effect_value(&mut session, other, "radius", None).is_err());
    assert!(set_layer_adjustments(&mut session, glow, Adjustments::default()).is_err());
}
