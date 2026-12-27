//! Finds a chart by its patches: many areas with one color each, which lie on a grid and have
//! the right colors.

use std::collections::{HashMap, VecDeque};

use crate::color::{Rgb, encode};
use crate::color_chart::{
    COLUMNS, COUNT, ChartArea, HIGHEST_DIFFERENCE, Places, ROWS, center, difference,
    reference_light,
};
use crate::linear_image::LinearImage;

/// The longest side of the photo that is searched, in pixels.
pub(super) const LONGEST: u32 = 1400;

/// How different pixels next to each other in the same patch can be, encoded as sRGB. The next one
/// is only for photos with so much noise that the one before finds no chart.
const NOISE: [f32; 3] = [0.035, 0.06, 0.1];
/// Smaller areas cannot be measured.
const SMALLEST_AREA: usize = 30;
/// Good photos have more, but some patches can have reflections.
const FEWEST_PATCHES: usize = 14;
/// Nothing better is expected.
const GOOD_DIFFERENCE: f32 = 13.0;

/// An area with one color.
struct Spot {
    middle: [f32; 2],
    count: f32,
}

type Cell = [i32; 2];

pub(super) fn find(image: &LinearImage) -> Option<ChartArea> {
    let pixels = encoded(image);
    NOISE
        .into_iter()
        .find_map(|noise| find_with(image, &spots(image, &pixels, noise)))
}

fn find_with(image: &LinearImage, spots: &[Spot]) -> Option<ChartArea> {
    let (width, height) = image.dimensions();
    let size = [width as f32, height as f32];
    let reference = reference_light();
    let mut best: Option<(f32, ChartArea)> = None;
    // Spots that are a part of a complete grid already need no other one.
    let mut is_done = vec![false; spots.len()];
    for start in 0..spots.len() {
        if is_done[start] {
            continue;
        }
        for steps in directions(spots, start) {
            let grid = grow(spots, start, steps);
            if grid.len() < FEWEST_PATCHES {
                continue;
            }
            grid.values().for_each(|spot| is_done[*spot] = true);
            for (difference, area) in candidates(image, spots, &grid, size, &reference) {
                if best.is_none_or(|(least, _)| difference < least) {
                    best = Some((difference, area));
                }
            }
            break;
        }
        if best.is_some_and(|(least, _)| least < GOOD_DIFFERENCE) {
            break;
        }
    }
    let (difference, area) = best?;
    (difference <= HIGHEST_DIFFERENCE && area.is_convex()).then_some(area)
}

/// All pixels as sRGB, with the same brightness for dark and bright photos.
fn encoded(image: &LinearImage) -> Vec<Rgb> {
    let pixels: Vec<Rgb> = image
        .pixels()
        .iter()
        .map(|[red, green, blue, _]| [red, green, blue].map(|light| light.to_f32().max(0.0)))
        .collect();
    // Charts in dark photos have less contrast otherwise.
    let mut lights: Vec<f32> = pixels.iter().step_by(17).map(|color| color[1]).collect();
    lights.sort_by(f32::total_cmp);
    let bright = lights.get(lights.len() * 98 / 100).copied().unwrap_or(1.0);
    let scale = 0.8 / bright.max(1e-4);
    pixels
        .into_iter()
        .map(|color| color.map(|light| encode((light * scale).min(1.5))))
        .collect()
}

/// Areas that have one color and roughly the shape of a patch.
fn spots(image: &LinearImage, pixels: &[Rgb], noise: f32) -> Vec<Spot> {
    let (width, height) = (image.width() as usize, image.height() as usize);
    let differs = |a: usize, b: usize| (0..3).any(|i| (pixels[a][i] - pixels[b][i]).abs() > noise);

    // Pixels on edges belong to nothing.
    let mut is_free = vec![false; pixels.len()];
    for y in 1..height.saturating_sub(1) {
        for x in 1..width.saturating_sub(1) {
            let index = y * width + x;
            is_free[index] =
                !differs(index - 1, index + 1) && !differs(index - width, index + width);
        }
    }
    let mut spots = Vec::new();
    let mut open = Vec::new();
    for start in 0..pixels.len() {
        if !std::mem::take(&mut is_free[start]) {
            continue;
        }
        open.push(start);
        let (mut count, mut sums, mut squares) = (0usize, [0.0f64; 2], [0.0f64; 3]);
        while let Some(index) = open.pop() {
            let [x, y] = [(index % width) as f64, (index / width) as f64];
            count += 1;
            sums = [sums[0] + x, sums[1] + y];
            squares = [squares[0] + x * x, squares[1] + y * y, squares[2] + x * y];
            // The outermost pixels are never free, so all of these exist.
            for next in [index - 1, index + 1, index - width, index + width] {
                if std::mem::take(&mut is_free[next]) {
                    open.push(next);
                }
            }
        }
        if count >= SMALLEST_AREA && count < pixels.len() / 24 {
            spots.extend(spot(count as f64, sums, squares));
        }
    }
    spots
}

/// `None` if the shape is not similar to a square.
fn spot(count: f64, sums: [f64; 2], squares: [f64; 3]) -> Option<Spot> {
    let [x, y] = sums.map(|sum| sum / count);
    let [xx, yy, xy] = [
        squares[0] / count - x * x,
        squares[1] / count - y * y,
        squares[2] / count - x * y,
    ];
    let determinant = (xx * yy - xy * xy).max(0.0);
    // The area of a filled parallelogram with this spread. Others have holes or a dent.
    let filled = count / (12.0 * determinant.sqrt()).max(1e-6);
    // How long it is in comparison to its width, squared.
    let (half, rest) = ((xx + yy) / 2.0, ((xx - yy) / 2.0).hypot(xy));
    let is_square = half + rest < (half - rest) * 6.0;
    ((0.8..1.15).contains(&filled) && is_square).then_some(Spot {
        middle: [x as f32, y as f32],
        count: count as f32,
    })
}

fn step([ax, ay]: [f32; 2], [bx, by]: [f32; 2]) -> [f32; 2] {
    [bx - ax, by - ay]
}

fn length([x, y]: [f32; 2]) -> f32 {
    x.hypot(y)
}

fn is_similar(a: &Spot, b: &Spot) -> bool {
    a.count < b.count * 2.5 && b.count < a.count * 2.5
}

/// Pairs of steps from a spot to its neighbors that could be those of a grid.
fn directions(spots: &[Spot], start: usize) -> Vec<[[f32; 2]; 2]> {
    let first = &spots[start];
    let side = first.count.sqrt();
    let mut near: Vec<_> = spots
        .iter()
        .enumerate()
        .filter(|(index, spot)| *index != start && is_similar(spot, first))
        .map(|(_, spot)| step(first.middle, spot.middle))
        .filter(|step| (side * 0.9..side * 2.5).contains(&length(*step)))
        .collect();
    near.sort_by(|a, b| length(*a).total_cmp(&length(*b)));
    near.truncate(6);
    let mut pairs = Vec::new();
    for (index, a) in near.iter().enumerate() {
        for b in &near[index + 1..] {
            // The sine of the angle between them, positive if `b` is clockwise from `a`.
            let sine = (a[0] * b[1] - a[1] * b[0]) / (length(*a) * length(*b));
            let ratio = length(*b) / length(*a);
            if sine.abs() > 0.75 && ratio < 1.7 {
                pairs.push(if sine > 0.0 { [*a, *b] } else { [*b, *a] });
            }
        }
    }
    pairs
}

/// Follow a grid from spot to spot, which works in spite of perspective.
fn grow(spots: &[Spot], start: usize, steps: [[f32; 2]; 2]) -> HashMap<Cell, usize> {
    /// How far a spot can be from where it is expected.
    const TOLERANCE: f32 = 0.22;

    let mut grid = HashMap::from([([0, 0], start)]);
    let mut is_used = vec![false; spots.len()];
    is_used[start] = true;
    let mut open = VecDeque::from([([0i32; 2], start, steps)]);
    while let Some((cell, from, steps)) = open.pop_front() {
        for (axis, sign) in [(0, 1), (0, -1), (1, 1), (1, -1i32)] {
            let mut next: Cell = cell;
            next[axis] += sign;
            // A larger grid is not this chart.
            if grid.contains_key(&next) || next[axis].abs() > COLUMNS as i32 * 2 {
                continue;
            }
            let sign = sign as f32;
            let expected: [f32; 2] =
                std::array::from_fn(|i| spots[from].middle[i] + steps[axis][i] * sign);
            let reach = length(steps[axis]) * TOLERANCE;
            let nearest = spots
                .iter()
                .enumerate()
                .filter(|(index, spot)| !is_used[*index] && is_similar(spot, &spots[from]))
                .map(|(index, spot)| (length(step(expected, spot.middle)), index))
                .filter(|(distance, _)| *distance < reach)
                .min_by(|a, b| a.0.total_cmp(&b.0));
            let Some((_, found)) = nearest else { continue };
            let mut steps = steps;
            steps[axis] = step(spots[from].middle, spots[found].middle).map(|side| side * sign);
            is_used[found] = true;
            grid.insert(next, found);
            open.push_back((next, found, steps));
        }
    }
    grid
}

/// Every part of the grid that could be the chart, in every direction, with the difference of its
/// colors.
fn candidates(
    image: &LinearImage,
    spots: &[Spot],
    grid: &HashMap<Cell, usize>,
    size: [f32; 2],
    reference: &[Rgb; COUNT],
) -> Vec<(f32, ChartArea)> {
    let (columns, rows) = (COLUMNS as i32, ROWS as i32);
    let range = |axis: usize| {
        let cells = || grid.keys().map(|cell| cell[axis]);
        // A row or column at the edge can be missing.
        let first = cells().min().unwrap_or(0) - columns;
        first..=cells().max().unwrap_or(0) + 1
    };
    let mut result = Vec::new();
    for turn in 0..4 {
        for left in range(0) {
            for top in range(1) {
                // From the chart to the grid.
                let cell = |index: usize| {
                    let [x, y] = [(index % COLUMNS) as i32, (index / COLUMNS) as i32];
                    let [x, y] = match turn {
                        0 => [x, y],
                        1 => [rows - 1 - y, x],
                        2 => [columns - 1 - x, rows - 1 - y],
                        _ => [y, columns - 1 - x],
                    };
                    [left + x, top + y]
                };
                let found = || (0..COUNT).filter_map(|i| Some((i, *grid.get(&cell(i))?)));
                if found().count() < FEWEST_PATCHES {
                    continue;
                }
                let points = found().map(|(index, spot)| {
                    let middle = spots[spot].middle;
                    // The middle of a pixel is half a pixel after its start.
                    let place = [0, 1].map(|axis| (middle[axis] + 0.5) / size[axis]);
                    (center(index), place)
                });
                let Some(places) = Places::fit(points) else {
                    continue;
                };
                let Some(colors) = colors(image, &places) else {
                    continue;
                };
                result.push((difference(&colors, reference), places.area()));
            }
        }
    }
    result
}

/// The colors in the middle of all patches. `None` if one is outside of the photo.
fn colors(image: &LinearImage, places: &Places) -> Option<[Rgb; COUNT]> {
    let (width, height) = image.dimensions();
    let mut colors = [[0.0; 3]; COUNT];
    for (index, color) in colors.iter_mut().enumerate() {
        let [x, y] = center(index);
        for [dx, dy] in [
            [0.0, 0.0],
            [-0.15, 0.0],
            [0.15, 0.0],
            [0.0, -0.15],
            [0.0, 0.15],
        ] {
            let [x, y] = places.at([x + dx, y + dy]);
            if !(0.0..1.0).contains(&x) || !(0.0..1.0).contains(&y) {
                return None;
            }
            let pixel = image.get((x * width as f32) as u32, (y * height as f32) as u32);
            *color = std::array::from_fn(|i| color[i] + pixel[i] / 5.0);
        }
    }
    Some(colors)
}
