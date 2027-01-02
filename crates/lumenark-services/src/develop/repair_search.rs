//! Repairs that the app places by itself: copied from another photo, on dust, on blemishes of
//! skin, on red eyes, or on single hairs around a head.
//!
//! Dust is on the sensor, so it is at the same place in many photos, however the camera was
//! held. What replaces it is chosen for each photo again. That takes a while, so all of it can
//! run on another thread. Only adding the result needs the session or the catalog.

use std::path::PathBuf;
use std::sync::Arc;

use lumenark_catalog::Catalog;
use lumenark_core::{ImageId, LensCorrection, Repair, RepairKind};
use lumenark_image::{Orientation, Photo, Renderer, decode_image, validate_lens_correction};
use lumenark_people::{Circle, MASK_SIDE, People};
use tracing::warn;

use crate::develop::history::read_edits;
use crate::develop::session::ImageSession;
use crate::error::ServiceError;

/// Repairs of a photo, ready to use in others.
#[derive(Debug, Clone, PartialEq)]
pub struct CopiedRepairs {
    /// With positions on the sensor.
    repairs: Vec<Repair>,
}

impl CopiedRepairs {
    /// `None` if there are none. Red eyes are left out, because they are at another place in every
    /// photo.
    pub fn from_session(session: &ImageSession) -> Option<Self> {
        let orientation = session.metadata.orientation();
        let size = session.photo_size();
        let to_sensor = |repair: &Repair| Repair {
            points: moved(repair, |point| orientation.to_sensor(point)),
            radius: repair.radius * width_ratio(orientation, size),
            ..repair.clone()
        };
        let repairs = session.graph.repairs.iter();
        let repairs = repairs.filter(|repair| repair.kind.has_source());
        let repairs: Vec<_> = repairs.map(to_sensor).collect();
        (!repairs.is_empty()).then_some(Self { repairs })
    }

    /// How many repairs there are.
    pub fn count(&self) -> usize {
        self.repairs.len()
    }

    /// The repairs for a photo, without a source.
    fn placed(&self, orientation: Orientation, size: [u32; 2]) -> Vec<Repair> {
        let range = Repair::RADIUS_RANGE;
        let radius = |repair: &Repair| repair.radius / width_ratio(orientation, size);
        let place = |repair: &Repair| Repair {
            points: moved(repair, |point| orientation.from_sensor(point)),
            radius: radius(repair).clamp(*range.start(), *range.end()),
            ..repair.clone()
        };
        self.repairs.iter().map(place).collect()
    }
}

/// The width of the upright photo as a part of the width of the sensor.
fn width_ratio(orientation: Orientation, [width, height]: [u32; 2]) -> f32 {
    if orientation.keeps_sides() {
        1.0
    } else {
        width as f32 / height as f32
    }
}

fn moved(repair: &Repair, change: impl Fn([f32; 2]) -> [f32; 2]) -> Vec<[f32; 2]> {
    repair.points.iter().map(|point| change(*point)).collect()
}

/// Repairs for a photo that are not part of its edits yet.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FoundRepairs {
    repairs: Vec<Repair>,
    /// How many are left out, because nothing in the photo could replace their area.
    pub without_source: usize,
}

impl FoundRepairs {
    fn new(photo: &Photo, wanted: &[Repair], existing: &[Repair]) -> Self {
        let wanted = without_known(wanted.to_vec(), existing);
        let repairs = photo.find_sources(&wanted, existing);
        Self {
            without_source: wanted.len() - repairs.len(),
            repairs,
        }
    }
}

/// Leave out what is repaired already, so that copying twice changes nothing.
fn without_known(mut new: Vec<Repair>, existing: &[Repair]) -> Vec<Repair> {
    let is_same = |a: &Repair, b: &Repair| {
        let near = (a.radius.min(b.radius) / 2.0).max(1e-4);
        let ends = |repair: &Repair| {
            [
                repair.points.first().copied(),
                repair.points.last().copied(),
            ]
        };
        let pairs = ends(a).into_iter().zip(ends(b));
        pairs.into_iter().all(|pair| match pair {
            (Some(a), Some(b)) => (a[0] - b[0]).hypot(a[1] - b[1]) < near,
            _ => false,
        })
    };
    new.retain(|repair| !existing.iter().any(|other| is_same(repair, other)));
    new
}

/// What to repair in the open photo.
enum Wanted {
    Copied(Vec<Repair>),
    /// With this sensitivity, from 0 to 1.
    Dust(f32),
    /// The same, and how the photo is turned.
    Blemishes(f32, u8),
    /// How the photo is turned.
    RedEyes(u8),
    /// With this sensitivity, from 0 to 1, and how the photo is turned.
    StrayHairs(f32, u8),
}

/// Finds repairs for the open photo, which can run on another thread.
pub struct RepairSearch {
    photo: Arc<Photo>,
    existing: Vec<Repair>,
    wanted: Wanted,
    lens: LensCorrection,
}

impl RepairSearch {
    /// This is slow.
    pub fn run(self) -> Result<FoundRepairs, ServiceError> {
        // Dust is found in sensor space, but an invalid current correction must still be shown
        // instead of silently substituting a neutral lens for this related operation.
        validate_lens_correction(&self.lens, self.photo.size())?;
        Ok(match self.wanted {
            Wanted::Copied(repairs) => FoundRepairs::new(&self.photo, &repairs, &self.existing),
            Wanted::Dust(sensitivity) => FoundRepairs {
                repairs: self.photo.find_dust(&self.existing, sensitivity)?,
                without_source: 0,
            },
            Wanted::Blemishes(sensitivity, quarter_turns) => {
                let wanted = self.blemishes(sensitivity, quarter_turns)?;
                FoundRepairs::new(&self.photo, &wanted, &self.existing)
            }
            Wanted::RedEyes(quarter_turns) => {
                let wanted = self.red_eyes(quarter_turns)?;
                FoundRepairs::new(&self.photo, &wanted, &self.existing)
            }
            Wanted::StrayHairs(sensitivity, quarter_turns) => {
                let wanted = self.stray_hairs(sensitivity, quarter_turns)?;
                FoundRepairs::new(&self.photo, &wanted, &self.existing)
            }
        })
    }

    /// The people in the photo.
    fn people(&self, turns: u8) -> Result<People, ServiceError> {
        let image = self
            .photo
            .corrected(&self.lens, &self.existing, MASK_SIDE)?;
        let people = People::find(&image, turns)?;
        if people.is_empty() {
            return Err(ServiceError::NoFaces);
        }
        Ok(people)
    }

    /// Repairs for the spots on all faces, without a source.
    fn blemishes(&self, sensitivity: f32, turns: u8) -> Result<Vec<Repair>, ServiceError> {
        let people = self.people(turns)?;
        let side = people.blemish_side();
        let image = self.photo.corrected(&self.lens, &self.existing, side)?;
        self.repairs(RepairKind::Heal, people.blemishes(&image, sensitivity))
    }

    fn red_eyes(&self, turns: u8) -> Result<Vec<Repair>, ServiceError> {
        let people = self.people(turns)?;
        // Eyes of groups are small.
        let side = people.blemish_side();
        let image = self.photo.corrected(&self.lens, &self.existing, side)?;
        self.repairs(RepairKind::RedEye, people.red_eyes(&image))
    }

    fn stray_hairs(&self, sensitivity: f32, turns: u8) -> Result<Vec<Repair>, ServiceError> {
        let people = self.people(turns)?;
        let side = people.hair_side();
        let image = self.photo.corrected(&self.lens, &self.existing, side)?;
        let hairs = people.stray_hairs(&image, sensitivity)?;
        let repairs = hairs
            .into_iter()
            .map(|hair| self.repair(RepairKind::Heal, &hair.points, hair.radius));
        repairs.collect()
    }

    fn repairs(&self, kind: RepairKind, places: Vec<Circle>) -> Result<Vec<Repair>, ServiceError> {
        let repairs = places
            .into_iter()
            .map(|place| self.repair(kind, &[place.center], place.radius));
        repairs.collect()
    }

    fn repair(
        &self,
        kind: RepairKind,
        points: &[[f32; 2]],
        radius: f32,
    ) -> Result<Repair, ServiceError> {
        let range = Repair::RADIUS_RANGE;
        let points = points
            .iter()
            .map(|point| self.photo.original_position(*point, &self.lens));
        Ok(Repair {
            kind,
            points: points.collect::<Result<_, _>>()?,
            radius: radius.clamp(*range.start(), *range.end()),
            softness: Repair::DEFAULT_SOFTNESS,
            offset: [0.0, 0.0],
        })
    }
}

impl ImageSession {
    /// Prepare to use the repairs of another photo.
    pub fn copied_repair_search(&self, copied: &CopiedRepairs) -> RepairSearch {
        let orientation = self.metadata.orientation();
        self.repair_search(Wanted::Copied(
            copied.placed(orientation, self.photo_size()),
        ))
    }

    /// Prepare to find dust. A higher sensitivity, from 0 to 1, also finds weaker spots.
    pub fn dust_search(&self, sensitivity: f32) -> RepairSearch {
        self.repair_search(Wanted::Dust(sensitivity))
    }

    /// Prepare to find spots on the skin of faces. A higher sensitivity, from 0 to 1, also finds
    /// weaker ones.
    pub fn blemish_search(&self, sensitivity: f32) -> RepairSearch {
        let turns = self.graph.geometry.quarter_turns;
        self.repair_search(Wanted::Blemishes(sensitivity, turns))
    }

    /// Prepare to find eyes that are red from a flash.
    pub fn red_eye_search(&self) -> RepairSearch {
        self.repair_search(Wanted::RedEyes(self.graph.geometry.quarter_turns))
    }

    /// Prepare to find single hairs that stick out from the hair. A higher sensitivity, from 0 to 1,
    /// also finds weaker ones.
    pub fn stray_hair_search(&self, sensitivity: f32) -> RepairSearch {
        let turns = self.graph.geometry.quarter_turns;
        self.repair_search(Wanted::StrayHairs(sensitivity, turns))
    }

    fn repair_search(&self, wanted: Wanted) -> RepairSearch {
        RepairSearch {
            photo: Arc::clone(&self.photo),
            existing: self.graph.repairs.clone(),
            wanted,
            lens: self.graph.lens.clone(),
        }
    }
}

/// Add the result of a search. Returns how many repairs are new.
pub fn add_found_repairs(session: &mut ImageSession, found: FoundRepairs) -> usize {
    // The user can have repaired the same meanwhile.
    let new = without_known(found.repairs, &session.graph.repairs);
    let count = new.len();
    session.graph.repairs.extend(new);
    count
}

/// Finds the copied repairs for photos that are not open.
pub struct RepairCopyJob {
    copied: CopiedRepairs,
    photos: Vec<(ImageId, PathBuf, Vec<Repair>)>,
}

/// The repairs for one photo.
pub struct RepairCopy {
    pub id: ImageId,
    pub found: FoundRepairs,
}

#[derive(Default)]
pub struct RepairCopyReport {
    pub copies: Vec<RepairCopy>,
    /// How many photos could not be read or changed.
    pub failed: usize,
}

impl RepairCopyJob {
    /// Read what is known about the photos.
    pub fn new(
        catalog: &Catalog,
        copied: CopiedRepairs,
        ids: &[ImageId],
    ) -> Result<Self, ServiceError> {
        let photo = |id: &ImageId| {
            let (image, graph) = catalog.get_image(*id)?;
            Ok((*id, image.path, graph.repairs))
        };
        Ok(Self {
            copied,
            photos: ids.iter().map(photo).collect::<Result<_, ServiceError>>()?,
        })
    }

    /// Read every photo and find what fits. This is slow.
    pub fn run(self) -> RepairCopyReport {
        let renderer = Renderer::cpu();
        let mut report = RepairCopyReport::default();
        for (id, path, existing) in self.photos {
            match decode_image(&path) {
                Ok(decoded) => {
                    let orientation = decoded.metadata.orientation();
                    let photo = renderer.prepare(decoded.image, decoded.look);
                    let wanted = self.copied.placed(orientation, photo.size());
                    let found = FoundRepairs::new(&photo, &wanted, &existing);
                    report.copies.push(RepairCopy { id, found });
                }
                Err(e) => {
                    warn!(error = %e, path = %path.display(), "Cannot copy repairs to photo");
                    report.failed += 1;
                }
            }
        }
        report
    }
}

/// Save repairs for a photo that is not open, as a step of its history. Returns how many are
/// new.
pub fn finish_repair_copy(catalog: &Catalog, copy: RepairCopy) -> Result<usize, ServiceError> {
    let (_, mut graph, mut history) = read_edits(catalog, copy.id)?;
    let new = without_known(copy.found.repairs, &graph.repairs);
    let count = new.len();
    if count == 0 {
        return Ok(0);
    }
    graph.repairs.extend(new);
    history.finish_step(&graph);
    history.save(catalog, copy.id, &graph)?;
    Ok(count)
}
