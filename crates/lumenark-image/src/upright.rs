//! Finds the angle and perspective that make the lines of a photo vertical or horizontal.

use lumenark_core::{Geometry, Guide, Perspective, Upright};

use crate::brightness::Brightness;
use crate::linear_image::LinearImage;
use crate::lines;

/// Pictures are searched at about this size.
pub const SIDE: u32 = 1200;
/// Lines that are considered, the longest ones.
const MOST: usize = 60;
/// How much a line may be off that belongs to a solution: the sine of about 0.7 degrees.
const TOLERANCE: f64 = 0.012;

/// A line in the photo and how long it is, as a part of the longer side.
#[derive(Debug, Clone, Copy)]
struct Candidate {
    guide: Guide,
    length: f64,
}

/// Lines that a solution makes straight.
struct Solution {
    geometry: Geometry,
    guides: Vec<Guide>,
}

/// Straighten a photo by its lines. `image` is the whole photo in a small size, and `size` its
/// real one. Turns, flips, and the crop of `geometry` stay. `None` if there are not enough lines.
pub fn find(
    image: &LinearImage,
    geometry: &Geometry,
    upright: Upright,
    size: [u32; 2],
) -> Option<Geometry> {
    let start = Geometry {
        angle: 0.0,
        perspective: Perspective::default(),
        ..*geometry
    };
    let (vertical, horizontal) = candidates(image, &start, size);
    let search = |candidates: &[Candidate], fixed: &[Guide], upright| {
        solve(&start, candidates, fixed, upright, size)
    };
    let from_vertical = search(&vertical, &[], Upright::Vertical);
    let result = match upright {
        Upright::Vertical => from_vertical?.geometry,
        Upright::Horizontal => search(&horizontal, &[], Upright::Horizontal)?.geometry,
        Upright::Level => {
            // Converging lines also tell how the camera was rolled.
            let level = from_vertical.or_else(|| search(&horizontal, &[], Upright::Level))?;
            Geometry {
                perspective: geometry.perspective,
                ..level.geometry
            }
        }
        Upright::Full => match from_vertical {
            Some(solution) => {
                search(&horizontal, &solution.guides, Upright::Full)
                    .unwrap_or(solution)
                    .geometry
            }
            None => search(&horizontal, &[], Upright::Horizontal)?.geometry,
        },
    };
    Some(result)
}

/// Lines that could be vertical and horizontal in reality.
fn candidates(
    image: &LinearImage,
    start: &Geometry,
    size: [u32; 2],
) -> (Vec<Candidate>, Vec<Candidate>) {
    /// The shortest line, as a part of the longer side.
    const SHORTEST: f32 = 0.04;
    /// How much a line may be off: the sines of 20 and 35 degrees.
    const STEEPEST: [f64; 2] = [0.34, 0.57];

    let (width, height) = (image.width() as f32, image.height() as f32);
    let longest = width.max(height);
    let picture = Brightness::new(image).smoothed().smoothed();
    let lines = lines::find(&picture, SHORTEST * longest);
    let of_kind = |is_vertical: bool| -> Vec<Candidate> {
        let candidates = lines.iter().map(|line| Candidate {
            guide: Guide {
                ends: line.ends.map(|[x, y]| [x / width, y / height]),
                is_vertical,
            },
            length: f64::from(line.length() / longest),
        });
        let limit = STEEPEST[usize::from(!is_vertical)];
        candidates
            .filter(|line| start.slope_of(&line.guide, size).abs() < limit)
            .take(MOST)
            .collect()
    };
    (of_kind(true), of_kind(false))
}

/// Try the solutions of all pairs of lines, and improve the one that fits most lines. `fixed`
/// must stay straight as well.
fn solve(
    start: &Geometry,
    candidates: &[Candidate],
    fixed: &[Guide],
    upright: Upright,
    size: [u32; 2],
) -> Option<Solution> {
    /// How many lines are needed, and how long they must be together.
    const FEWEST: usize = 4;
    const LENGTH: f64 = 0.5;
    /// The part of all lines, by their length, that must fit. Otherwise it is by chance.
    const SHARE: f64 = 0.35;
    /// Lines of which all pairs are tried, the longest ones.
    const TRIED: usize = 30;
    /// What the largest correction has to be better than none.
    const PENALTY: f64 = 0.3;

    let fits = |geometry: &Geometry, line: &Candidate| {
        geometry.slope_of(&line.guide, size).abs() < TOLERANCE
    };
    let length_of = |geometry: &Geometry| -> f64 {
        let fitting = candidates.iter().filter(|line| fits(geometry, line));
        fitting.map(|line| line.length).sum()
    };
    let score = |geometry: &Geometry| {
        let Perspective {
            vertical,
            horizontal,
        } = geometry.perspective;
        let strength = f64::from(vertical.hypot(horizontal)) / 100.0;
        length_of(geometry) * (1.0 - PENALTY * strength)
    };

    // Two of the fixed ones are enough to try, those that are the furthest apart.
    let few_fixed = furthest(fixed);
    let mut best = *start;
    let mut best_score = if fixed.is_empty() { score(start) } else { 0.0 };
    let tried = &candidates[..candidates.len().min(TRIED)];
    for (index, first) in tried.iter().enumerate() {
        for second in &tried[index + 1..] {
            let guides = [&few_fixed[..], &[first.guide, second.guide]].concat();
            let Some(geometry) = start.aligned(&guides, upright, size) else {
                continue;
            };
            let score = score(&geometry);
            if score > best_score {
                (best, best_score) = (geometry, score);
            }
        }
    }

    // Choose the lines again after each improvement.
    let mut guides = Vec::new();
    for _ in 0..3 {
        let fitting = candidates.iter().filter(|line| fits(&best, line));
        guides = fitting.map(|line| line.guide).collect();
        guides.extend(fixed);
        best = start.aligned(&guides, upright, size)?;
    }
    let total: f64 = candidates.iter().map(|line| line.length).sum();
    let length = length_of(&best);
    let is_reliable =
        guides.len() >= FEWEST + fixed.len() && length >= LENGTH && length >= SHARE * total;
    is_reliable.then_some(Solution {
        geometry: best,
        guides,
    })
}

/// The two guides whose middles are the furthest apart.
fn furthest(guides: &[Guide]) -> Vec<Guide> {
    let middle = |guide: &Guide| [0, 1].map(|axis| guide.ends[0][axis] + guide.ends[1][axis]);
    let distance = |a: &Guide, b: &Guide| {
        let (a, b) = (middle(a), middle(b));
        (a[0] - b[0]).hypot(a[1] - b[1])
    };
    let pairs = guides
        .iter()
        .enumerate()
        .flat_map(|(index, a)| guides[index + 1..].iter().map(move |b| (a, b)));
    pairs
        .max_by(|(a, b), (c, d)| distance(a, b).total_cmp(&distance(c, d)))
        .map_or_else(|| guides.to_vec(), |(a, b)| vec![*a, *b])
}

#[cfg(test)]
mod tests {
    use image::{Rgba, RgbaImage};

    use super::*;

    const SIZE: [u32; 2] = [600, 400];

    /// A house with windows, seen by a camera that was not level.
    fn house(needed: &Geometry) -> LinearImage {
        const PARTS: u32 = 3;

        let size = SIZE.map(|side| side as f32);
        let frame = needed.frame(SIZE);
        let large = RgbaImage::from_fn(SIZE[0] * PARTS, SIZE[1] * PARTS, |x, y| {
            let part = |at: u32| (at as f32 + 0.5) / PARTS as f32;
            let [x, y] = frame.from_photo([part(x), part(y)]);
            let is_house = (0.2..0.8).contains(&(x / size[0])) && y / size[1] > 0.2;
            let is_window = is_house && x.rem_euclid(80.0) < 40.0 && y.rem_euclid(80.0) < 50.0;
            let value = match (is_house, is_window) {
                (_, true) => 50,
                (true, _) => 150,
                _ => 210,
            };
            Rgba([value, value, value, 255])
        });
        LinearImage::from(large).reduced_to(SIZE[0], SIZE[1])
    }

    #[test]
    fn test_finds_how_the_camera_was_held() {
        for (angle, vertical, horizontal) in [
            (0.0, 0.0, 0.0),
            (2.0, 40.0, 0.0),
            (-4.0, -30.0, 0.0),
            (1.0, 45.0, 30.0),
        ] {
            let needed = Geometry {
                angle,
                perspective: Perspective {
                    vertical,
                    horizontal,
                },
                ..Geometry::default()
            };
            let image = house(&needed);
            let start = Geometry::default();
            let find = |upright| find(&image, &start, upright, SIZE).unwrap();
            let is_close = |found: Geometry| {
                (found.angle - angle).abs() < 0.3
                    && (found.perspective.vertical - vertical).abs() < 2.0
                    && (found.perspective.horizontal - horizontal).abs() < 2.0
            };
            let full = find(Upright::Full);
            assert!(is_close(full), "{needed:?} {full:?}");
            if horizontal == 0.0 {
                assert!(is_close(find(Upright::Vertical)));
                let level = find(Upright::Level);
                assert!((level.angle - angle).abs() < 0.3 && level.perspective.is_neutral());
            }
        }
    }

    #[test]
    fn test_photos_without_lines_stay() {
        let hills = RgbaImage::from_fn(SIZE[0], SIZE[1], |x, y| {
            let edge = 200.0 + 60.0 * (x as f32 / 70.0).sin();
            let value = if y as f32 > edge { 70 } else { 200 };
            Rgba([value, value, value, 255])
        });
        let hills = hills.into();
        for upright in [Upright::Level, Upright::Vertical, Upright::Full] {
            assert_eq!(find(&hills, &Geometry::default(), upright, SIZE), None);
        }
    }
}
