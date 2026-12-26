//! Finds faces, and where the eyes and the mouth are.

use crate::PeopleError;
use crate::crop::{Crop, Picture};
use crate::models::{FACES, LANDMARKS};

pub const PORTRAIT_SIDE: usize = 64;
/// Pixels that the networks expect in both directions.
const FACES_SIDE: usize = 192;
const LANDMARKS_SIDE: usize = 256;
/// The first network looks at this many places in both directions.
const PLACES: usize = 48;

/// A face with 478 points. Positions and sizes are in pixels of the picture.
pub struct Face {
    pub points: Vec<[f32; 2]>,
    pub center: [f32; 2],
    /// Longer side of a box around the points.
    pub size: f32,
    /// How far the head is tilted clockwise, in radians.
    pub angle: f32,
    /// Red, green, and blue of [`PORTRAIT_SIDE`] rows.
    pub portrait: Vec<u8>,
}

/// A rough guess where a face is.
#[derive(Debug, Clone, Copy)]
struct Guess {
    score: f32,
    center: [f32; 2],
    size: f32,
    angle: f32,
}

impl Guess {
    /// Whether both are the same face.
    fn matches(&self, other: &Self) -> bool {
        let [x, y] = [0, 1].map(|axis| self.center[axis] - other.center[axis]);
        x.hypot(y) < 0.5 * self.size.max(other.size)
    }
}

/// All faces from left to right, if the photo has to be turned like this to be upright.
pub fn find(picture: &Picture, quarter_turns: u8) -> Result<Vec<Face>, PeopleError> {
    /// More than that is a crowd, where nobody chooses single people.
    const MOST: usize = 40;
    /// Sides of the smaller areas that are searched, as parts of the photo.
    const PARTS: [f32; 2] = [0.5, 0.25];

    let whole = picture.whole(quarter_turns);
    let mut crops = vec![whole];
    for part in PARTS {
        crops.extend(tiles(picture, whole, whole.side * part));
    }
    let found = run_all(&crops, |crop| guess(picture, *crop))?;
    let mut guesses: Vec<Guess> = Vec::new();
    let mut found: Vec<_> = found.into_iter().flatten().collect();
    found.sort_by(|a, b| b.score.total_cmp(&a.score));
    for guess in found {
        if guesses.len() < MOST && !guesses.iter().any(|known| known.matches(&guess)) {
            guesses.push(guess);
        }
    }
    let faces = run_all(&guesses, |guess| look_closely(picture, guess))?;
    let mut faces: Vec<_> = faces.into_iter().flatten().collect();
    faces.sort_by(|a, b| a.center[0].total_cmp(&b.center[0]));
    Ok(faces)
}

/// Overlapping parts of the photo, for faces that are too small when all of it is reduced.
fn tiles(picture: &Picture, whole: Crop, side: f32) -> Vec<Crop> {
    let centers = |length: usize| -> Vec<f32> {
        let length = length as f32;
        let free = (length - side).max(0.0);
        let steps = (free / (side * 0.6)).ceil();
        let place = |step: usize| {
            if steps == 0.0 {
                length / 2.0
            } else {
                side / 2.0 + free * step as f32 / steps
            }
        };
        (0..=steps as usize).map(place).collect()
    };
    let columns = centers(picture.width);
    let rows = centers(picture.height).into_iter();
    let centers = rows.flat_map(|y| columns.iter().map(move |x| [*x, y]));
    centers
        .map(|center| Crop {
            center,
            side,
            ..whole
        })
        .collect()
}

/// Do something with several values at the same time.
pub fn run_all<T: Sync, R: Send>(
    values: &[T],
    run: impl Fn(&T) -> Result<R, PeopleError> + Sync,
) -> Result<Vec<R>, PeopleError> {
    let threads = std::thread::available_parallelism().map_or(1, |count| count.get().min(8));
    let mut results = Vec::with_capacity(values.len());
    for values in values.chunks(threads) {
        let run = &run;
        let finished: Vec<_> = std::thread::scope(|scope| {
            let started: Vec<_> = values
                .iter()
                .map(|value| scope.spawn(move || run(value)))
                .collect();
            started.into_iter().map(|thread| thread.join()).collect()
        });
        for result in finished {
            let failed = |_| PeopleError::Model("a calculation stopped unexpectedly".into());
            results.push(result.map_err(failed)??);
        }
    }
    Ok(results)
}

fn guess(picture: &Picture, crop: Crop) -> Result<Vec<Guess>, PeopleError> {
    /// Logarithm of the odds. It is low, because the next network checks the guesses.
    const LEAST: f32 = 0.0;
    /// Center, size, and six points, the first two of which are the eyes.
    const VALUES: usize = 16;

    let mut results = FACES.run(&crop.cut(picture, FACES_SIDE))?;
    results.sort_by_key(Vec::len);
    let [scores, boxes] = results.as_slice() else {
        return Err(unexpected());
    };
    if scores.len() != PLACES * PLACES || boxes.len() != scores.len() * VALUES {
        return Err(unexpected());
    }
    let found = scores.iter().zip(boxes.as_chunks::<VALUES>().0).enumerate();
    let found = found.filter(|(_, (score, _))| **score > LEAST);
    let guesses = found.map(|(index, (score, values))| {
        let place = [index % PLACES, index / PLACES];
        let point = |first: usize| {
            let part = |axis: usize| {
                (place[axis] as f32 + 0.5) / PLACES as f32
                    + values[first + axis] / FACES_SIDE as f32
            };
            crop.to_photo([part(0), part(1)])
        };
        let size = values[2].max(values[3]) / FACES_SIDE as f32 * crop.side;
        Guess {
            score: *score,
            center: point(0),
            size,
            angle: direction(point(4), point(6)),
        }
    });
    Ok(guesses.collect())
}

fn unexpected() -> PeopleError {
    PeopleError::Model("unexpected results".into())
}

fn direction(from: [f32; 2], to: [f32; 2]) -> f32 {
    (to[1] - from[1]).atan2(to[0] - from[0])
}

/// Find the points of a face. `None` if this is no face.
fn look_closely(picture: &Picture, guess: &Guess) -> Result<Option<Face>, PeopleError> {
    /// Space around the face that the network expects.
    const SPACE: f32 = 1.5;
    /// Outer corners of the eyes.
    const CORNERS: [usize; 2] = [33, 263];
    const POINTS: usize = 478;

    let mut crop = Crop {
        center: guess.center,
        side: guess.size * SPACE,
        angle: guess.angle,
    };
    let mut points = Vec::new();
    // The second time, the face is exactly in the middle.
    for _ in 0..2 {
        let results = LANDMARKS.run(&crop.cut(picture, LANDMARKS_SIDE))?;
        let [places, presence, ..] = results.as_slice() else {
            return Err(unexpected());
        };
        if places.len() != POINTS * 3 || presence.len() != 1 {
            return Err(unexpected());
        }
        if presence[0] < 0.0 {
            return Ok(None);
        }
        let places = places.as_chunks::<3>().0.iter();
        points = places
            .map(|place| crop.to_photo([place[0], place[1]].map(|v| v / LANDMARKS_SIDE as f32)))
            .collect();
        let angle = direction(points[CORNERS[0]], points[CORNERS[1]]);
        let tilted = Crop { angle, ..crop };
        let places: Vec<_> = points.iter().map(|point| tilted.to_crop(*point)).collect();
        let limit = |axis: usize, start: f32, choose: fn(f32, f32) -> f32| {
            places.iter().map(|place| place[axis]).fold(start, choose)
        };
        let from = [0, 1].map(|axis| limit(axis, f32::MAX, f32::min));
        let to = [0, 1].map(|axis| limit(axis, f32::MIN, f32::max));
        let size = (to[0] - from[0]).max(to[1] - from[1]) * crop.side;
        if !size.is_finite() || size < 1.0 {
            return Ok(None);
        }
        crop = Crop {
            center: tilted.to_photo([0, 1].map(|axis| (from[axis] + to[axis]) / 2.0)),
            side: size * SPACE,
            angle,
        };
    }
    let portrait = crop.cut(picture, PORTRAIT_SIDE);
    let portrait = portrait.values.as_flattened().iter();
    Ok(Some(Face {
        points,
        center: crop.center,
        size: crop.side / SPACE,
        angle: crop.angle,
        portrait: portrait
            .map(|value| (value * 255.0).round() as u8)
            .collect(),
    }))
}
