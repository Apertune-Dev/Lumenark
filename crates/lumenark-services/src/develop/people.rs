//! Finds people in a photo, and turns parts of them into masks.

use std::sync::Arc;

use lumenark_core::{
    Adjustments, EditGraph, Layer, LensCorrection, Light, Mask, MaskCombine, MaskComponent,
    MaskShape, MixerColor, PersonPart, Repair, SkinSmoothing,
};
use lumenark_image::Photo;
use lumenark_people::{MASK_SIDE, People, Portrait};

use crate::develop::session::ImageSession;
use crate::error::ServiceError;

/// Something that portraits often need. Each one adds layers that users can change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Retouch {
    SmoothSkin,
    BrightenEyes,
    WhitenTeeth,
    RemoveDarkCircles,
    /// Light and shadow that make the shape of a face clearer. Nothing moves (ADR-071).
    Contour,
}

/// A layer of a [`Retouch`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    SmoothSkin,
    BrightenEyes,
    WhitenTeeth,
    RemoveDarkCircles,
    ContourLight,
    ContourShadow,
}

impl Retouch {
    pub const ALL: [Self; 5] = [
        Self::SmoothSkin,
        Self::BrightenEyes,
        Self::WhitenTeeth,
        Self::RemoveDarkCircles,
        Self::Contour,
    ];

    /// The layers that it adds, from the bottom to the top.
    fn steps(self) -> &'static [Step] {
        match self {
            Self::SmoothSkin => &[Step::SmoothSkin],
            Self::BrightenEyes => &[Step::BrightenEyes],
            Self::WhitenTeeth => &[Step::WhitenTeeth],
            Self::RemoveDarkCircles => &[Step::RemoveDarkCircles],
            Self::Contour => &[Step::ContourShadow, Step::ContourLight],
        }
    }
}

impl Step {
    /// The name of the layer.
    fn name(self) -> &'static str {
        match self {
            Self::SmoothSkin => "Smooth skin",
            Self::BrightenEyes => "Brighten eyes",
            Self::WhitenTeeth => "Whiten teeth",
            Self::RemoveDarkCircles => "Dark circles",
            Self::ContourLight => "Light contour",
            Self::ContourShadow => "Shadow contour",
        }
    }

    fn parts(self) -> Vec<PersonPart> {
        match self {
            Self::SmoothSkin => vec![PersonPart::FaceSkin, PersonPart::BodySkin],
            Self::BrightenEyes => vec![PersonPart::Eyes],
            Self::WhitenTeeth => vec![PersonPart::Teeth],
            Self::RemoveDarkCircles => vec![PersonPart::UnderEyes],
            Self::ContourLight => vec![PersonPart::FaceHighlights],
            Self::ContourShadow => vec![PersonPart::FaceShadows],
        }
    }

    /// Whether bright skin in the photo changes less.
    fn leaves_bright_skin(self) -> bool {
        matches!(
            self,
            Self::RemoveDarkCircles | Self::ContourLight | Self::ContourShadow
        )
    }

    /// Restrained, because too much is seen at once. `face` is the size of a face in photo pixels.
    fn adjustments(self, face: f32) -> Adjustments {
        /// Of what becomes smooth, compared with the face.
        const UNEVENNESS: f32 = 0.02;

        let mut adjustments = Adjustments::default();
        let sizes = SkinSmoothing::SIZE_RANGE;
        let size = |part: f32| (part * face).round().clamp(*sizes.start(), *sizes.end());
        match self {
            Self::SmoothSkin => {
                adjustments.skin = SkinSmoothing {
                    amount: 35.0,
                    color: 35.0,
                    size: size(UNEVENNESS),
                    ..SkinSmoothing::default()
                };
            }
            Self::RemoveDarkCircles => {
                adjustments.light = Light {
                    exposure: 0.35,
                    shadows: 15.0,
                    ..Light::default()
                };
                // The circles are blue or brown, and as large as the area.
                adjustments.skin = SkinSmoothing {
                    amount: 40.0,
                    color: 60.0,
                    size: size(2.0 * UNEVENNESS),
                    ..SkinSmoothing::default()
                };
            }
            Self::ContourLight => adjustments.light.exposure = 0.3,
            Self::ContourShadow => {
                adjustments.light.exposure = -0.4;
                // Darker skin with the same color looks dull, and warm skin almost green.
                adjustments.color.saturation = 12.0;
            }
            Self::BrightenEyes => {
                adjustments.light = Light {
                    exposure: 0.35,
                    contrast: 10.0,
                    ..Light::default()
                };
            }
            Self::WhitenTeeth => {
                adjustments.light.exposure = 0.2;
                // Gums and lips are red.
                adjustments.mixer.get_mut(MixerColor::Yellow).saturation = -60.0;
                adjustments.mixer.get_mut(MixerColor::Orange).saturation = -35.0;
            }
        }
        adjustments
    }

    /// `shape` is the mask of its parts, and `face` the size of a face in photo pixels.
    fn layer(self, shape: MaskShape, face: f32) -> Layer {
        let mut layer = Layer::adjustments(self.name(), self.adjustments(face));
        let mut components = vec![MaskComponent {
            shape,
            combine: MaskCombine::Add,
        }];
        if self.leaves_bright_skin() {
            components.push(MaskComponent {
                shape: all_but_bright(),
                combine: MaskCombine::Intersect,
            });
        }
        layer.mask = Some(Mask::new(components));
        layer
    }
}

/// Changes bright skin less, and skin that is almost white not at all. The brighter it is, the more of
/// its color can be lost, first the red. It would become a gray or green spot when darker, and a white
/// one when lighter. The change is gradual, so that no edge is seen.
fn all_but_bright() -> MaskShape {
    MaskShape::LuminanceRange {
        min: 0.0,
        max: 0.65,
        smoothness: 0.25,
    }
}

/// What the result of a search depends on.
#[derive(Clone, PartialEq)]
pub(super) struct Look {
    lens: LensCorrection,
    repairs: Vec<Repair>,
    quarter_turns: u8,
}

impl Look {
    pub(super) fn new(graph: &EditGraph) -> Self {
        Self {
            lens: graph.lens.clone(),
            repairs: graph.repairs.clone(),
            quarter_turns: graph.geometry.quarter_turns,
        }
    }
}

/// Finds people, which can run on another thread.
pub struct PeopleSearch {
    photo: Arc<Photo>,
    look: Look,
}

impl PeopleSearch {
    pub(crate) fn new(photo: Arc<Photo>, graph: &EditGraph) -> Self {
        Self {
            photo,
            look: Look::new(graph),
        }
    }

    /// This is slow.
    pub fn run(self) -> Result<FoundPeople, ServiceError> {
        let Self { photo, look } = self;
        let image = photo.corrected(&look.lens, &look.repairs, MASK_SIDE)?;
        let people = People::find(&image, look.quarter_turns)?;
        Ok(FoundPeople { people, look })
    }
}

/// The people in a photo. Masks for them are ready quickly.
pub struct FoundPeople {
    people: People,
    look: Look,
}

impl FoundPeople {
    /// Select parts of the people whose faces are at `people`, or of everyone if it is empty.
    pub fn mask(
        &self,
        parts: Vec<PersonPart>,
        people: Vec<[f32; 2]>,
    ) -> Result<MaskShape, ServiceError> {
        let image = self.people.mask(&parts, &people);
        Ok(MaskShape::People {
            image: image.ok_or(ServiceError::NoPeople)?.into(),
            parts,
            people,
        })
    }

    /// Layers for everyone in a photo with this width, from the bottom to the top.
    pub fn retouch(&self, retouch: Retouch, width: u32) -> Result<Vec<Layer>, ServiceError> {
        let face = self.people.face_size().ok_or(ServiceError::NoFaces)?;
        let layers = retouch.steps().iter();
        layers
            .map(|step| self.step(*step, face * width as f32))
            .collect()
    }

    /// `face` is the size of a face in photo pixels.
    fn step(&self, step: Step, face: f32) -> Result<Layer, ServiceError> {
        let shape = self.mask(step.parts(), Vec::new())?;
        if let MaskShape::People { image, .. } = &shape
            && image.values().iter().all(|value| *value == 0)
        {
            return Err(ServiceError::NoPeople);
        }
        Ok(step.layer(shape, face))
    }

    /// One small picture for each face, from left to right.
    pub fn portraits(&self) -> Vec<Portrait> {
        self.people.portraits().collect()
    }

    /// Which of the [`portraits`](Self::portraits) are chosen by a mask.
    pub fn chosen(&self, people: &[[f32; 2]]) -> Vec<usize> {
        let numbers = people.iter().filter_map(|at| self.people.closest(*at));
        numbers.collect()
    }
}

impl ImageSession {
    /// Prepare to find the people in this photo.
    pub fn people_search(&self) -> PeopleSearch {
        PeopleSearch::new(Arc::clone(&self.photo), &self.graph)
    }

    /// Whether the result of a search still fits, after changing the lens correction or
    /// repairs.
    pub fn is_current(&self, found: &FoundPeople) -> bool {
        found.look == Look::new(&self.graph)
    }
}

#[cfg(test)]
mod tests {
    use lumenark_core::{ImageId, ManualLens, MaskImage};
    use lumenark_image::encode_srgb;

    use super::*;
    use crate::develop::validation::validate_adjustments;
    use crate::{Renderer, add_layer, open_image};

    #[test]
    fn test_retouching_fits_the_face_and_is_valid() {
        let steps = Retouch::ALL.into_iter().flat_map(Retouch::steps);
        for step in steps {
            for face in [20.0, 1000.0, 20_000.0] {
                let adjustments = step.adjustments(face);
                validate_adjustments(&adjustments).unwrap();
                assert_ne!(adjustments, Adjustments::default(), "{step:?}");
            }
        }
        let size = |face| Step::SmoothSkin.adjustments(face).skin.size;
        assert_eq!([size(1000.0), size(2000.0)], [20.0, 40.0]);
    }

    #[test]
    fn test_contouring_only_changes_light_and_saturation() {
        for (step, is_lighter) in [(Step::ContourLight, true), (Step::ContourShadow, false)] {
            let mut adjustments = step.adjustments(1000.0);
            assert_eq!(adjustments.light.exposure > 0.0, is_lighter);
            adjustments.light.exposure = 0.0;
            adjustments.color.saturation = 0.0;
            assert_eq!(adjustments, Adjustments::default());
        }
    }

    /// Skin with this color before and after, in encoded values up to 255.
    fn retouched(step: Step, color: [u8; 3]) -> [[f32; 3]; 2] {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("skin.png");
        let [red, green, blue] = color;
        image::RgbaImage::from_pixel(8, 8, image::Rgba([red, green, blue, 255]))
            .save(&path)
            .unwrap();
        let renderer = Renderer::cpu();
        let mut session = open_image(None, &renderer, &path).unwrap();
        let pixel = |session: &ImageSession| {
            let [red, green, blue, _] = session.render_full(&renderer).unwrap().get(4, 4);
            [red, green, blue].map(|value| encode_srgb(value) * 255.0)
        };
        let before = pixel(&session);
        let everywhere = MaskShape::People {
            image: Arc::new(MaskImage::new(1, 1, vec![255]).unwrap()),
            parts: step.parts(),
            people: Vec::new(),
        };
        add_layer(&mut session, step.layer(everywhere, 1000.0));
        [before, pixel(&session)]
    }

    /// How much its green changes.
    fn change(step: Step, color: [u8; 3]) -> f32 {
        let [before, after] = retouched(step, color);
        after[1] - before[1]
    }

    #[test]
    fn test_shadows_keep_the_color_of_bright_skin() {
        // The first two are from photos in which they became a green and an olive spot.
        for color in [[253, 189, 181], [244, 174, 123], [225, 180, 155]] {
            let [before, after] = retouched(Step::ContourShadow, color);
            let warmth = |[red, _, blue]: [f32; 3]| red - blue;
            let lost = warmth(before) - warmth(after);
            assert!(lost < 2.0, "{color:?} {before:?} {after:?}");
        }
    }

    #[test]
    fn test_bright_skin_changes_less() {
        let steps = [
            Step::RemoveDarkCircles,
            Step::ContourLight,
            Step::ContourShadow,
        ];
        for step in steps {
            let white = change(step, [252, 246, 240]);
            assert!(white.abs() < 1.5, "{step:?} {white}");
            for color in [[225, 180, 155], [170, 120, 100], [90, 60, 50]] {
                let usual = change(step, color);
                assert!(usual.abs() > 5.0, "{step:?} {color:?} {usual}");
            }
        }
        // Well-exposed light skin keeps most of the effect.
        let light = change(Step::ContourShadow, [225, 180, 155]);
        assert!(light < -10.0, "{light}");
        // From a photo in which it became a green spot, because its red is clipped.
        let clipped = change(Step::ContourShadow, [253, 189, 181]);
        assert!(clipped.abs() < 9.0, "{clipped}");
    }

    #[test]
    fn test_what_a_search_depends_on() {
        let mut graph = EditGraph::new(ImageId::new());
        let look = Look::new(&graph);
        graph.base.light.contrast = 20.0;
        assert!(look == Look::new(&graph));
        graph.lens.manual = ManualLens {
            distortion: 10.0,
            ..ManualLens::default()
        };
        assert!(look != Look::new(&graph));
    }
}
