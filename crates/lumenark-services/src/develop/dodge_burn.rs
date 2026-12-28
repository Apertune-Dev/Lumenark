//! Dodging and burning: painting light and shadows on normal layers (ADR-061).

use lumenark_core::{
    Adjustments, EditGraph, Layer, LayerId, LayerType, Mask, MaskCombine, MaskComponent, MaskShape,
};

/// Change of the exposure where the paint is strongest.
const STRENGTH: f32 = 1.5;

/// Noise must not decide which pixels belong to a range of brightness.
const EDGE_SMOOTHNESS: f32 = 0.5;

/// Whether painting makes the photo lighter or darker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LightChange {
    /// Lighter.
    #[default]
    Dodge,
    /// Darker.
    Burn,
}

impl LightChange {
    pub const ALL: [Self; 2] = [Self::Dodge, Self::Burn];

    pub fn name(self) -> &'static str {
        match self {
            Self::Dodge => "Dodge",
            Self::Burn => "Burn",
        }
    }

    pub fn other(self) -> Self {
        match self {
            Self::Dodge => Self::Burn,
            Self::Burn => Self::Dodge,
        }
    }
}

/// Which parts of the photo react to the paint, by their brightness before all edits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tones {
    #[default]
    All,
    Shadows,
    Midtones,
    Highlights,
}

impl Tones {
    pub const ALL: [Self; 4] = [Self::All, Self::Shadows, Self::Midtones, Self::Highlights];

    pub fn name(self) -> &'static str {
        match self {
            Self::All => "All tones",
            Self::Shadows => "Shadows",
            Self::Midtones => "Midtones",
            Self::Highlights => "Highlights",
        }
    }

    /// The ranges overlap, so that no tones are left out between them.
    fn range(self) -> Option<MaskShape> {
        let (min, max) = match self {
            Self::All => return None,
            Self::Shadows => (0.0, 0.25),
            Self::Midtones => (0.4, 0.6),
            Self::Highlights => (0.75, 1.0),
        };
        Some(MaskShape::LuminanceRange {
            min,
            max,
            smoothness: 0.25,
        })
    }
}

/// What the user paints. There is one layer for each combination.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DodgeBurn {
    pub change: LightChange,
    pub tones: Tones,
}

impl DodgeBurn {
    /// The name of the layer.
    pub fn name(self) -> &'static str {
        match (self.change, self.tones) {
            (LightChange::Dodge, Tones::All) => "Dodge",
            (LightChange::Dodge, Tones::Shadows) => "Dodge shadows",
            (LightChange::Dodge, Tones::Midtones) => "Dodge midtones",
            (LightChange::Dodge, Tones::Highlights) => "Dodge highlights",
            (LightChange::Burn, Tones::All) => "Burn",
            (LightChange::Burn, Tones::Shadows) => "Burn shadows",
            (LightChange::Burn, Tones::Midtones) => "Burn midtones",
            (LightChange::Burn, Tones::Highlights) => "Burn highlights",
        }
    }

    /// A new layer without paint. The first part of its mask is the brush.
    pub fn layer(self) -> Layer {
        let exposure = match self.change {
            LightChange::Dodge => STRENGTH,
            LightChange::Burn => -STRENGTH,
        };
        let mut layer = Layer::adjustments(self.name(), Adjustments::with_exposure(exposure));
        let mut mask = Mask::new(vec![MaskComponent {
            combine: MaskCombine::Add,
            shape: MaskShape::Brush {
                strokes: Vec::new(),
            },
        }]);
        if let Some(shape) = self.tones.range() {
            mask.components.push(MaskComponent {
                combine: MaskCombine::Intersect,
                shape,
            });
            mask.edge_smoothness = EDGE_SMOOTHNESS;
        }
        layer.mask = Some(mask);
        layer
    }

    /// What is painted on a layer. `None` for other layers, and if the user renamed it.
    pub fn of(layer: &Layer) -> Option<Self> {
        let components = &layer.mask.as_ref()?.components;
        let starts_with_brush = matches!(components.first()?.shape, MaskShape::Brush { .. });
        if !starts_with_brush || !matches!(layer.layer_type, LayerType::Adjustments(_)) {
            return None;
        }
        let mut all = LightChange::ALL
            .into_iter()
            .flat_map(|change| Tones::ALL.map(|tones| Self { change, tones }));
        all.find(|kind| kind.name() == layer.name)
    }

    /// The layer where this is painted, if there is one already. The top one, if there are several.
    pub fn find(self, graph: &EditGraph) -> Option<LayerId> {
        fn search(layers: &[Layer], wanted: DodgeBurn) -> Option<LayerId> {
            layers.iter().rev().find_map(|layer| {
                let is_wanted = DodgeBurn::of(layer) == Some(wanted);
                let inside = || search(layer.children(), wanted);
                is_wanted.then_some(layer.id).or_else(inside)
            })
        }
        search(&graph.layers, self)
    }
}

#[cfg(test)]
mod tests {
    use image::{Rgb, RgbImage};
    use lumenark_core::BrushStroke;
    use lumenark_image::{Preview, Renderer, View};

    use super::*;
    use crate::develop::layers::{add_brush_stroke, add_layer, group_layers, rename_layer};
    use crate::open_image;

    const DODGE: DodgeBurn = DodgeBurn {
        change: LightChange::Dodge,
        tones: Tones::All,
    };

    #[test]
    fn test_layers_are_found_again() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.png");
        RgbImage::new(8, 8).save(&path).unwrap();
        let mut session = open_image(None, &Renderer::cpu(), &path).unwrap();
        let mut ids = Vec::new();
        for change in LightChange::ALL {
            for tones in Tones::ALL {
                let kind = DodgeBurn { change, tones };
                assert_eq!(kind.find(session.graph()), None);
                let id = add_layer(&mut session, kind.layer());
                assert_eq!(kind.find(session.graph()), Some(id));
                assert_eq!(
                    DodgeBurn::of(session.graph().layer(id).unwrap()),
                    Some(kind)
                );
                ids.push(id);
            }
        }
        // Also inside of a group, but not with another name.
        group_layers(&mut session, &ids[..2], "Light").unwrap();
        assert_eq!(DODGE.find(session.graph()), Some(ids[0]));
        rename_layer(&mut session, ids[0], "Face").unwrap();
        assert_eq!(DODGE.find(session.graph()), None);
        // A normal layer with this name has nothing to paint on.
        add_layer(
            &mut session,
            Layer::adjustments("Dodge", Adjustments::default()),
        );
        assert_eq!(DODGE.find(session.graph()), None);
    }

    /// Paint over the whole photo, which has a dark, a medium, and a bright column.
    fn painted(kind: DodgeBurn, times: usize) -> [i32; 3] {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.png");
        let shades = [40_u8, 128, 225];
        let photo = RgbImage::from_fn(30, 10, |x, _| Rgb([shades[x as usize / 10]; 3]));
        photo.save(&path).unwrap();
        let mut session = open_image(None, &Renderer::cpu(), &path).unwrap();
        let id = add_layer(&mut session, kind.layer());
        for _ in 0..times {
            let stroke = BrushStroke {
                points: vec![[0.0, 0.5], [1.0, 0.5]],
                radius: 0.5,
                hardness: 1.0,
                strength: 0.2,
                erase: false,
                builds_up: true,
                sizes: Vec::new(),
                strengths: Vec::new(),
            };
            add_brush_stroke(&mut session, id, 0, stroke).unwrap();
        }
        let preview = session
            .render_job()
            .preview(&Renderer::cpu(), View::full([30, 10]));
        let Preview::Image(image) = preview.unwrap() else {
            panic!("rendered on the graphics card");
        };
        [5, 15, 25].map(|x| i32::from(image.get_pixel(x, 5)[0]))
    }

    #[test]
    fn test_paint_builds_up() {
        let burn = DodgeBurn {
            change: LightChange::Burn,
            ..DODGE
        };
        let [before, once, often] = [0, 1, 4].map(|times| painted(DODGE, times)[1]);
        assert!(
            before + 3 < once && once + 10 < often,
            "{before} {once} {often}"
        );
        let [once, often] = [1, 4].map(|times| painted(burn, times)[1]);
        assert!(
            before - 3 > once && once - 10 > often,
            "{before} {once} {often}"
        );
    }

    #[test]
    fn test_tones() {
        let before = painted(DODGE, 0);
        for (column, tones) in [
            (0, Tones::Shadows),
            (1, Tones::Midtones),
            (2, Tones::Highlights),
        ] {
            for change in LightChange::ALL {
                let after = painted(DodgeBurn { change, tones }, 4);
                let differences: Vec<i32> = (0..3).map(|i| (after[i] - before[i]).abs()).collect();
                for (i, difference) in differences.iter().enumerate() {
                    let is_changed = *difference > 5;
                    assert_eq!(
                        is_changed,
                        i == column,
                        "{tones:?} {change:?} {differences:?}"
                    );
                }
            }
        }
    }
}
