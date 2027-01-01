//! Helps to find the best photo of a group of similar ones: which are sharper, above all on the faces of
//! people, and where somebody has closed eyes. These are only hints, and nothing is stored.
//!
//! People are only matched by their place, because photos of a group show nearly the same. Nobody is
//! recognized.

use std::collections::HashSet;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use lumenark_core::ImageRef;
use lumenark_image::{Sharpness, decode_reduced};
use lumenark_people::{FaceLook, are_eyes_closed, find_faces};
use tracing::warn;

use crate::import::photo_import::ImportProgress;
use crate::library::similar_photos::sharpest_by;

/// How many photos are decoded at the same time. The user looks at others meanwhile.
const MAX_WORKERS: usize = 2;
/// Faces that are this much smaller than the largest one belong to people in the background.
const LEAST_SHARE: f32 = 0.4;
/// Eyes are not judged in a face that is this much less sharp than in another photo, because blurred ones
/// often look closed.
const BLURRED: f32 = 0.6;
/// More people are a crowd, in which somebody always blinks.
const CROWD: usize = 25;

/// Why a photo of a group is marked as sharper than others.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SharpPart {
    Photo,
    /// The faces, whatever the background looks like.
    Faces,
}

/// What may help to decide about a photo of a group.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PhotoHint {
    /// What is clearly sharper than in another photo of the group. Several photos can be about as sharp.
    pub sharper: Option<SharpPart>,
    /// How many people seem to have closed eyes.
    pub closed_eyes: usize,
    /// Whether it is a good start to compare others with: the fewest closed eyes, and then the sharpest
    /// faces. Never for all photos of a group.
    pub is_best: bool,
    /// The people that count, from left to right.
    pub faces: Vec<FaceHint>,
}

/// A face in a photo of a group.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FaceHint {
    /// The same number for the same person in all photos of the group.
    pub person: usize,
    /// As fractions of the upright photo without edits.
    pub center: [f32; 2],
    /// As a fraction of its longer side.
    pub size: f32,
    pub has_closed_eyes: bool,
}

/// What was measured in a photo, to compare it with others.
#[derive(Debug, Clone, Default)]
pub(crate) struct Measured {
    pub is_raw: bool,
    /// Not for files that cannot be read, and for videos.
    is_known: bool,
    sharpness: Option<Sharpness>,
    /// Width and height as parts of the longer side.
    shape: [f32; 2],
    faces: Vec<MeasuredFace>,
}

#[derive(Debug, Clone)]
struct MeasuredFace {
    look: FaceLook,
    sharpness: Option<Sharpness>,
}

/// Compare the photos of a group in the library, in their order. The files are compared without their
/// edits. `None` if it was cancelled.
///
/// This decodes each photo, and looks for faces if `finds_faces`, so it takes long. Files that cannot be
/// read are not compared.
pub fn photo_hints(
    photos: &[ImageRef],
    finds_faces: bool,
    progress: &ImportProgress,
) -> Option<Vec<PhotoHint>> {
    let contents: HashSet<_> = photos.iter().map(|photo| &photo.file_hash).collect();
    if contents.len() < 2 {
        // Identical files are equally good.
        return Some(vec![PhotoHint::default(); photos.len()]);
    }
    let measured: Vec<_> = photos.iter().map(|_| OnceLock::new()).collect();
    let next = AtomicUsize::new(0);
    let work = || {
        while !progress.is_cancelled() {
            let index = next.fetch_add(1, Ordering::Relaxed);
            let Some(photo) = photos.get(index) else {
                break;
            };
            let result = if photo.format.is_video() {
                Measured::default()
            } else {
                Measured::new(&photo.path, photo.format.is_raw(), finds_faces)
            };
            // Nobody else has this number.
            let _ = measured[index].set(result);
        }
    };
    thread::scope(|scope| {
        for _ in 0..MAX_WORKERS.min(photos.len()) {
            scope.spawn(work);
        }
    });
    if progress.is_cancelled() {
        return None;
    }
    let measured = measured.into_iter();
    let measured = measured.map(|result| result.into_inner().unwrap_or_default());
    Some(compare(&measured.collect::<Vec<_>>()))
}

impl Measured {
    /// Decode a photo and measure it. Nothing is known about one that cannot be read.
    pub fn new(path: &Path, is_raw: bool, finds_faces: bool) -> Self {
        // Damaged files can make a decoder panic.
        let measured = catch_unwind(AssertUnwindSafe(|| {
            let image = decode_reduced(path)?.image;
            let (width, height) = image.dimensions();
            let size = [width, height].map(|side| side as f32);
            let longest = size[0].max(size[1]);
            let looks = if finds_faces {
                find_faces(&image).unwrap_or_else(|e| {
                    warn!(path = %path.display(), error = %e, "Failed to look for faces");
                    Vec::new()
                })
            } else {
                Vec::new()
            };
            let place = |look: &FaceLook| {
                let center = [0, 1].map(|axis| look.center[axis] * size[axis]);
                (center, look.size * longest)
            };
            let places: Vec<_> = looks.iter().map(place).collect();
            let sharpness = Sharpness::of_areas(&image, &places);
            let faces = looks.into_iter().zip(sharpness);
            Ok::<_, lumenark_image::ImageError>(Self {
                is_raw,
                is_known: true,
                sharpness: Sharpness::new(&image),
                shape: size.map(|side| side / longest),
                faces: faces
                    .map(|(look, sharpness)| MeasuredFace { look, sharpness })
                    .collect(),
            })
        }));
        match measured {
            Ok(Ok(measured)) => return measured,
            Ok(Err(e)) => warn!(path = %path.display(), error = %e, "A photo is not compared"),
            Err(_) => warn!(path = %path.display(), "The decoder failed, a photo is not compared"),
        }
        Self {
            is_raw,
            ..Self::default()
        }
    }

    /// Faces that are not in the background.
    fn important(&self) -> impl Iterator<Item = &MeasuredFace> {
        let sizes = self.faces.iter().map(|face| face.look.size);
        let largest = sizes.fold(0.0, f32::max);
        let is_important = move |face: &&MeasuredFace| face.look.size >= LEAST_SHARE * largest;
        self.faces.iter().filter(is_important)
    }

    /// Where a face is, in parts of the longer side.
    fn place(&self, face: &MeasuredFace) -> [f32; 2] {
        [0, 1].map(|axis| face.look.center[axis] * self.shape[axis])
    }
}

/// The face of each person in a photo, by the number of the person.
type People<'a> = Vec<Option<&'a MeasuredFace>>;

/// What may help to decide about each photo of a group.
pub(crate) fn compare(photos: &[Measured]) -> Vec<PhotoHint> {
    let people = match_people(photos);
    let count = people.first().map_or(0, Vec::len);
    let most_open: Vec<_> = (0..count)
        .map(|person| {
            let faces = people.iter().filter_map(|faces| faces[person]);
            let openness = faces.filter_map(|face| face.look.openness);
            openness.fold(0.0, f32::max)
        })
        .collect();
    let is_blurred = |index: usize, person: usize| {
        let sharpness = |index: usize| people[index][person]?.sharpness.as_ref();
        let Some(own) = sharpness(index) else {
            return false;
        };
        // Cameras sharpen their JPEG files.
        let others =
            (0..photos.len()).filter(|other| photos[*other].is_raw == photos[index].is_raw);
        let mut differences =
            others.filter_map(|other| sharpness(other).and_then(|other| other.compared_to(own)));
        differences.any(|difference| difference > BLURRED)
    };
    let is_crowd = (photos.iter()).any(|photo| photo.important().count() > CROWD);
    let mut hints: Vec<_> = people
        .iter()
        .enumerate()
        .map(|(index, faces)| {
            let faces = faces.iter().zip(&most_open).enumerate();
            let faces = faces.filter_map(|(person, (face, most))| {
                let look = (*face)?.look;
                let is_closed = |openness| !is_crowd && are_eyes_closed(openness, *most);
                Some(FaceHint {
                    person,
                    center: look.center,
                    size: look.size,
                    has_closed_eyes: look.openness.is_some_and(is_closed)
                        && !is_blurred(index, person),
                })
            });
            let faces: Vec<_> = faces.collect();
            PhotoHint {
                closed_eyes: faces.iter().filter(|face| face.has_closed_eyes).count(),
                faces,
                ..PhotoHint::default()
            }
        })
        .collect();

    let all: Vec<_> = (0..photos.len()).collect();
    for (hint, sharper) in hints.iter_mut().zip(find_sharper(photos, &people, &all)) {
        hint.sharper = sharper
            .filter(|(_, is_sharper)| *is_sharper)
            .map(|(part, _)| part);
    }
    // Half of the photos show them, so this is probably no mistake of the search.
    let is_usual: Vec<_> = (0..count)
        .map(|person| {
            let found = people.iter().filter(|faces| faces[person].is_some());
            2 * found.count() >= photos.len()
        })
        .collect();
    // Somebody who was not found can be blurred or behind somebody else.
    let problems = |index: &usize| {
        let faces = people[*index].iter().zip(&is_usual).enumerate();
        let unclear = faces.filter(|(person, (face, is_usual))| {
            face.is_none() && **is_usual || is_blurred(*index, *person)
        });
        hints[*index].closed_eyes + unclear.count()
    };
    let known = all.into_iter().filter(|index| photos[*index].is_known);
    let known: Vec<_> = known.collect();
    let least = known.iter().map(problems).min();
    let good: Vec<_> = (known.iter().copied())
        .filter(|index| Some(problems(index)) == least)
        .collect();
    // Only among these, because the sharpest photo of all can be one with closed eyes.
    let sharper = find_sharper(photos, &people, &good);
    let with = |wanted: Option<bool>| {
        let found = good.iter().zip(&sharper);
        let found =
            found.filter(|(_, sharper)| sharper.map(|(_, is_sharper)| is_sharper) == wanted);
        found.map(|(index, _)| *index).collect::<Vec<_>>()
    };
    // Nobody knows how sharp one is that cannot be compared, like the only one of its size.
    let mut best = with(Some(true));
    if best.is_empty() {
        best = with(None);
        // The less sharp ones can be left out already.
        if best.iter().any(|index| hints[*index].sharper.is_some()) {
            best.retain(|index| hints[*index].sharper.is_some());
        }
    }
    // Files that cannot be read are no start either.
    if best.len() < photos.len() {
        for index in best {
            hints[index].is_best = true;
        }
    }
    hints
}

/// What is clearly sharper (`true`) or less sharp in each of the chosen photos than in others of them. Faces count more than the
/// rest of the photo, which is only compared if the faces are about as sharp, or if there are none.
fn find_sharper(
    photos: &[Measured],
    people: &[People],
    chosen: &[usize],
) -> Vec<Option<(SharpPart, bool)>> {
    let by_faces = sharpest_by(chosen.len(), |a, b| {
        let [a, b] = [chosen[a], chosen[b]];
        // Cameras sharpen their JPEG files.
        let is_same_kind = photos[a].is_raw == photos[b].is_raw;
        is_same_kind
            .then(|| compare_faces(&people[a], &people[b]))
            .flatten()
    });
    let (part, found) = if by_faces.iter().any(Option::is_some) {
        (SharpPart::Faces, by_faces)
    } else {
        let by_photo = sharpest_by(chosen.len(), |a, b| {
            let [a, b] = [a, b].map(|index| &photos[chosen[index]]);
            let is_same_kind = a.is_raw == b.is_raw;
            let sharpness = a.sharpness.as_ref().filter(|_| is_same_kind)?;
            sharpness.compared_to(b.sharpness.as_ref()?)
        });
        (SharpPart::Photo, by_photo)
    };
    let found = found.into_iter();
    found
        .map(|is_sharper| is_sharper.map(|is_sharper| (part, is_sharper)))
        .collect()
}

/// How much sharper the faces of a photo are than those of another one. Large faces near the middle count
/// more. `None` if no face can be compared.
fn compare_faces(own: &People, others: &People) -> Option<f32> {
    let (mut sum, mut weights) = (0.0, 0.0);
    for (own, other) in own.iter().zip(others) {
        let (Some(own), Some(other)) = (own, other) else {
            continue;
        };
        let (Some(a), Some(b)) = (&own.sharpness, &other.sharpness) else {
            continue;
        };
        let Some(difference) = a.compared_to(b) else {
            continue;
        };
        let weight = [own, other].map(|face| {
            let [x, y] = face.look.center.map(|at| at - 0.5);
            face.look.size.powi(2) * (1.0 - x.hypot(y))
        });
        let weight = weight[0] + weight[1];
        sum += weight * difference;
        weights += weight;
    }
    (weights > 0.0).then_some(sum / weights)
}

/// Find the same people in all photos, by their place. The result has the same length for each photo.
fn match_people(photos: &[Measured]) -> Vec<People<'_>> {
    // The photo with the most people has nearly all of them.
    let count = |photo: &Measured| photo.important().count();
    let mut reference: Option<&Measured> = None;
    for photo in photos {
        if reference.is_none_or(|best| count(photo) > count(best)) {
            reference = Some(photo);
        }
    }
    let Some(reference) = reference else {
        return Vec::new();
    };
    let known: Vec<_> = reference.important().collect();
    let found = photos.iter().map(|photo| {
        let faces: Vec<_> = photo.faces.iter().collect();
        let matches = match_faces(
            &known
                .iter()
                .map(|face| (reference.place(face), face.look.size))
                .collect::<Vec<_>>(),
            &faces
                .iter()
                .map(|face| (photo.place(face), face.look.size))
                .collect::<Vec<_>>(),
        );
        let faces = matches
            .into_iter()
            .map(|index| index.map(|index| faces[index]));
        faces.collect()
    });
    found.collect()
}

/// For each known face, the same one among others. Each has its place and its size.
///
/// The camera can move between two photos, so that all faces are somewhere else. The movement that
/// explains the most faces is used, and the smallest one of several.
fn match_faces(known: &[([f32; 2], f32)], others: &[([f32; 2], f32)]) -> Vec<Option<usize>> {
    /// How far the camera can move, compared with the size of a face.
    const MOST_MOVED: f32 = 1.5;
    /// How far each person can move as well.
    const MOST_OWN: f32 = 0.5;
    const MOST_LARGER: f32 = 1.35;

    let distance = |a: [f32; 2], b: [f32; 2]| (a[0] - b[0]).hypot(a[1] - b[1]);
    let is_same_size = |a: f32, b: f32| a.max(b) <= MOST_LARGER * a.min(b);
    let with_movement = |moved: [f32; 2]| {
        let mut pairs = Vec::new();
        for (index, (place, size)) in known.iter().enumerate() {
            let expected = [0, 1].map(|axis| place[axis] + moved[axis]);
            for (other, (place, other_size)) in others.iter().enumerate() {
                let distance = distance(expected, *place);
                if distance < MOST_OWN * size && is_same_size(*size, *other_size) {
                    pairs.push((distance, index, other));
                }
            }
        }
        pairs.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut matches = vec![None; known.len()];
        for (_, index, other) in pairs {
            if matches[index].is_none() && !matches.contains(&Some(other)) {
                matches[index] = Some(other);
            }
        }
        matches
    };
    let count = |matches: &[Option<usize>]| matches.iter().flatten().count();
    let mut movements = vec![[0.0; 2]];
    for (place, size) in known {
        for (other, other_size) in others {
            if distance(*place, *other) < MOST_MOVED * size && is_same_size(*size, *other_size) {
                movements.push([0, 1].map(|axis| other[axis] - place[axis]));
            }
        }
    }
    movements.sort_by(|a, b| distance(*a, [0.0; 2]).total_cmp(&distance(*b, [0.0; 2])));
    let mut best = vec![None; known.len()];
    for moved in movements {
        let matches = with_movement(moved);
        if count(&matches) > count(&best) {
            best = matches;
        }
    }
    best
}

#[cfg(test)]
pub(crate) mod tests;
