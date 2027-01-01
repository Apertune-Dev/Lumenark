//! Finds single hairs that stick out from the hair of a head (ADR-071).
//!
//! No network is needed for this, and none of the masks is exact enough. Hairs are thin lines that
//! are darker or lighter than both sides, start at the hair, and end close to it.

use std::f32::consts::PI;

use lumenark_image::{LinearImage, encode_srgb};

use crate::areas::Class;
use crate::faces::{Face, run_all};
use crate::plane::Plane;
use crate::{Line, People, PeopleError};

/// Heads are searched with at most this many pixels for the longer side of the face.
const SIDE: f32 = 900.0;
/// Smaller faces do not show single hairs.
const LEAST_SIDE: f32 = 200.0;
/// The least contrast with the lowest and the highest sensitivity, in encoded values.
const CONTRAST: [f32; 2] = [0.09, 0.018];
/// From the middle of a line to what it is compared with, in pixels.
const WIDTHS: [f32; 2] = [2.0, 3.5];
const DIRECTIONS: usize = 12;
/// How far a hair sticks out at most, compared with the face.
const FARTHEST: f32 = 0.5;
/// How close to the hair it has to start.
const START: f32 = 0.05;
const SHORTEST: f32 = 0.05;
/// How far it has to get away from the hair. The edge of the mask is not exact, so closer lines can
/// belong to the hairstyle.
const LEAST_AWAY: f32 = 0.03;
/// More would take long, and is a hairstyle.
const MOST: usize = 80;

/// What is known about the surroundings of a head.
struct Head {
    light: Plane,
    /// 1 where hairs can be seen: outside of the hair and of people.
    free: Plane,
    /// How far each place is from the hair, in pixels.
    away: Plane,
    /// Longer side of the face.
    size: f32,
}

/// The clearest line through each place.
struct Lines {
    spots: Vec<Spot>,
    contrast: Plane,
}

struct Found {
    points: Vec<[f32; 2]>,
    radius: f32,
    /// With the length, to keep the clearest ones.
    weight: f32,
}

impl People {
    /// How many pixels the longer side of a photo needs to show [`stray_hairs`](Self::stray_hairs)
    /// on all heads.
    pub fn hair_side(&self) -> u32 {
        self.side_for(SIDE)
    }

    /// Find single hairs that stick out around all heads. `image` is the same photo, and can be
    /// larger than the one that was searched for people. A higher `sensitivity`, from 0 to 1,
    /// finds more.
    pub fn stray_hairs(
        &self,
        image: &LinearImage,
        sensitivity: f32,
    ) -> Result<Vec<Line>, PeopleError> {
        let hair = self.areas.sum(&[Class::Hair]);
        // On clothes and skin, folds and wrinkles look like hairs.
        let covered = self.areas.sum(&Class::ALL);
        let part = sensitivity.clamp(0.0, 1.0);
        let least = CONTRAST[0] * (CONTRAST[1] / CONTRAST[0]).powf(part);
        let faces = self.faces.iter().enumerate();
        let lines = faces.map(|face| self.hairs_of(face, image, [&hair, &covered], least));
        let lines: Vec<_> = lines.collect::<Result<_, _>>()?;
        Ok(lines.into_iter().flatten().collect())
    }

    fn hairs_of(
        &self,
        (number, face): (usize, &Face),
        image: &LinearImage,
        [hair, covered]: [&[f32]; 2],
        least: f32,
    ) -> Result<Vec<Line>, PeopleError> {
        /// Of the area to search, from the middle of the face and compared with it.
        const REACH: f32 = 1.5;

        let sides = [image.width() as f32, image.height() as f32];
        // From pixels in which the face was found to those of the image.
        let scale = sides[0] / self.size[0] as f32;
        let size = face.size * scale;
        if size < LEAST_SIDE {
            return Ok(Vec::new());
        }
        // How many pixels of the image are averaged in both directions.
        let step = (size / SIDE).ceil().max(1.0);
        let edge = |axis: usize, reach: f32| {
            (face.center[axis] * scale + reach * size).clamp(0.0, sides[axis])
        };
        let from = [0, 1].map(|axis| edge(axis, -REACH).floor());
        let [width, height] = [0, 1].map(|axis| ((edge(axis, REACH) - from[axis]) / step) as usize);
        if width == 0 || height == 0 {
            return Ok(Vec::new());
        }
        let count = step as u32;
        let first = from.map(|value| value as u32);
        let light = Plane::new(width, height, |x, y| {
            let [left, top] = [first[0] + x as u32 * count, first[1] + y as u32 * count];
            let pixels = (0..count).flat_map(|y| (0..count).map(move |x| [left + x, top + y]));
            let sum: f32 = pixels
                .map(|[x, y]| {
                    let [red, green, blue, _] = image.get(x, y);
                    (0.25 * red + 0.6 * green + 0.15 * blue).max(0.0)
                })
                .sum();
            encode_srgb(sum / (count * count) as f32)
        });
        let known = |values: &[f32], x: usize, y: usize| {
            let [x, y] = [x, y].map(|at| (at as f32 + 0.5) * step);
            let column = ((from[0] + x) / scale) as usize;
            let row = ((from[1] + y) / scale) as usize;
            values[row.min(self.size[1] - 1) * self.size[0] + column.min(self.size[0] - 1)]
        };
        let is_own = |x: usize, y: usize| {
            let place =
                [0, 1].map(|axis| (from[axis] + ([x, y][axis] as f32 + 0.5) * step) / sides[axis]);
            self.closest(place) == Some(number)
        };
        let head = Head {
            light,
            free: Plane::new(width, height, |x, y| {
                f32::from(u8::from(known(covered, x, y) < 0.5 && is_own(x, y)))
            }),
            away: distances(&Plane::new(width, height, |x, y| known(hair, x, y))),
            size: size / step,
        };
        let found = find(&head, least)?.into_iter();
        let lines = found.map(|line| Line {
            points: line
                .points
                .iter()
                .map(|point| {
                    [0, 1].map(|axis| (from[axis] + (point[axis] + 0.5) * step) / sides[axis])
                })
                .collect(),
            radius: line.radius * step / sides[0],
        });
        Ok(lines.collect())
    }
}

/// How far each place is from the closest one with more than a half, in pixels.
fn distances(shape: &Plane) -> Plane {
    const DIAGONAL: f32 = std::f32::consts::SQRT_2;

    let (width, height) = (shape.width, shape.height);
    let mut away = Plane::new(width, height, |x, y| {
        if shape.at(x, y) > 0.5 { 0.0 } else { f32::MAX }
    });
    // Once from each corner at the top and the bottom.
    for is_back in [false, true] {
        for row in 0..height {
            let y = if is_back { height - 1 - row } else { row };
            let before = (row > 0).then(|| if is_back { y + 1 } else { y - 1 });
            for x in 0..width {
                let Some(before) = before else { break };
                let mut closest = away.at(x, y).min(away.at(x, before) + 1.0);
                if x > 0 {
                    closest = closest.min(away.at(x - 1, before) + DIAGONAL);
                }
                if x + 1 < width {
                    closest = closest.min(away.at(x + 1, before) + DIAGONAL);
                }
                away.values[y * width + x] = closest;
            }
            for x in 1..width {
                let closest = away.at(x, y).min(away.at(x - 1, y) + 1.0);
                away.values[y * width + x] = closest;
            }
            for x in (0..width - 1).rev() {
                let closest = away.at(x, y).min(away.at(x + 1, y) + 1.0);
                away.values[y * width + x] = closest;
            }
        }
    }
    away
}

fn vector(direction: usize) -> [f32; 2] {
    let angle = direction as f32 * PI / DIRECTIONS as f32;
    [angle.cos(), angle.sin()]
}

/// Between the pixels (bilinear). The place has to be inside.
fn between(plane: &Plane, [x, y]: [f32; 2]) -> f32 {
    let (left, top) = (x as usize, y as usize);
    let (across, down) = (x - left as f32, y - top as f32);
    let row = |y: usize| {
        let value = plane.at(left, y);
        value + (plane.at(left + 1, y) - value) * across
    };
    let upper = row(top);
    upper + (row(top + 1) - upper) * down
}

/// Pixels at the border that are not searched, because their surroundings are not known.
const BORDER: usize = 8;

/// The clearest line through a place.
#[derive(Clone, Copy, Default)]
struct Spot {
    contrast: f32,
    direction: u8,
    is_light: bool,
    width: u8,
}

fn line_at(light: &Plane, x: usize, y: usize) -> Spot {
    /// Places along the line that are averaged, in both directions.
    const ALONG: i8 = 3;

    let mut best = Spot::default();
    for direction in 0..DIRECTIONS {
        let [right, down] = vector(direction);
        let average = |aside: f32| {
            let places = (-ALONG..=ALONG).map(|along| {
                let along = f32::from(along);
                let across = x as f32 + along * right - aside * down;
                [across, y as f32 + along * down + aside * right]
            });
            let sum: f32 = places.map(|place| between(light, place)).sum();
            sum / (2.0 * f32::from(ALONG) + 1.0)
        };
        let middle = average(0.0);
        for (width, aside) in WIDTHS.into_iter().enumerate() {
            let sides = [average(-aside), average(aside)];
            let darker = sides[0].min(sides[1]) - middle;
            let lighter = middle - sides[0].max(sides[1]);
            let contrast = darker.max(lighter);
            // At an edge, the sides differ more than the line.
            let is_edge = (sides[0] - sides[1]).abs() > contrast;
            if contrast > best.contrast && !is_edge {
                best = Spot {
                    contrast,
                    direction: direction as u8,
                    is_light: lighter > darker,
                    width: width as u8,
                };
            }
        }
    }
    best
}

fn lines(head: &Head) -> Result<Lines, PeopleError> {
    /// How many are calculated at once.
    const ROWS: usize = 64;

    let light = &head.light;
    let (width, height) = (light.width, light.height);
    let farthest = FARTHEST * head.size;
    let row = |y: usize| -> Vec<Spot> {
        let mut spots = vec![Spot::default(); width];
        let is_inside = (BORDER..height.saturating_sub(BORDER)).contains(&y);
        for x in (BORDER..width.saturating_sub(BORDER)).filter(|_| is_inside) {
            let is_needed = head.away.at(x, y) <= farthest || is_sample(x, y);
            if head.free.at(x, y) > 0.0 && is_needed {
                spots[x] = line_at(light, x, y);
            }
        }
        spots
    };
    let parts: Vec<_> = (0..height).step_by(ROWS).collect();
    let spots = run_all(&parts, |from| {
        let rows = *from..(from + ROWS).min(height);
        Ok(rows.flat_map(&row).collect::<Vec<_>>())
    })?;
    let spots: Vec<_> = spots.into_iter().flatten().collect();
    Ok(Lines {
        contrast: Plane::new(width, height, |x, y| spots[y * width + x].contrast),
        spots,
    })
}

/// Away from the hair, every third pixel says enough about the background.
const STEP: usize = 3;

fn is_sample(x: usize, y: usize) -> bool {
    x.is_multiple_of(STEP) && y.is_multiple_of(STEP)
}

/// The usual contrast around each place, where `part` is 1.
fn usual(contrast: &Plane, part: &Plane, around: f32) -> Plane {
    let share = part.blurred(around);
    let squares = contrast.with(part, |value, part| value * value * part);
    squares.blurred(around).with(&share, |sum, share| {
        // Nothing is known without enough pixels.
        if share > 0.02 {
            (sum / share).sqrt()
        } else {
            0.0
        }
    })
}

/// The contrast that a hair needs at each place.
fn needed(head: &Head, contrast: &Plane, least: f32) -> Plane {
    /// How much a hair has to stand out from the structure next to it.
    const NEAR: f32 = 2.5;
    /// The same for the background farther away, which is there behind the hair as well. Without
    /// this, bricks and leaves would be hairs.
    const FAR: f32 = 6.0;

    // A third of the pixels in both directions is enough for averages, and a lot faster.
    let [columns, rows] = [contrast.width, contrast.height].map(|side| side.div_ceil(STEP));
    let sampled = |plane: &Plane| Plane::new(columns, rows, |x, y| plane.at(x * STEP, y * STEP));
    let [samples, free, away] = [contrast, &head.free, &head.away].map(sampled);
    let background = free.with(&away, |free, away| {
        free * f32::from(u8::from(away > 0.25 * head.size))
    });
    let around = |part: &Plane, share: f32| usual(&samples, part, share * head.size / STEP as f32);
    let (near, far) = (around(&free, 0.08), around(&background, 0.2));
    Plane::new(contrast.width, contrast.height, |x, y| {
        let [near, far] = [&near, &far].map(|plane| plane.at(x / STEP, y / STEP));
        (NEAR * near).max(FAR * far).max(least)
    })
}

fn find(head: &Head, least: f32) -> Result<Vec<Found>, PeopleError> {
    let lines = lines(head)?;
    let contrast = &lines.contrast;
    let (width, height) = (contrast.width, contrast.height);
    let needed = needed(head, contrast, least);

    let mut starts: Vec<_> = (0..width * height)
        .filter(|index| contrast.values[*index] > needed.values[*index])
        .collect();
    starts.sort_by(|a, b| contrast.values[*b].total_cmp(&contrast.values[*a]));
    let mut used = vec![false; width * height];
    let mut found = Vec::new();
    for start in starts {
        if used[start] {
            continue;
        }
        let path = follow(&lines, &needed, start, &used);
        for [x, y] in &path {
            for row in y.saturating_sub(2)..(y + 3).min(height) {
                for column in x.saturating_sub(2)..(x + 3).min(width) {
                    used[row * width + column] = true;
                }
            }
        }
        if let Some(hair) = hair(head, &lines, &path) {
            found.push(hair);
        }
    }
    found.sort_by(|a, b| b.weight.total_cmp(&a.weight));
    found.truncate(MOST);
    Ok(found)
}

/// Go along a line in both directions until it ends.
fn follow(lines: &Lines, needed: &Plane, start: usize, used: &[bool]) -> Vec<[usize; 2]> {
    /// Weaker places in between are bridged.
    const WEAK: f32 = 0.45;
    const GAP: usize = 4;

    let contrast = &lines.contrast;
    let width = contrast.width;
    let first = [start % width, start / width];
    let mut halves = [Vec::new(), Vec::new()];
    for (half, sign) in halves.iter_mut().zip([1.0, -1.0]) {
        let mut place = first.map(|value| value as f32);
        let mut heading = vector(lines.spots[start].direction.into()).map(|part| part * sign);
        let mut gap = 0;
        loop {
            // The strongest of the places ahead that go on in about the same direction.
            let ahead = [-1.0, -0.5, 0.0, 0.5, 1.0].map(|aside: f32| {
                [
                    place[0] + 1.5 * heading[0] - aside * heading[1],
                    place[1] + 1.5 * heading[1] + aside * heading[0],
                ]
            });
            let strength = |at: &[f32; 2]| {
                let [x, y] = at.map(|value| value.round().max(0.0) as usize);
                if x >= width || y >= contrast.height {
                    return (0.0, 0);
                }
                let index = y * width + x;
                let other = vector(lines.spots[index].direction.into());
                let along = (other[0] * heading[0] + other[1] * heading[1]).abs();
                let fits = along > 0.8
                    && lines.spots[index].is_light == lines.spots[start].is_light
                    && !used[index];
                let is_line = contrast.values[index] > WEAK * needed.values[index];
                (
                    if fits && is_line {
                        contrast.values[index]
                    } else {
                        0.0
                    },
                    index,
                )
            };
            let best = ahead
                .into_iter()
                .map(|at| (strength(&at), at))
                .max_by(|a, b| a.0.0.total_cmp(&b.0.0));
            let Some(((value, index), at)) = best else {
                break;
            };
            if value > 0.0 {
                gap = 0;
                place = at;
                let other = vector(lines.spots[index].direction.into());
                let sign = (other[0] * heading[0] + other[1] * heading[1]).signum();
                let turned: [f32; 2] =
                    std::array::from_fn(|i| 0.7 * heading[i] + 0.3 * sign * other[i]);
                let length = turned[0].hypot(turned[1]);
                heading = turned.map(|part| part / length);
            } else {
                gap += 1;
                place = [place[0] + 1.5 * heading[0], place[1] + 1.5 * heading[1]];
            }
            let is_outside = place[0] < 1.0
                || place[1] < 1.0
                || place[0] >= (width - 1) as f32
                || place[1] >= (contrast.height - 1) as f32;
            if gap > GAP || is_outside || half.len() > width + contrast.height {
                break;
            }
            half.push((place.map(|value| value.round() as usize), gap));
        }
        while half.last().is_some_and(|(_, gap)| *gap > 0) {
            half.pop();
        }
    }
    let [after, before] = halves.map(|half| half.into_iter().map(|(place, _)| place));
    before.rev().chain([first]).chain(after).collect()
}

/// Whether a line is a hair that sticks out.
fn hair(head: &Head, lines: &Lines, path: &[[usize; 2]]) -> Option<Found> {
    /// Nothing straight is a hair, but the edge of a wall or a wire. This is how far the line has to
    /// bend away from a straight one, compared with its length, and at least in pixels. A short edge
    /// seems to bend by the steps between pixels.
    const STRAIGHT: f32 = 0.02;
    const STEPS: f32 = 1.2;

    let ends = [*path.first()?, *path.last()?];
    let points = simplified(path);
    // Without the steps between pixels.
    let length: f32 = points
        .windows(2)
        .map(|pair| (pair[0][0] - pair[1][0]).hypot(pair[0][1] - pair[1][1]))
        .sum();
    let away = ends.map(|[x, y]| head.away.at(x, y));
    let starts_at_hair = away[0].min(away[1]) < START * head.size;
    let reached = path.iter().map(|[x, y]| head.away.at(*x, *y));
    let sticks_out = reached.fold(0.0, f32::max) > LEAST_AWAY * head.size;
    let goes_on = away[0].max(away[1]) > 0.97 * FARTHEST * head.size;
    let [from, to] = ends.map(|end| end.map(|value| value as f32));
    let bends = points.iter().map(|point| aside(*point, from, to));
    let bend = bends.fold(0.0, f32::max);
    let is_straight = bend < (STRAIGHT * length).max(STEPS);
    if length < SHORTEST * head.size || !starts_at_hair || !sticks_out || goes_on || is_straight {
        return None;
    }
    let values = |change: &dyn Fn(usize) -> f32| {
        let sum: f32 = path
            .iter()
            .map(|[x, y]| change(y * head.light.width + x))
            .sum();
        sum / path.len() as f32
    };
    let contrast = values(&|index| lines.contrast.values[index]);
    let [thin, wide] = WIDTHS;
    let share = values(&|index| f32::from(lines.spots[index].width));
    Some(Found {
        points,
        radius: thin + (wide - thin) * share,
        weight: contrast * length,
    })
}

/// How far a point is from the line through two others.
fn aside(point: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
    let [right, down] = [b[0] - a[0], b[1] - a[1]];
    let length = right.hypot(down).max(1e-3);
    ((point[0] - a[0]) * down - (point[1] - a[1]) * right).abs() / length
}

/// Leave out points that are on the line between others.
fn simplified(path: &[[usize; 2]]) -> Vec<[f32; 2]> {
    const TOLERANCE: f32 = 0.7;

    let points: Vec<_> = path.iter().map(|p| p.map(|value| value as f32)).collect();
    let mut keep = vec![false; points.len()];
    let last = points.len() - 1;
    (keep[0], keep[last]) = (true, true);
    let mut open = vec![(0, last)];
    while let Some((from, to)) = open.pop() {
        let (a, b) = (points[from], points[to]);
        let between = (from + 1..to).map(|at| (at, aside(points[at], a, b)));
        let farthest = between.max_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((at, _)) = farthest.filter(|(_, away)| *away > TOLERANCE) {
            keep[at] = true;
            open.extend([(from, at), (at, to)]);
        }
    }
    let kept = points.into_iter().zip(keep).filter(|(_, keep)| *keep);
    kept.map(|(point, _)| point).collect()
}
