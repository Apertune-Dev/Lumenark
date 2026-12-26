//! Finds people in a photo, and turns parts of them into masks.

use std::sync::Arc;

use lumenark_core::{EditGraph, LensCorrection, MaskShape, PersonPart, Repair};
use lumenark_image::Photo;
use lumenark_people::{MASK_SIDE, People, Portrait};

use crate::develop::session::ImageSession;
use crate::error::ServiceError;

/// What the result of a search depends on.
#[derive(Clone, PartialEq)]
struct Look {
    lens: LensCorrection,
    repairs: Vec<Repair>,
    quarter_turns: u8,
}

impl Look {
    fn new(graph: &EditGraph) -> Self {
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
