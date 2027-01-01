//! Limits brush strokes to the side of an edge on which they start, without a trained model.
//!
//! An edge is where the unedited photo changes more than a limit within a few pixels. Starting at
//! the first point of a stroke, a region grows through everything that the brush covers, but never
//! over the top of an edge, as water that does not get over a mountain ridge. So it ends where
//! the change is strongest, also if the edge is blurred.

use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::ops::Range;

use lumenark_core::{BrushStroke, LensCorrection, MaskImage, Repair};

use crate::brush::split;
use crate::color::encode;
use crate::cpu::mask::{MaskInput, brush_strength};
use crate::error::ImageError;
use crate::linear_image::LinearImage;
use crate::parallel::for_each_row;
use crate::renderer::Photo;
use crate::subject::blur;

/// Longer side of the region.
const SIDE: u32 = 2048;
/// Change from black to white is 1.0. These are the limits at the ends of the setting.
const WEAKEST_EDGE: f32 = 0.03;
const STRONGEST_EDGE: f32 = 0.6;
/// How far the photo is blurred to find edges, in pixels of a photo with [`SIDE`]. Strokes that start on a texture, such as the
/// grain of wood, use a stronger one, in which the texture is gone but the object is not.
const BLURS: [usize; 3] = [0, 4, 10];
/// The changes around the start must be weaker than this part of the limit. Otherwise, they are
/// texture.
const CALM: f32 = 0.5;
/// In a texture that no blur removes, edges must exceed it this often.
const ABOVE_TEXTURE: f32 = 1.3;
/// But never more than this part of the limit, so that clear edges stop every stroke.
const HIGHEST_LIMIT: f32 = 1.5;
/// A weaker edge counts if it continues a strong one, so that the region does not leak through gaps.
const CONTINUED: f32 = 0.5;
/// Side of the square around the start that shows the texture, in pixels of a photo with [`SIDE`].
const TEXTURE_SIDE: usize = 61;
/// Farthest distance from the foot of an edge to its top, in pixels and without the blur.
const LONGEST_CLIMB: usize = 5;
/// How much higher a pixel must be to be closer to the top of an edge.
const HIGHER: f32 = 1.01;
const HIGHER_IF_BLURRED: f32 = 1.0005;
/// Distance over which the region ends at an edge with the highest softness, as a part of the
/// width.
const SOFTEST: f32 = 0.02;
/// Areas inside the region with fewer pixels are noise and not an object.
const SPECK: usize = 40;

/// How strongly brightness and color change at each place of a photo.
pub struct EdgeMap {
    width: usize,
    height: usize,
    /// One for each of [`BLURS`], with its size in this photo.
    changes: [(usize, Vec<f32>); BLURS.len()],
    texture_side: usize,
}

/// Where a region ends.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EdgeLimits {
    /// How strong an edge must be, from 0.0 to 1.0.
    pub edge_strength: f32,
    /// How gradually the region ends there, from 0.0 to 1.0.
    pub softness: f32,
}

/// A part of the map that contains a stroke.
struct Window {
    columns: Range<usize>,
    rows: Range<usize>,
}

impl Window {
    fn width(&self) -> usize {
        self.columns.len()
    }

    fn len(&self) -> usize {
        self.columns.len() * self.rows.len()
    }

    /// The pixels next to one of them, without those beyond the sides.
    fn neighbors(&self, index: usize) -> impl Iterator<Item = usize> + use<> {
        let (width, length) = (self.width(), self.len());
        let column = index % width;
        [
            (column > 0).then(|| index - 1),
            (column + 1 < width).then(|| index + 1),
            index.checked_sub(width),
            Some(index + width).filter(|below| *below < length),
        ]
        .into_iter()
        .flatten()
    }
}

impl Photo {
    /// Find the edges of the photo with a corrected lens and repairs, but without other edits. This
    /// is slow.
    pub fn edge_map(
        &self,
        lens: &LensCorrection,
        repairs: &[Repair],
    ) -> Result<EdgeMap, ImageError> {
        Ok(EdgeMap::new(&self.corrected(lens, repairs, SIDE)?))
    }
}

impl EdgeMap {
    fn new(image: &LinearImage) -> Self {
        let (width, height) = (image.width() as usize, image.height() as usize);
        let seen = image
            .pixels()
            .iter()
            .map(|pixel| [0, 1, 2].map(|channel| encode(pixel[channel].to_f32().clamp(0.0, 1.0))));
        let seen: Vec<[f32; 3]> = seen.collect();
        let at = |x: usize, y: usize| seen[y.min(height - 1) * width + x.min(width - 1)];

        // A little smoother, so that noise is no edge.
        let mut smooth = vec![[0.0; 3]; seen.len()];
        for_each_row(&mut smooth, width as u32, |y, row, _: &mut ()| {
            let y = y as usize;
            for (x, pixel) in row.iter_mut().enumerate() {
                for (line, down) in [(y.saturating_sub(1), 1.0), (y, 2.0), (y + 1, 1.0)] {
                    for (column, across) in [(x.saturating_sub(1), 1.0), (x, 2.0), (x + 1, 1.0)] {
                        let color = at(column, line);
                        for channel in 0..3 {
                            pixel[channel] += color[channel] * down * across / 16.0;
                        }
                    }
                }
            }
        });
        // In small photos, the same would hide more of the edges.
        let scale = width.max(height) as f32 / SIDE as f32;
        let scaled = |side: usize| ((side as f32 * scale).round() as usize).max(side.min(1));
        let changes = BLURS.map(|radius| {
            let radius = scaled(radius);
            let changes = if radius == 0 {
                changes(&smooth, width, 1)
            } else {
                changes(&blurred(&smooth, width, radius), width, radius + 1)
            };
            (radius, changes)
        });
        Self {
            width,
            height,
            changes,
            texture_side: scaled(TEXTURE_SIDE),
        }
    }

    /// How many values a mask for this photo has.
    pub fn len(&self) -> usize {
        self.width * self.height
    }

    /// Whether there is no photo.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Add a stroke to `painted`, or remove it, up to the edges around its start. `painted` has a
    /// strength for each place of the photo, in rows from top to bottom.
    pub fn paint(&self, painted: &mut [f32], stroke: &BrushStroke, limits: EdgeLimits) {
        let Some(window) = self.window(stroke) else {
            return;
        };
        let covered = self.covered(stroke, &window);
        let Some(start) = self.start(stroke, &window, &covered) else {
            return;
        };
        let reached = self.grow(&window, &covered, start, limits.edge_strength);
        let part = soften(&window, &covered, &reached, limits.softness, self.width);

        for (line, row) in window.rows.clone().enumerate() {
            let row = &mut painted[row * self.width..][window.columns.clone()];
            let from = line * window.width();
            let amounts = covered[from..].iter().zip(&part[from..]);
            for (value, (covered, part)) in row.iter_mut().zip(amounts) {
                let amount = covered * part;
                *value = if stroke.erase {
                    *value * (1.0 - amount)
                } else {
                    value.max(amount)
                };
            }
        }
    }

    /// The mask with these strengths.
    pub fn mask(&self, painted: &[f32]) -> Option<MaskImage> {
        let values = painted.iter().map(|value| (value * 255.0).round() as u8);
        MaskImage::new(self.width as u32, self.height as u32, values.collect())
    }

    /// The pixels that a stroke can cover. `None` if it is beside the photo.
    fn window(&self, stroke: &BrushStroke) -> Option<Window> {
        let radius = stroke.radius * self.width as f32;
        let range = |axis: usize, side: usize| {
            let places = stroke.points.iter().map(|point| point[axis] * side as f32);
            let (low, high) = places.fold((f32::MAX, f32::MIN), |(low, high), place| {
                (low.min(place), high.max(place))
            });
            // Casting turns negative values into 0.
            let end = ((high + radius).ceil() as usize).min(side);
            (low - radius).floor() as usize..end
        };
        let (columns, rows) = (range(0, self.width), range(1, self.height));
        (!columns.is_empty() && !rows.is_empty()).then_some(Window { columns, rows })
    }

    /// The strength of the round brush.
    fn covered(&self, stroke: &BrushStroke, window: &Window) -> Vec<f32> {
        let pieces = split(&BrushStroke {
            erase: false,
            builds_up: false,
            ..stroke.clone()
        });
        let mut covered = vec![0.0; window.len()];
        for_each_row(&mut covered, window.width() as u32, |y, row, _: &mut ()| {
            let y = (window.rows.start + y as usize) as f32 + 0.5;
            for (x, value) in window.columns.clone().zip(row) {
                let input = MaskInput {
                    position: [x as f32 + 0.5, y],
                    image_size: [self.width as f32, self.height as f32],
                    original: [0.0; 3],
                };
                *value = brush_strength(&pieces, 0.0, input);
            }
        });
        covered
    }

    /// The pixel below the middle of the brush where it first painted something. Pens can start
    /// without any pressure. If the middle stayed beside the photo, it is the closest painted pixel.
    fn start(&self, stroke: &BrushStroke, window: &Window, covered: &[f32]) -> Option<usize> {
        let size = [self.width, self.height];
        let is_inside = |point: &&[f32; 2]| point.iter().all(|v| (0.0..1.0).contains(v));
        let middles = stroke.points.iter().filter(is_inside).filter_map(|point| {
            let [x, y] = [0, 1].map(|axis| (point[axis] * size[axis] as f32) as usize);
            let column = x.checked_sub(window.columns.start)?;
            let row = y.checked_sub(window.rows.start)?;
            (column < window.width()).then_some(row * window.width() + column)
        });
        let is_painted = |index: &usize| covered.get(*index).is_some_and(|c| *c > 0.0);
        if let Some(index) = middles.into_iter().find(is_painted) {
            return Some(index);
        }
        let first = stroke.points.first()?;
        let distance = |index: &usize| {
            let x = (window.columns.start + index % window.width()) as f32 + 0.5;
            let y = (window.rows.start + index / window.width()) as f32 + 0.5;
            (x - first[0] * size[0] as f32).hypot(y - first[1] * size[1] as f32)
        };
        let painted = (0..covered.len()).filter(is_painted);
        painted.min_by(|a, b| distance(a).total_cmp(&distance(b)))
    }

    /// The covered pixels that belong to the same area as `start`.
    fn grow(
        &self,
        window: &Window,
        covered: &[f32],
        start: usize,
        edge_strength: f32,
    ) -> Vec<bool> {
        let limit = WEAKEST_EDGE * (STRONGEST_EDGE / WEAKEST_EDGE).powf(edge_strength);
        let levels = self.changes.iter().map(|(blur, changes)| {
            let rows = window.rows.clone();
            let rows = rows.flat_map(|row| &changes[row * self.width..][window.columns.clone()]);
            let changes: Vec<_> = rows.copied().collect();
            let texture = texture(window, covered, &changes, start, self.texture_side);
            (*blur, changes, texture)
        });
        let mut chosen = None;
        for level in levels {
            let is_calm = level.2 < limit * CALM;
            chosen = Some(level);
            if is_calm {
                break;
            }
        }
        let Some((blur, changes, texture)) = chosen else {
            return Vec::new();
        };
        let continued = (limit * CONTINUED).max(texture.min(limit));
        let limit = (texture * ABOVE_TEXTURE).clamp(limit, limit * HIGHEST_LIMIT);
        let is_edge = edges(window, &changes, limit, continued);
        reach(window, covered, &changes, &is_edge, start, blur)
    }
}

/// Everything that can be reached from `start` without getting over an edge.
fn reach(
    window: &Window,
    covered: &[f32],
    changes: &[f32],
    is_edge: &[bool],
    start: usize,
    blur: usize,
) -> Vec<bool> {
    let mut reached = vec![false; covered.len()];

    // The user can start on an edge, which belongs to neither side.
    let mut front = vec![start];
    if is_edge[start] {
        front.extend(beside_edge(window, covered, changes, is_edge, start));
    }
    for index in &front {
        reached[*index] = true;
    }
    let mut foot = Vec::new();
    while let Some(index) = front.pop() {
        foot.push(index);
        for next in window.neighbors(index) {
            if covered[next] > 0.0 && !reached[next] && !is_edge[next] {
                reached[next] = true;
                front.push(next);
            }
        }
    }
    // Up to the top of the edges from this side. The two sides of a sharp edge are equally high, apart
    // from rounding, so each keeps its own.
    let higher_by = if blur == 0 { HIGHER } else { HIGHER_IF_BLURRED };
    for _ in 0..LONGEST_CLIMB + 2 * blur {
        let mut higher = Vec::new();
        for index in foot {
            for next in window.neighbors(index) {
                if covered[next] > 0.0
                    && !reached[next]
                    && changes[next] > changes[index] * higher_by
                {
                    reached[next] = true;
                    higher.push(next);
                }
            }
        }
        foot = higher;
    }
    fill_specks(window, covered, &mut reached);
    reached
}

fn blurred(colors: &[[f32; 3]], width: usize, radius: usize) -> Vec<[f32; 3]> {
    let channels = [0, 1, 2].map(|channel| {
        let values: Vec<_> = colors.iter().map(|color| color[channel]).collect();
        blur(&blur(&values, width, radius), width, radius)
    });
    let pixels = 0..colors.len();
    pixels.map(|i| [0, 1, 2].map(|c| channels[c][i])).collect()
}

/// How much the color changes around each pixel, up to `distance` from it.
fn changes(colors: &[[f32; 3]], width: usize, distance: usize) -> Vec<f32> {
    let height = colors.len() / width.max(1);
    let at = |x: usize, y: usize| colors[y.min(height - 1) * width + x.min(width - 1)];
    let mut changes = vec![0.0; colors.len()];
    for_each_row(&mut changes, width as u32, |y, row, _: &mut ()| {
        let y = y as usize;
        for (x, change) in row.iter_mut().enumerate() {
            let (left, right) = (at(x.saturating_sub(distance), y), at(x + distance, y));
            let (above, below) = (at(x, y.saturating_sub(distance)), at(x, y + distance));
            let squares = (0..3).map(|channel| {
                let across = right[channel] - left[channel];
                let down = below[channel] - above[channel];
                across * across + down * down
            });
            *change = (squares.sum::<f32>() / 3.0).sqrt();
        }
    });
    changes
}

/// Most changes around the start are weaker than this.
fn texture(window: &Window, covered: &[f32], changes: &[f32], start: usize, side: usize) -> f32 {
    const MOST: f32 = 0.8;

    let (row, column) = (start / window.width(), start % window.width());
    let around =
        |place: usize, end: usize| place.saturating_sub(side / 2)..(place + side / 2 + 1).min(end);
    let rows = around(row, window.rows.len());
    let indexes = rows.flat_map(|row| {
        around(column, window.width()).map(move |column| row * window.width() + column)
    });
    let mut near: Vec<_> = indexes
        .filter(|index| covered[*index] > 0.0)
        .map(|index| changes[index])
        .collect();
    let most = (near.len() as f32 * MOST) as usize;
    near.sort_by(f32::total_cmp);
    near.get(most).copied().unwrap_or(0.0)
}

/// Strong edges, and weaker ones that continue them.
fn edges(window: &Window, changes: &[f32], limit: f32, continued: f32) -> Vec<bool> {
    let mut is_edge: Vec<_> = changes.iter().map(|change| *change >= limit).collect();
    let mut front: Vec<_> = (0..changes.len()).filter(|index| is_edge[*index]).collect();
    while let Some(index) = front.pop() {
        for next in window.neighbors(index) {
            if !is_edge[next] && changes[next] >= continued {
                is_edge[next] = true;
                front.push(next);
            }
        }
    }
    is_edge
}

/// The pixel without an edge on the same side as `start`: the one with the lowest edges on the way,
/// and of those the closest. `None` if each way goes over an edge that is clearly higher than
/// `start`.
fn beside_edge(
    window: &Window,
    covered: &[f32],
    changes: &[f32],
    is_edge: &[bool],
    start: usize,
) -> Option<usize> {
    /// How much higher an edge can be that the user started on, and not beside.
    const SAME_EDGE: f32 = 1.5;

    // The highest edge so far, the number of steps, and the pixel. `total_cmp` orders like these bits,
    // because no change is negative.
    let mut front = BinaryHeap::from([Reverse((changes[start].to_bits(), 0_u32, start))]);
    let mut seen = vec![false; covered.len()];
    seen[start] = true;
    let highest = changes[start] * SAME_EDGE;
    while let Some(Reverse((height, steps, index))) = front.pop() {
        if !is_edge[index] {
            return Some(index);
        }
        for next in window.neighbors(index) {
            if covered[next] > 0.0 && !seen[next] && changes[next] <= highest {
                seen[next] = true;
                let height = height.max(changes[next].to_bits());
                front.push(Reverse((height, steps + 1, next)));
            }
        }
    }
    None
}

/// Select tiny areas inside the region as well.
fn fill_specks(window: &Window, covered: &[f32], reached: &mut [bool]) {
    let mut seen = reached.to_vec();
    for start in 0..covered.len() {
        if seen[start] || covered[start] <= 0.0 {
            continue;
        }
        seen[start] = true;
        let mut area = vec![start];
        let mut is_inside = true;
        let mut done = 0;
        while let Some(index) = area.get(done).copied() {
            done += 1;
            let mut count = 0;
            for next in window.neighbors(index) {
                count += 1;
                if covered[next] <= 0.0 {
                    is_inside = false;
                } else if !seen[next] {
                    seen[next] = true;
                    area.push(next);
                }
            }
            is_inside &= count == 4;
        }
        if is_inside && area.len() < SPECK {
            for index in area {
                reached[index] = true;
            }
        }
    }
}

/// How much of the brush stays at each pixel, so that the region has no steps at edges.
fn soften(
    window: &Window,
    covered: &[f32],
    reached: &[bool],
    softness: f32,
    photo_width: usize,
) -> Vec<f32> {
    /// Makes the transition at a straight edge as narrow as possible. Only corners and diagonal
    /// lines get values between.
    const NARROW: f32 = 3.0;

    // What the brush does not cover does not count, so the round shape stays as it is.
    let is_covered: Vec<_> = covered
        .iter()
        .map(|c| f32::from(u8::from(*c > 0.0)))
        .collect();
    let blocked = is_covered.iter().zip(reached);
    let blocked: Vec<_> = blocked
        .map(|(covered, reached)| if *reached { 0.0 } else { *covered })
        .collect();
    // The part of the covered pixels around each one that is on the other side.
    let blurred = |radius| {
        let twice = |values: &[f32]| {
            blur(
                &blur(values, window.width(), radius),
                window.width(),
                radius,
            )
        };
        let parts = twice(&blocked).into_iter().zip(twice(&is_covered));
        let part = |(blocked, covered): (f32, f32)| blocked / covered.max(f32::EPSILON);
        parts.map(part).collect::<Vec<_>>()
    };
    let narrow = blurred(1).into_iter();
    let mut part: Vec<_> = narrow
        .map(|blocked| (0.5 + (0.5 - blocked) * NARROW).clamp(0.0, 1.0))
        .collect();
    let radius = (softness * SOFTEST * photo_width as f32).round() as usize;
    if radius > 0 {
        // Nothing of the edge at its top, and all of it at this distance on the selected side.
        for (part, blocked) in part.iter_mut().zip(blurred(radius)) {
            *part = part.min((1.0 - 2.0 * blocked).max(0.0));
        }
    }
    part
}

#[cfg(test)]
mod tests {
    use image::{Rgba, RgbaImage};

    use super::*;

    const LIMITS: EdgeLimits = EdgeLimits {
        edge_strength: 0.5,
        softness: 0.0,
    };

    /// 200×100 pixels with a horizontal line between two greys at row 50.
    fn map(above: u8, below: u8) -> EdgeMap {
        map_of(|_, y| if y < 50 { above } else { below })
    }

    fn map_of(grey: impl Fn(u32, u32) -> u8) -> EdgeMap {
        let image = RgbaImage::from_fn(200, 100, |x, y| {
            let grey = grey(x, y);
            Rgba([grey, grey, grey, 255])
        });
        EdgeMap::new(&image.into())
    }

    fn stroke(points: Vec<[f32; 2]>) -> BrushStroke {
        BrushStroke {
            points,
            radius: 0.1,
            hardness: 0.5,
            strength: 1.0,
            erase: false,
            builds_up: false,
            sizes: Vec::new(),
            strengths: Vec::new(),
        }
    }

    fn painted(map: &EdgeMap, stroke: &BrushStroke, limits: EdgeLimits) -> Vec<f32> {
        let mut painted = vec![0.0; map.len()];
        map.paint(&mut painted, stroke, limits);
        painted
    }

    /// What the round brush paints.
    fn round(map: &EdgeMap, stroke: &BrushStroke) -> Vec<f32> {
        let whole = Window {
            columns: 0..map.width,
            rows: 0..map.height,
        };
        map.covered(stroke, &whole)
    }

    #[test]
    fn test_region_stops_at_an_edge() {
        let map = map(220, 40);
        // From the sky over the roof line, and back.
        let stroke = stroke(vec![[0.3, 0.4], [0.5, 0.6], [0.7, 0.4]]);
        let painted = painted(&map, &stroke, LIMITS);
        let round = round(&map, &stroke);
        for (index, (value, round)) in painted.iter().zip(&round).enumerate() {
            let expected = if index / 200 < 50 { *round } else { 0.0 };
            assert!((value - expected).abs() < 0.01, "{index}: {value} {round}");
        }
        assert!(round[60 * 200 + 100] == 1.0, "the brush covers the roof");
    }

    #[test]
    fn test_region_starts_on_either_side() {
        let map = map(220, 40);
        let painted = painted(&map, &stroke(vec![[0.5, 0.6], [0.5, 0.4]]), LIMITS);
        assert_eq!(painted[60 * 200 + 100], 1.0);
        assert_eq!(painted[40 * 200 + 100], 0.0);
    }

    #[test]
    fn test_round_without_edges() {
        // A smooth gradient from black to white is no edge.
        let map = map_of(|x, _| (x * 255 / 199) as u8);
        for points in [
            vec![[0.5, 0.5]],
            vec![[0.1, 0.1], [0.9, 0.8]],
            vec![[-0.05, 0.5], [0.3, 0.5]],
            vec![[-0.05, 0.5]],
        ] {
            let stroke = stroke(points);
            assert_eq!(painted(&map, &stroke, LIMITS), round(&map, &stroke));
        }
    }

    #[test]
    fn test_lower_strength_stops_at_weaker_edges() {
        let map = map(140, 120);
        let below = |edge_strength| {
            let limits = EdgeLimits {
                edge_strength,
                ..LIMITS
            };
            painted(&map, &stroke(vec![[0.5, 0.45]]), limits)[55 * 200 + 100]
        };
        assert!(below(0.5) > 0.9);
        assert_eq!(below(0.0), 0.0);
    }

    #[test]
    fn test_blurred_edge_ends_at_its_middle() {
        // It is 6 pixels wide, around row 50.
        let map = map_of(|_, y| (220 - (y.clamp(47, 53) - 47) * 30) as u8);
        let painted = painted(&map, &stroke(vec![[0.5, 0.4]]), LIMITS);
        assert_eq!(painted[46 * 200 + 100], 1.0);
        assert_eq!(painted[54 * 200 + 100], 0.0);
    }

    #[test]
    fn test_no_leak_through_a_gap() {
        // The line is hardly visible in the middle.
        let map = map_of(|x, y| match (x, y) {
            (_, ..50) => 200,
            (98..102, _) => 176,
            _ => 130,
        });
        let painted = painted(&map, &stroke(vec![[0.5, 0.4]]), LIMITS);
        assert_eq!(painted[56 * 200 + 90], 0.0);
        assert_eq!(painted[56 * 200 + 100], 0.0);
    }

    #[test]
    fn test_softness_stays_on_this_side() {
        let map = map(220, 40);
        let limits = EdgeLimits {
            softness: 1.0,
            ..LIMITS
        };
        let painted = painted(&map, &stroke(vec![[0.5, 0.4]]), limits);
        let column = |row: usize| painted[row * 200 + 100];
        assert_eq!(column(40), 1.0);
        assert!(column(48) > 0.0 && column(48) < column(46));
        assert!((50..100).all(|row| column(row) == 0.0));
    }

    #[test]
    fn test_erase_up_to_the_edge() {
        let map = map(220, 40);
        let mut painted = vec![1.0; map.len()];
        let eraser = BrushStroke {
            erase: true,
            ..stroke(vec![[0.5, 0.45]])
        };
        map.paint(&mut painted, &eraser, LIMITS);
        assert_eq!(painted[45 * 200 + 100], 0.0);
        assert_eq!(painted[53 * 200 + 100], 1.0);
    }

    #[test]
    fn test_start_on_a_texture() {
        // Dark stripes in front of a bright sky, both as strong as an edge.
        let map = map_of(|x, y| match y {
            ..50 => 230,
            _ if x % 4 < 2 => 30,
            _ => 80,
        });
        let painted = painted(&map, &stroke(vec![[0.5, 0.62], [0.5, 0.4]]), LIMITS);
        assert!(painted[62 * 200 + 90..][..20].iter().all(|v| *v > 0.9));
        assert!(painted[40 * 200 + 90..][..20].iter().all(|v| *v < 0.1));
    }

    #[test]
    fn test_specks_are_filled_but_not_objects() {
        let spot = |side: u32| {
            map_of(move |x, y| {
                let is_spot = (100..100 + side).contains(&x) && (50..50 + side).contains(&y);
                if is_spot { 0 } else { 200 }
            })
        };
        let middle = |map: &EdgeMap, at: usize| {
            painted(map, &stroke(vec![[0.45, 0.5]]), LIMITS)[at * 200 + 100 + at - 50]
        };
        assert!(middle(&spot(2), 50) > 0.9);
        assert_eq!(middle(&spot(12), 56), 0.0);
    }

    /// Pens can report no pressure at first, which the round brush ignores as well.
    #[test]
    fn test_pen_starts_without_pressure() {
        let map = map(220, 40);
        let pen = BrushStroke {
            strengths: vec![0.0, 1.0, 1.0],
            ..stroke(vec![[0.2, 0.4], [0.3, 0.4], [0.5, 0.45]])
        };
        let painted = painted(&map, &pen, LIMITS);
        assert!(painted[45 * 200 + 100] > 0.9);
        assert_eq!(painted[53 * 200 + 100], 0.0);
    }

    #[test]
    fn test_strokes_beside_the_photo_do_nothing() {
        let map = map(220, 40);
        for points in [vec![], vec![[3.0, 0.5]], vec![[0.5, -0.5]]] {
            assert!(
                painted(&map, &stroke(points), LIMITS)
                    .iter()
                    .all(|v| *v == 0.0)
            );
        }
    }

    /// Blurring a small photo as much as a large one would hide the narrow beam below the start.
    #[test]
    fn test_narrow_object_in_a_small_photo() {
        let image = RgbaImage::from_fn(640, 400, |x, y| {
            // A beam with a pattern in front of the sky.
            let grey = match ((195..205).contains(&y), x % 6 < 3) {
                (false, _) => 200,
                (true, true) => 90,
                (true, false) => 130,
            };
            Rgba([grey, grey, grey, 255])
        });
        let map = EdgeMap::new(&image.into());
        let limits = EdgeLimits {
            edge_strength: 0.35,
            softness: 0.0,
        };
        let brush = |row: f32| BrushStroke {
            radius: 0.05,
            ..stroke(vec![[0.5, row / 400.0]])
        };
        let on_beam = painted(&map, &brush(200.0), limits);
        let beside_it = painted(&map, &brush(188.0), limits);
        for column in 315..325 {
            let at = |painted: &[f32], row: usize| painted[row * 640 + column];
            assert!(at(&on_beam, 200) > 0.9);
            assert!(at(&on_beam, 190) < 0.1 && at(&on_beam, 210) < 0.1);
            assert!(at(&beside_it, 188) > 0.9 && at(&beside_it, 200) < 0.1);
        }
    }

    /// With a low setting, a place on the roof can be an edge itself. The sky can be closer than the
    /// next plain part of the roof, but it is behind a higher edge.
    #[test]
    fn test_starts_on_weak_edges_stay_on_their_side() {
        let changes = [0.0, 0.4, 0.1, 0.1, 0.12, 0.1, 0.0];
        let is_edge = changes.map(|change| change > 0.05);
        let window = Window {
            columns: 0..changes.len(),
            rows: 0..1,
        };
        let beside =
            |covered: &[f32], start| beside_edge(&window, covered, &changes, &is_edge, start);
        assert_eq!(beside(&[1.0; 7], 2), Some(6));
        // The brush does not reach the plain part.
        assert_eq!(beside(&[1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.0], 2), None);
        // On the edge itself, both sides are possible.
        assert_eq!(beside(&[1.0; 7], 1), Some(0));
    }
}
