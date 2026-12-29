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

/// Something that portraits often need. Each one is a layer that users can change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Retouch {
    SmoothSkin,
    BrightenEyes,
    WhitenTeeth,
}

impl Retouch {
    pub const ALL: [Self; 3] = [Self::SmoothSkin, Self::BrightenEyes, Self::WhitenTeeth];

    /// The name of the layer.
    pub fn name(self) -> &'static str {
        match self {
            Self::SmoothSkin => "Smooth skin",
            Self::BrightenEyes => "Brighten eyes",
            Self::WhitenTeeth => "Whiten teeth",
        }
    }

    fn parts(self) -> Vec<PersonPart> {
        match self {
            Self::SmoothSkin => vec![PersonPart::FaceSkin, PersonPart::BodySkin],
            Self::BrightenEyes => vec![PersonPart::Eyes],
            Self::WhitenTeeth => vec![PersonPart::Teeth],
        }
    }

    /// Restrained, because too much is seen at once. `face` is the size of a face in photo pixels.
    fn adjustments(self, face: f32) -> Adjustments {
        /// Of what becomes smooth, compared with the face.
        const UNEVENNESS: f32 = 0.02;

        let mut adjustments = Adjustments::default();
        match self {
            Self::SmoothSkin => {
                let sizes = SkinSmoothing::SIZE_RANGE;
                adjustments.skin = SkinSmoothing {
                    amount: 35.0,
                    color: 35.0,
                    size: (UNEVENNESS * face)
                        .round()
                        .clamp(*sizes.start(), *sizes.end()),
                    ..SkinSmoothing::default()
                };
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

    /// A layer for everyone in a photo with this width.
    pub fn retouch(&self, retouch: Retouch, width: u32) -> Result<Layer, ServiceError> {
        let face = self.people.face_size().ok_or(ServiceError::NoPeople)?;
        let shape = self.mask(retouch.parts(), Vec::new())?;
        if let MaskShape::People { image, .. } = &shape
            && image.values().iter().all(|value| *value == 0)
        {
            return Err(ServiceError::NoPeople);
        }
        let adjustments = retouch.adjustments(face * width as f32);
        let mut layer = Layer::adjustments(retouch.name(), adjustments);
        layer.mask = Some(Mask::new(vec![MaskComponent {
            shape,
            combine: MaskCombine::Add,
        }]));
        Ok(layer)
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
    use lumenark_core::{ImageId, ManualLens};

    use super::*;
    use crate::develop::validation::validate_adjustments;

    #[test]
    fn test_retouching_fits_the_face_and_is_valid() {
        for retouch in Retouch::ALL {
            for face in [20.0, 1000.0, 20_000.0] {
                let adjustments = retouch.adjustments(face);
                validate_adjustments(&adjustments).unwrap();
                assert_ne!(adjustments, Adjustments::default(), "{retouch:?}");
            }
        }
        let size = |face| Retouch::SmoothSkin.adjustments(face).skin.size;
        assert_eq!([size(1000.0), size(2000.0)], [20.0, 40.0]);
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
