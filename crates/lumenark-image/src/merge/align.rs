//! Finds how photos fit to each other: corners in both that look the same, and the movement that explains most of them.
//!
//! It works with the logarithm of the light, so that a different exposure is only an offset, which
//! descriptions of corners leave out.

use crate::linear_image::LinearImage;
use crate::parallel::{for_each_part, for_each_row};

use super::color;

/// Photos are searched for corners at this size. Later steps are exact to parts of a pixel in full size.
const LONGEST_SIDE: u32 = 1600;
/// The search also uses 1/2 and 1/4 of that size, for photos that are not sharp.
const LEVELS: usize = 3;
const CORNERS: usize = 2000;
/// Corners are described by `GRID` × `GRID` values.
const GRID: usize = 8;
/// Distance between these values, in pixels.
const SPACING: f32 = 3.0;
/// Radius around a corner that its description uses, also if it is turned.
const REACH: usize = 20;
/// Fewer corners that agree can be a coincidence.
const FEWEST: usize = 20;
/// Dark noise must not look like structure.
const DARKEST: f32 = 0.002;

/// Moves positions in one photo to those in another: multiplied with `[x, y, 1]`, and divided by the last.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Movement(pub [[f64; 3]; 3]);

impl Movement {
    pub fn apply(&self, [x, y]: [f64; 2]) -> [f64; 2] {
        let [a, b, c] = self.0.map(|row| row[0] * x + row[1] * y + row[2]);
        [a / c, b / c]
    }

    /// The longest way of a corner of the photo.
    pub fn distance(&self, (width, height): (u32, u32)) -> f64 {
        let (w, h) = (f64::from(width), f64::from(height));
        let corners = [[0.0, 0.0], [w, 0.0], [0.0, h], [w, h]];
        corners
            .into_iter()
            .map(|p| length(self.apply(p), p))
            .fold(0.0, f64::max)
    }
}

fn length(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// One brightness for each pixel. `NAN` where the sensor was at its limit.
struct Plane {
    width: usize,
    height: usize,
    values: Vec<f32>,
}

impl Plane {
    fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            values: vec![0.0; width * height],
        }
    }

    fn at(&self, x: usize, y: usize) -> f32 {
        self.values[y * self.width + x]
    }

    /// Between pixels. `None` near the edge.
    fn between(&self, x: f32, y: f32) -> Option<f32> {
        let (left, top) = (x.floor(), y.floor());
        if left < 0.0
            || top < 0.0
            || left + 1.0 >= self.width as f32
            || top + 1.0 >= self.height as f32
        {
            return None;
        }
        let (u, v) = (x - left, y - top);
        let (left, top) = (left as usize, top as usize);
        let above = self.at(left, top) * (1.0 - u) + self.at(left + 1, top) * u;
        let below = self.at(left, top + 1) * (1.0 - u) + self.at(left + 1, top + 1) * u;
        Some(above * (1.0 - v) + below * v)
    }

    fn map(&self, f: impl Fn(usize, usize) -> f32 + Sync) -> Self {
        let mut result = Self::new(self.width, self.height);
        for_each_row(
            &mut result.values,
            self.width as u32,
            |y, row, _: &mut ()| {
                for (x, value) in row.iter_mut().enumerate() {
                    *value = f(x, y as usize);
                }
            },
        );
        result
    }

    /// A little softer, with the weights 1, 4, 6, 4, 1.
    fn blurred(&self) -> Self {
        const WEIGHTS: [f32; 5] = [1.0 / 16.0, 0.25, 0.375, 0.25, 1.0 / 16.0];
        let near =
            |place: usize, k: usize, size: usize| (place + k).saturating_sub(2).min(size - 1);
        let rows = self.map(|x, y| {
            (0..5)
                .map(|k| WEIGHTS[k] * self.at(near(x, k, self.width), y))
                .sum()
        });
        rows.map(|x, y| {
            (0..5)
                .map(|k| WEIGHTS[k] * rows.at(x, near(y, k, self.height)))
                .sum()
        })
    }

    fn halved(&self) -> Self {
        let mut result = Self::new((self.width / 2).max(1), (self.height / 2).max(1));
        let width = result.width;
        for_each_row(&mut result.values, width as u32, |y, row, _: &mut ()| {
            for (x, value) in row.iter_mut().enumerate() {
                *value = self.at(
                    (x * 2).min(self.width - 1),
                    (y as usize * 2).min(self.height - 1),
                );
            }
        });
        result
    }
}

/// The logarithm of the light. `NAN` is where a channel is nearly at its limit.
fn brightness(pixel: [f32; 3], gain: f32) -> f32 {
    /// A little less than where the decoder estimates.
    const LIMIT: f32 = 0.85;
    if pixel.iter().any(|value| *value > LIMIT) {
        return f32::NAN;
    }
    let light = (pixel[0] + 2.0 * pixel[1] + pixel[2]) / 4.0;
    (light.max(0.0) * gain + DARKEST).log2()
}

struct Corner {
    /// In the photo with its full size.
    place: [f64; 2],
    looks: [f32; GRID * GRID],
}

/// A photo with its corners.
pub(super) struct Searched<'a> {
    image: &'a LinearImage,
    gain: f32,
    corners: Vec<Corner>,
    /// Pixels of the photo for one of the picture with the corners.
    scale: f64,
}

impl<'a> Searched<'a> {
    /// `gain` makes the photo as bright as the others.
    pub fn new(image: &'a LinearImage, gain: f32) -> Self {
        let longest = image.width().max(image.height());
        let step = longest.div_ceil(LONGEST_SIDE).max(1);
        let (width, height) = (image.width() / step, image.height() / step);
        let empty = Plane::new(width.max(1) as usize, height.max(1) as usize);
        let mut plane = empty.map(|x, y| {
            let mut sum = [0.0; 3];
            for line in 0..step {
                let start = x * step as usize;
                let row = image.row((y as u32 * step + line).min(image.height() - 1));
                for pixel in row.iter().skip(start).take(step as usize) {
                    let pixel = color(*pixel);
                    // One pixel at its limit is enough.
                    sum = std::array::from_fn(|i| {
                        sum[i]
                            + if pixel[i] > 0.9 {
                                f32::INFINITY
                            } else {
                                pixel[i]
                            }
                    });
                }
            }
            brightness(sum.map(|value| value / (step * step) as f32), gain)
        });
        let mut corners = Vec::new();
        for level in 0..LEVELS {
            let share = CORNERS >> level;
            let scale = f64::from(step) * f64::from(1u32 << level);
            corners.extend(find_corners(&plane, scale, share));
            plane = plane.blurred().halved();
        }
        Self {
            image,
            gain,
            corners,
            scale: f64::from(step),
        }
    }
}

/// The strongest corners, spread over the picture.
fn find_corners(plane: &Plane, scale: f64, count: usize) -> Vec<Corner> {
    /// The picture is split into this many columns and rows, and each gets the same number of corners.
    const PARTS: usize = 12;
    let (width, height) = (plane.width, plane.height);
    if width <= 2 * REACH + 4 || height <= 2 * REACH + 4 {
        return Vec::new();
    }
    let smooth = plane.blurred();
    let slope = |x: usize, y: usize| {
        let inside = x > 0 && y > 0 && x + 1 < width && y + 1 < height;
        inside.then(|| {
            [
                smooth.at(x + 1, y) - smooth.at(x - 1, y),
                smooth.at(x, y + 1) - smooth.at(x, y - 1),
            ]
        })
    };
    let product = |i: usize, j: usize| {
        plane
            .map(|x, y| slope(x, y).map_or(0.0, |slope| slope[i] * slope[j]))
            .blurred()
    };
    let (xx, xy, yy) = (product(0, 0), product(0, 1), product(1, 1));
    // How much the brightness changes in the direction in which it changes least.
    let strength = plane.map(|x, y| {
        let (a, b, c) = (xx.at(x, y), xy.at(x, y), yy.at(x, y));
        let least = (a + c) / 2.0 - ((a - c).powi(2) / 4.0 + b * b).sqrt();
        if least.is_finite() { least } else { 0.0 }
    });
    let mut parts: Vec<Vec<(f32, usize, usize)>> = vec![Vec::new(); PARTS * PARTS];
    for y in REACH + 2..height - REACH - 2 {
        for x in REACH + 2..width - REACH - 2 {
            let value = strength.at(x, y);
            let is_highest = value > 1e-4
                && (y - 2..=y + 2).all(|v| (x - 2..=x + 2).all(|u| strength.at(u, v) <= value));
            if is_highest {
                parts[y * PARTS / height * PARTS + x * PARTS / width].push((value, x, y));
            }
        }
    }
    let share = count.div_ceil(PARTS * PARTS);
    let chosen: Vec<_> = parts
        .iter_mut()
        .flat_map(|part| {
            part.sort_by(|a, b| b.0.total_cmp(&a.0));
            part.iter()
                .take(share)
                .map(|(_, x, y)| (*x, *y))
                .collect::<Vec<_>>()
        })
        .collect();
    let softer = smooth.blurred();
    let described = for_each_part(&chosen, |places| {
        let describe = |(x, y): &(usize, usize)| describe(&softer, *x, *y);
        let looks = places.iter().map(describe);
        let corners = places.iter().zip(looks).filter_map(|((x, y), looks)| {
            let center = |place: usize| (place as f64 + 0.5) * scale - 0.5;
            Some(Corner {
                place: [center(*x), center(*y)],
                looks: looks?,
            })
        });
        corners.collect::<Vec<_>>()
    });
    described.into_iter().flatten().collect()
}

/// The surroundings of a corner, independent of brightness, contrast, and how the camera was turned.
fn describe(plane: &Plane, x: usize, y: usize) -> Option<[f32; GRID * GRID]> {
    let mut direction = [0.0; 2];
    for v in y - 5..=y + 5 {
        for u in x - 5..=x + 5 {
            direction[0] += plane.at(u + 1, v) - plane.at(u - 1, v);
            direction[1] += plane.at(u, v + 1) - plane.at(u, v - 1);
        }
    }
    let size = direction[0].hypot(direction[1]);
    if size.is_nan() || size <= 0.0 {
        return None;
    }
    let (cos, sin) = (direction[0] / size, direction[1] / size);
    let mut looks = [0.0; GRID * GRID];
    for (index, value) in looks.iter_mut().enumerate() {
        let place = |k: usize| (k as f32 - (GRID as f32 - 1.0) / 2.0) * SPACING;
        let (u, v) = (place(index % GRID), place(index / GRID));
        *value = plane.between(x as f32 + u * cos - v * sin, y as f32 + u * sin + v * cos)?;
    }
    let mean = looks.iter().sum::<f32>() / looks.len() as f32;
    let size = looks
        .iter()
        .map(|value| (value - mean).powi(2))
        .sum::<f32>()
        .sqrt();
    // Also if a value is missing.
    (size > 0.05).then(|| looks.map(|value| (value - mean) / size))
}

/// Positions of the same corner in both photos.
pub(super) type Pair = [[f64; 2]; 2];

/// What two photos have in common.
pub(super) struct Common {
    pub movement: Movement,
    /// Exact positions of the same places in both photos.
    pub pairs: Vec<Pair>,
}

/// How the second photo fits to the first: where a position of the first one is in the second. `None` if they do not show
/// enough of the same.
pub(super) fn find_movement(first: &Searched, second: &Searched) -> Option<Movement> {
    find_common(first, second).map(|common| common.movement)
}

/// Like [`find_movement`], also with the places that show it.
pub(super) fn find_common(first: &Searched, second: &Searched) -> Option<Common> {
    let pairs = same_corners(first, second);
    let tolerance = 3.0 * first.scale.max(second.scale);
    let mut movement = most_common_movement(&pairs, tolerance)?;
    let agreeing = |movement: &Movement, tolerance: f64| -> Vec<Pair> {
        let fits = |[a, b]: &&Pair| length(movement.apply(*a), *b) < tolerance;
        pairs.iter().filter(fits).copied().collect()
    };
    for _ in 0..3 {
        movement = best_movement(&agreeing(&movement, tolerance))?;
    }
    let pairs = agreeing(&movement, tolerance);
    if pairs.len() < FEWEST {
        return None;
    }
    // Corners are only known to about one pixel of the smaller picture. Compare the photos themselves.
    let exact = for_each_part(&pairs, |pairs| {
        let expected = |place| Some(movement.apply(place));
        let find = |[a, _]: &Pair| find_exactly(first, second, *a, expected).map(|b| [*a, b]);
        pairs.iter().filter_map(find).collect::<Vec<_>>()
    })
    .concat();
    if exact.len() < FEWEST {
        return Some(Common { movement, pairs });
    }
    let mut result = best_movement(&exact)?;
    for _ in 0..4 {
        let mut distances: Vec<f64> = exact
            .iter()
            .map(|[a, b]| length(result.apply(*a), *b))
            .collect();
        distances.sort_by(f64::total_cmp);
        let limit = (distances[distances.len() / 2] * 3.0).max(0.3);
        let near: Vec<Pair> = exact
            .iter()
            .filter(|[a, b]| length(result.apply(*a), *b) <= limit)
            .copied()
            .collect();
        result = best_movement(&near)?;
    }
    Some(Common {
        movement: result,
        pairs: exact,
    })
}

/// Exact positions of the corners of the first photo in the second, if it is about known where they are. `expected` gives
/// the place in the second photo for one in the first. It uses about `count` corners.
pub(super) fn find_near(
    first: &Searched,
    second: &Searched,
    count: usize,
    expected: impl Fn([f64; 2]) -> Option<[f64; 2]> + Sync,
) -> Vec<Pair> {
    let size = [second.image.width(), second.image.height()].map(f64::from);
    let is_inside = |corner: &&Corner| {
        let place = expected(corner.place);
        place.is_some_and(|[x, y]| x > 0.0 && y > 0.0 && x < size[0] && y < size[1])
    };
    let corners: Vec<&Corner> = first.corners.iter().filter(is_inside).collect();
    let step = corners.len().div_ceil(count).max(1);
    let corners: Vec<&Corner> = corners.into_iter().step_by(step).collect();
    let find = |corner: &Corner| {
        find_exactly(first, second, corner.place, &expected).map(|place| [corner.place, place])
    };
    let parts = for_each_part(&corners, |corners| {
        corners
            .iter()
            .filter_map(|corner| find(corner))
            .collect::<Vec<_>>()
    });
    parts.concat()
}

/// Corners that look the same, and like no other one.
fn same_corners(first: &Searched, second: &Searched) -> Vec<Pair> {
    /// The next best corner must be this much worse.
    const RATIO: f32 = 0.75;
    let parts = for_each_part(&first.corners, |corners| {
        let find = |corner: &Corner| {
            let mut best = (f32::MAX, 0);
            let mut next = f32::MAX;
            for (index, other) in second.corners.iter().enumerate() {
                let same: f32 = corner
                    .looks
                    .iter()
                    .zip(&other.looks)
                    .map(|(a, b)| a * b)
                    .sum();
                let distance = 1.0 - same;
                if distance < best.0 {
                    // The same corner is often found in more than one size.
                    let previous = second.corners.get(best.1).map(|corner| corner.place);
                    let is_same =
                        previous.is_some_and(|p| length(p, other.place) < 4.0 * second.scale);
                    next = if is_same { next } else { best.0 };
                    best = (distance, index);
                } else if distance < next
                    && length(second.corners[best.1].place, other.place) >= 4.0 * second.scale
                {
                    next = distance;
                }
            }
            (best.0 < 0.3 && best.0 < next * RATIO * RATIO)
                .then(|| [corner.place, second.corners[best.1].place])
        };
        corners.iter().filter_map(find).collect::<Vec<_>>()
    });
    parts.concat()
}

/// Try the movements that a few random pairs show, and take the one that most pairs agree with (RANSAC).
fn most_common_movement(pairs: &[Pair], tolerance: f64) -> Option<Movement> {
    const TRIES: usize = 4000;
    if pairs.len() < FEWEST {
        return None;
    }
    // The same photos must always have the same result.
    let mut state = 0x9e37_79b9_7f4a_7c15_u64;
    let mut random = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state % pairs.len() as u64) as usize
    };
    let mut best = (0, None);
    for _ in 0..TRIES {
        let chosen: [usize; 4] = std::array::from_fn(|_| random());
        let Some(movement) = best_movement(&chosen.map(|index| pairs[index])) else {
            continue;
        };
        let fits = |[a, b]: &&Pair| length(movement.apply(*a), *b) < tolerance;
        let count = pairs.iter().filter(fits).count();
        if count > best.0 {
            best = (count, Some(movement));
        }
    }
    best.1.filter(|_| best.0 >= FEWEST)
}

/// The movement with the smallest squared distances for at least four pairs.
fn best_movement(pairs: &[Pair]) -> Option<Movement> {
    if pairs.len() < 4 {
        return None;
    }
    // Numbers around 1 are calculated much more exactly.
    let center = |side: usize| {
        let count = pairs.len() as f64;
        let mean: [f64; 2] =
            std::array::from_fn(|i| pairs.iter().map(|pair| pair[side][i]).sum::<f64>() / count);
        let spread = pairs
            .iter()
            .map(|pair| length(pair[side], mean))
            .sum::<f64>()
            / count;
        (mean, spread)
    };
    let ((from, from_size), (to, to_size)) = (center(0), center(1));
    if from_size < 1.0 || to_size < 1.0 {
        return None;
    }
    let mut sums = [[0.0; 9]; 8];
    for [a, b] in pairs {
        let (x, y) = ((a[0] - from[0]) / from_size, (a[1] - from[1]) / from_size);
        let (u, v) = ((b[0] - to[0]) / to_size, (b[1] - to[1]) / to_size);
        let equations = [
            [x, y, 1.0, 0.0, 0.0, 0.0, -u * x, -u * y, u],
            [0.0, 0.0, 0.0, x, y, 1.0, -v * x, -v * y, v],
        ];
        for equation in equations {
            for (row, sums) in sums.iter_mut().enumerate() {
                for (column, sum) in sums.iter_mut().enumerate() {
                    *sum += equation[row] * equation[column];
                }
            }
        }
    }
    let [a, b, c, d, e, f, g, h] = solve(sums)?;
    let movement = [[a, b, c], [d, e, f], [g, h, 1.0]];
    let before = [
        [1.0 / from_size, 0.0, -from[0] / from_size],
        [0.0, 1.0 / from_size, -from[1] / from_size],
        [0.0, 0.0, 1.0],
    ];
    let after = [
        [to_size, 0.0, to[0]],
        [0.0, to_size, to[1]],
        [0.0, 0.0, 1.0],
    ];
    let result = product(&after, &product(&movement, &before));
    let last = result[2][2];
    if last.abs() < 1e-9 {
        return None;
    }
    let [a, b, c] = result.map(|row| row.map(|value| value / last));
    let area = a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0])
        + a[2] * (b[0] * c[1] - b[1] * c[0]);
    // No camera sees a mirrored picture.
    (area > 0.0).then_some(Movement([a, b, c]))
}

pub(super) fn product(first: &[[f64; 3]; 3], second: &[[f64; 3]; 3]) -> [[f64; 3]; 3] {
    std::array::from_fn(|row| {
        std::array::from_fn(|column| (0..3).map(|k| first[row][k] * second[k][column]).sum())
    })
}

/// Solve linear equations, whose last column is the result. `None` if there is no single solution.
fn solve<const N: usize, const M: usize>(mut rows: [[f64; M]; N]) -> Option<[f64; N]> {
    for column in 0..N {
        let largest =
            (column..N).max_by(|a, b| rows[*a][column].abs().total_cmp(&rows[*b][column].abs()))?;
        rows.swap(column, largest);
        let pivot = rows[column];
        if pivot[column].abs() < 1e-10 {
            return None;
        }
        for (index, row) in rows.iter_mut().enumerate() {
            if index != column {
                let factor = row[column] / pivot[column];
                for (value, pivot) in row.iter_mut().zip(pivot) {
                    *value -= factor * pivot;
                }
            }
        }
    }
    Some(std::array::from_fn(|i| rows[i][M - 1] / rows[i][i]))
}

/// Where a corner of the first photo is in the second, to a part of a pixel. It moves a small square until
/// the difference is smallest (Lucas and Kanade).
fn find_exactly(
    first: &Searched,
    second: &Searched,
    place: [f64; 2],
    expected: impl Fn([f64; 2]) -> Option<[f64; 2]>,
) -> Option<[f64; 2]> {
    const RADIUS: i32 = 12;
    let side = (2 * RADIUS + 1) as usize;
    let read = |photo: &Searched, [x, y]: [f64; 2]| -> Option<f32> {
        let (left, top) = (x.floor(), y.floor());
        let is_inside = left >= 0.0
            && top >= 0.0
            && left + 1.0 < f64::from(photo.image.width())
            && top + 1.0 < f64::from(photo.image.height());
        if !is_inside {
            return None;
        }
        let (u, v) = ((x - left) as f32, (y - top) as f32);
        let (rows, column) = ([top as u32, top as u32 + 1], left as usize);
        let [above, below] = rows.map(|row| {
            let row = photo.image.row(row);
            let (a, b) = (color(row[column]), color(row[column + 1]));
            std::array::from_fn(|i| a[i] * (1.0 - u) + b[i] * u)
        });
        let pixel: [f32; 3] = std::array::from_fn(|i: usize| {
            let (above, below): ([f32; 3], [f32; 3]) = (above, below);
            above[i] * (1.0 - v) + below[i] * v
        });
        Some(brightness(pixel, photo.gain)).filter(|value| value.is_finite())
    };
    // A square this small stays straight, also if a lens distorts the photo.
    let middle = expected(place)?;
    let axis = |x: f64, y: f64| -> Option<[f64; 2]> {
        let far = f64::from(RADIUS);
        let end = expected([place[0] + x * far, place[1] + y * far])?;
        Some([(end[0] - middle[0]) / far, (end[1] - middle[1]) / far])
    };
    let (right, down) = (axis(1.0, 0.0)?, axis(0.0, 1.0)?);
    // The square of the first photo, and where it is in the second.
    let mut wanted = Vec::with_capacity(side * side);
    let mut offsets = Vec::with_capacity(side * side);
    for v in -RADIUS..=RADIUS {
        for u in -RADIUS..=RADIUS {
            let (u, v) = (f64::from(u), f64::from(v));
            wanted.push(read(first, [place[0] + u, place[1] + v])?);
            offsets.push([0, 1].map(|k| middle[k] + u * right[k] + v * down[k]));
        }
    }
    let mean = |values: &[f32]| values.iter().sum::<f32>() / values.len() as f32;
    let wanted_mean = mean(&wanted);
    let slope = |values: &[f32], x: usize, y: usize| {
        [
            (values[y * side + x + 1] - values[y * side + x - 1]) / 2.0,
            (values[(y + 1) * side + x] - values[(y - 1) * side + x]) / 2.0,
        ]
    };
    let mut shift = [0.0; 2];
    for round in 0..12 {
        let found: Option<Vec<f32>> = offsets
            .iter()
            .map(|[x, y]| read(second, [x + shift[0], y + shift[1]]))
            .collect();
        let found = found?;
        let found_mean = mean(&found);
        let mut sums = [[0.0; 3]; 2];
        for y in 1..side - 1 {
            for x in 1..side - 1 {
                let index = y * side + x;
                let slope = slope(&found, x, y).map(f64::from);
                let wrong = f64::from((wanted[index] - wanted_mean) - (found[index] - found_mean));
                for row in 0..2 {
                    for column in 0..2 {
                        sums[row][column] += slope[row] * slope[column];
                    }
                    sums[row][2] += slope[row] * wrong;
                }
            }
        }
        let step: [f64; 2] = solve(sums)?;
        shift = [shift[0] + step[0], shift[1] + step[1]];
        if shift[0].hypot(shift[1]) > 3.0 * second.scale.max(first.scale) {
            return None;
        }
        if step[0].hypot(step[1]) < 0.01 {
            break;
        }
        if round == 11 {
            return None;
        }
    }
    Some([middle[0] + shift[0], middle[1] + shift[1]])
}

#[cfg(test)]
mod tests {
    use half::f16;

    use super::*;

    /// Spots of random size and brightness, seen after a movement.
    fn spots(movement: &Movement, gain: f32) -> LinearImage {
        let mut state = 7_u32;
        let mut random = || {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            f64::from(state >> 8) / f64::from(1 << 24)
        };
        let spots: Vec<[f64; 4]> = (0..500)
            .map(|_| {
                let place = [random() * 700.0 - 50.0, random() * 500.0 - 50.0];
                let place = movement.apply(place);
                [
                    place[0],
                    place[1],
                    2.0 + random() * 6.0,
                    0.05 + random() * 0.4,
                ]
            })
            .collect();
        let mut image = LinearImage::new(600, 400);
        image.for_each_row(|y, row, _: &mut ()| {
            for (x, pixel) in row.iter_mut().enumerate() {
                let mut light = 0.02;
                for [u, v, size, strength] in &spots {
                    let distance = (x as f64 - u).powi(2) + (f64::from(y) - v).powi(2);
                    if distance < size * size * 12.0 {
                        light += strength * (-distance / (size * size)).exp();
                    }
                }
                *pixel = [f16::from_f32(light as f32 * gain); 4];
            }
        });
        image
    }

    #[test]
    fn test_finds_small_movements_exactly() {
        let (sin, cos) = 0.02_f64.sin_cos();
        let real = Movement([[cos, -sin, 9.3], [sin, cos, -6.6], [1e-6, -2e-6, 1.0]]);
        let none = Movement([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
        let (first, second) = (spots(&none, 1.0), spots(&real, 0.25));
        let (first, second) = (Searched::new(&first, 1.0), Searched::new(&second, 4.0));
        let found = find_movement(&first, &second).unwrap();
        for place in [
            [30.0, 30.0],
            [300.0, 200.0],
            [570.0, 30.0],
            [30.0, 370.0],
            [570.0, 370.0],
        ] {
            let distance = length(found.apply(place), real.apply(place));
            assert!(distance < 0.15, "{distance} at {place:?}");
        }
    }

    #[test]
    fn test_does_not_invent_a_movement() {
        let none = Movement([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
        // Mirrored, so that no part is the same.
        let mirror = Movement([[-1.0, 0.0, 900.0], [0.0, 1.0, 55.0], [0.0, 0.0, 1.0]]);
        let (first, second) = (spots(&none, 1.0), spots(&mirror, 1.0));
        let grey = LinearImage::new(600, 400);
        let first = Searched::new(&first, 1.0);
        assert_eq!(find_movement(&first, &Searched::new(&second, 1.0)), None);
        assert_eq!(find_movement(&first, &Searched::new(&grey, 1.0)), None);
    }

    #[test]
    fn test_equations_without_a_solution() {
        assert_eq!(solve([[1.0, 2.0, 3.0], [2.0, 4.0, 6.0]]), None);
        assert_eq!(solve([[0.0, 2.0, 4.0], [3.0, 0.0, 9.0]]), Some([3.0, 2.0]));
    }
}
