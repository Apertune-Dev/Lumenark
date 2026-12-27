//! Replaces small areas of a photo with other parts of it (ADR-024), or removes red eyes there
//! (ADR-052).
//!
//! The result is a patch for each repair. Renderers put these into their copy of the photo,
//! so all edits work as if the photo had always looked like this.

use std::sync::Arc;

use half::f16;
use lumenark_core::{Repair, RepairKind};

use crate::color::{Rgb, SRGB_FROM_WIDE, WIDE_FROM_SRGB, decode, encode, multiply, wide_luminance};
use crate::error::ImageError;
use crate::linear_image::LinearImage;
use crate::parallel::for_each_part;
use crate::red_eye::without_red;

/// Width of the border that is compared with the replacement, as part of the radius.
const BORDER: f32 = 0.3;
/// Cells per radius when calculating the difference in color.
const CELLS: f32 = 8.0;

/// A rectangle of pixels. `end` is outside.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Area {
    pub start: [u32; 2],
    pub end: [u32; 2],
}

impl Area {
    pub fn whole((width, height): (u32, u32)) -> Self {
        Self {
            start: [0, 0],
            end: [width, height],
        }
    }

    pub fn size(&self) -> [u32; 2] {
        [0, 1].map(|axis| self.end[axis] - self.start[axis])
    }

    /// The common part. `None` if there is none.
    pub fn intersection(&self, other: &Self) -> Option<Self> {
        let start = [0, 1].map(|axis| self.start[axis].max(other.start[axis]));
        let end = [0, 1].map(|axis| self.end[axis].min(other.end[axis]));
        (start[0] < end[0] && start[1] < end[1]).then_some(Self { start, end })
    }

    /// The part of an image with half the size that depends on this area.
    pub fn halved(&self, (width, height): (u32, u32)) -> Self {
        let size = [width, height];
        let last = |axis: usize| (self.end[axis] - 1) / 2;
        Self {
            start: [0, 1].map(|axis| (self.start[axis] / 2).min(size[axis] - 1)),
            end: [0, 1].map(|axis| last(axis).min(size[axis] - 1) + 1),
        }
    }

    /// Move by a number of pixels, which can be negative, and cut off what is outside of
    /// `limits`.
    fn moved(&self, by: [i64; 2], limits: &Self) -> Option<Self> {
        let moved = |position: [u32; 2]| {
            [0, 1].map(|axis| (i64::from(position[axis]) + by[axis]).max(0) as u32)
        };
        let moved = Self {
            start: moved(self.start),
            end: moved(self.end),
        };
        moved.intersection(limits)
    }

    /// All pixels, row by row.
    fn positions(&self) -> impl Iterator<Item = [u32; 2]> + use<> {
        let Self { start, end } = *self;
        (start[1]..end[1]).flat_map(move |y| (start[0]..end[0]).map(move |x| [x, y]))
    }

    /// Pixels at a regular distance. Neighboring areas continue the same pattern.
    fn every(&self, step: u32) -> impl Iterator<Item = [u32; 2]> + use<> {
        let Self { start, end } = *self;
        let [left, top] = start.map(|side| side.next_multiple_of(step));
        let across = move || (left..end[0]).step_by(step as usize);
        (top..end[1])
            .step_by(step as usize)
            .flat_map(move |y| across().map(move |x| [x, y]))
    }

    fn contains(&self, x: u32, y: u32) -> bool {
        (self.start[0]..self.end[0]).contains(&x) && (self.start[1]..self.end[1]).contains(&y)
    }
}

/// New content for a part of a photo.
#[derive(Clone, PartialEq)]
pub struct Patch {
    pub area: Area,
    image: LinearImage,
}

/// A photo with patches on top. The last one is the uppermost.
pub struct Patched<'a> {
    photo: &'a LinearImage,
    patches: Vec<&'a Patch>,
}

impl<'a> Patched<'a> {
    /// `area` is the only part that can be read.
    pub fn new(photo: &'a LinearImage, patches: &'a [Arc<Patch>], area: &Area) -> Self {
        let is_near = |patch: &&Patch| patch.area.intersection(area).is_some();
        Self {
            photo,
            patches: patches.iter().map(Arc::as_ref).filter(is_near).collect(),
        }
    }

    fn get(&self, x: u32, y: u32) -> [f32; 4] {
        for patch in self.patches.iter().rev() {
            if patch.area.contains(x, y) {
                let [left, top] = patch.area.start;
                return patch.image.get(x - left, y - top);
            }
        }
        self.photo.get(x, y)
    }

    /// The encoded color with the primaries of Rec. 2020.
    fn encoded(&self, x: u32, y: u32) -> Rgb {
        let [red, green, blue, _] = self.get(x, y);
        multiply(&WIDE_FROM_SRGB, [red, green, blue]).map(encode)
    }

    /// Copy a part of the result.
    pub fn copy(&self, area: &Area) -> LinearImage {
        let [width, height] = area.size();
        let mut copy = LinearImage::new(width, height);
        copy.for_each_row(|y, row, _: &mut ()| {
            for (x, pixel) in (0..).zip(row) {
                *pixel = self
                    .get(area.start[0] + x, area.start[1] + y)
                    .map(f16::from_f32);
            }
        });
        copy
    }
}

/// Where two lists of patches can differ. Areas can overlap.
pub fn changed_areas(before: &[Arc<Patch>], after: &[Arc<Patch>]) -> Vec<Area> {
    let missing = |from: &[Arc<Patch>], other: &[Arc<Patch>]| -> Vec<Area> {
        from.iter()
            .filter(|patch| !other.iter().any(|other| Arc::ptr_eq(patch, other)))
            .map(|patch| patch.area)
            .collect()
    };
    let mut areas = missing(before, after);
    areas.extend(missing(after, before));
    areas
}

/// The patches of the latest repairs, so that only changed ones are calculated again.
#[derive(Default)]
pub struct PatchCache(Vec<(Repair, Vec<Arc<Patch>>)>);

impl PatchCache {
    /// The patches of the first `count` repairs. The others are calculated as well, because
    /// they are needed anyway.
    pub fn first_patches(
        &mut self,
        photo: &LinearImage,
        repairs: &[Repair],
        count: usize,
    ) -> Vec<Arc<Patch>> {
        self.patches(photo, repairs);
        let known = if repairs.is_empty() { &[] } else { &self.0[..] };
        let first = known.iter().take(count);
        first.flat_map(|(_, patches)| patches).cloned().collect()
    }

    /// The patches of all repairs, the uppermost last.
    pub fn patches(&mut self, photo: &LinearImage, repairs: &[Repair]) -> Vec<Arc<Patch>> {
        self.patches_detailed(photo, repairs).0
    }

    /// Compute a fresh strict stack and reject a repair that produced no patches.
    /// Patch pixels depend on the preceding stack, so callers may reuse the result
    /// only for a complete identical ordered repair slice, as `Photo` does.
    pub fn strict_patches(
        photo: &LinearImage,
        repairs: &[Repair],
    ) -> Result<Vec<Arc<Patch>>, ImageError> {
        let (patches, unrenderable) = Self::default().patches_detailed(photo, repairs);
        match unrenderable {
            Some(index) => Err(ImageError::UnrenderableRepair { index }),
            None => Ok(patches),
        }
    }

    /// Return all patches and the first repair index that produced none.
    fn patches_detailed(
        &mut self,
        photo: &LinearImage,
        repairs: &[Repair],
    ) -> (Vec<Arc<Patch>>, Option<usize>) {
        if repairs.is_empty() {
            // Often only for a moment, to compare.
            return (Vec::new(), None);
        }
        let before = std::mem::take(&mut self.0);
        // What later repairs could have used before, or can use now.
        let mut changed: Vec<Area> = before
            .iter()
            .filter(|(repair, _)| !repairs.contains(repair))
            .flat_map(|(_, patches)| patches.iter().map(|patch| patch.area))
            .collect();
        let mut all: Vec<Arc<Patch>> = Vec::new();
        let mut unrenderable = None;
        for (index, repair) in repairs.iter().enumerate() {
            let path = Path::new(repair, photo.dimensions());
            let reads = path.reads();
            let is_current = !changed
                .iter()
                .any(|area| reads.iter().any(|read| read.intersection(area).is_some()));
            let known = before.iter().find(|(other, _)| other == repair);
            let patches = match known {
                Some((_, patches)) if is_current => patches.clone(),
                _ => {
                    let patches = path.patches(photo, &all, repair);
                    changed.extend(patches.iter().map(|patch| patch.area));
                    patches
                }
            };
            if patches.is_empty() && unrenderable.is_none() {
                unrenderable = Some(index);
            }
            all.extend(patches.iter().cloned());
            self.0.push((repair.clone(), patches));
        }
        (all, unrenderable)
    }
}

/// A repair in pixels.
struct Path {
    points: Vec<[f32; 2]>,
    radius: f32,
    border: f32,
    offset: [i64; 2],
    whole: Area,
    /// Everything that is compared or replaced. `None` outside of the photo.
    area: Option<Area>,
}

/// A part of the area of a repair, so that long lines need no work for everything around
/// them.
struct Tile {
    area: Area,
    /// The parts of the path that can be close enough. They start at these points.
    pieces: Vec<usize>,
}

impl Path {
    fn new(repair: &Repair, size: (u32, u32)) -> Self {
        let sides = [size.0 as f32, size.1 as f32];
        let points: Vec<_> = repair
            .points
            .iter()
            .map(|point| [0, 1].map(|axis| point[axis] * sides[axis]))
            .collect();
        let radius = (repair.radius * sides[0]).max(1.0);
        let border = (BORDER * radius).max(2.0);
        let whole = Area::whole(size);
        let mut path = Self {
            // Whole pixels, so that nothing gets blurred.
            offset: [0, 1].map(|axis| (repair.offset[axis] * sides[axis]).round() as i64),
            points,
            radius,
            border,
            whole,
            area: None,
        };
        let [low, high] = path.bounds();
        let reach = radius + border + 1.0;
        let area = Area {
            start: low.map(|value| (value - reach).max(0.0) as u32),
            end: high.map(|value| (value + reach).max(0.0).ceil() as u32),
        };
        path.area = area.intersection(&whole);
        path
    }

    /// The smallest and the largest position of all points.
    fn bounds(&self) -> [[f32; 2]; 2] {
        let limit = |start: f32, choose: fn(f32, f32) -> f32| {
            [0, 1].map(|axis| {
                let values = self.points.iter().map(|point| point[axis]);
                values.fold(start, choose)
            })
        };
        [limit(f32::MAX, f32::min), limit(f32::MIN, f32::max)]
    }

    /// The areas that the patches depend on.
    fn reads(&self) -> Vec<Area> {
        let tiles = self.tiles(self.radius + self.border);
        let sources = tiles
            .iter()
            .filter_map(|tile| tile.area.moved(self.offset, &self.whole));
        tiles.iter().map(|tile| tile.area).chain(sources).collect()
    }

    fn source(&self) -> Option<Area> {
        self.area?.moved(self.offset, &self.whole)
    }

    fn pieces(&self) -> std::ops::Range<usize> {
        0..self.points.len().saturating_sub(1).max(1)
    }

    /// The parts of the area that are not farther from the path than `reach`.
    fn tiles(&self, reach: f32) -> Vec<Tile> {
        const SIZE: u32 = 128;

        let Some(area) = self.area else {
            return Vec::new();
        };
        let mut tiles = Vec::new();
        for y in (area.start[1]..area.end[1]).step_by(SIZE as usize) {
            for x in (area.start[0]..area.end[0]).step_by(SIZE as usize) {
                let tile = Area {
                    start: [x, y],
                    end: [(x + SIZE).min(area.end[0]), (y + SIZE).min(area.end[1])],
                };
                let sides = tile.size().map(|side| side as f32 / 2.0);
                let center = [x as f32 + sides[0], y as f32 + sides[1]];
                let reach = reach + sides[0].hypot(sides[1]);
                let pieces: Vec<_> = self
                    .pieces()
                    .filter(|piece| self.distance(&[*piece], center) < reach)
                    .collect();
                if !pieces.is_empty() {
                    tiles.push(Tile { area: tile, pieces });
                }
            }
        }
        tiles
    }

    /// How far a position is from some pieces of the path.
    fn distance(&self, pieces: &[usize], position: [f32; 2]) -> f32 {
        let mut closest = f32::MAX;
        for piece in pieces {
            let Some(start) = self.points.get(*piece) else {
                continue;
            };
            let end = self.points.get(piece + 1).unwrap_or(start);
            let path = [end[0] - start[0], end[1] - start[1]];
            let offset = [position[0] - start[0], position[1] - start[1]];
            let length_squared = path[0] * path[0] + path[1] * path[1];
            let along = if length_squared > 0.0 {
                ((offset[0] * path[0] + offset[1] * path[1]) / length_squared).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let away = [offset[0] - along * path[0], offset[1] - along * path[1]];
            closest = closest.min(away[0] * away[0] + away[1] * away[1]);
        }
        closest.sqrt()
    }

    /// The pixel that replaces another one. The border of the photo is repeated.
    fn replacement(&self, x: u32, y: u32) -> [u32; 2] {
        let position = [x, y];
        [0, 1].map(|axis| {
            let last = i64::from(self.whole.end[axis]) - 1;
            (i64::from(position[axis]) + self.offset[axis]).clamp(0, last) as u32
        })
    }

    /// The new content. `patches` are those of earlier repairs.
    fn patches(
        &self,
        photo: &LinearImage,
        patches: &[Arc<Patch>],
        repair: &Repair,
    ) -> Vec<Arc<Patch>> {
        let Some(area) = self.area else {
            return Vec::new();
        };
        let target = Patched::new(photo, patches, &area);
        // Without a source, the border of the photo is repeated.
        let source = Patched::new(photo, patches, &self.source().unwrap_or(self.whole));
        let difference = match repair.kind {
            RepairKind::Heal => Some(self.difference(&target, &source, &area)),
            RepairKind::Clone | RepairKind::RedEye => None,
        };
        let inner = self.radius * (1.0 - repair.softness.clamp(0.0, 1.0));
        let pixel = |tile: &Tile, x: u32, y: u32| {
            let before = target.get(x, y);
            let position = [x as f32 + 0.5, y as f32 + 0.5];
            let distance = self.distance(&tile.pieces, position);
            if distance >= self.radius {
                return before.map(f16::from_f32);
            }
            let mut strength = 1.0;
            if distance > inner {
                let t = (distance - inner) / (self.radius - inner);
                strength = 1.0 - t * t * (3.0 - 2.0 * t);
            }
            if repair.kind == RepairKind::RedEye {
                let [red, green, blue, alpha] = before;
                let old = [red, green, blue];
                let new = without_red(old);
                let [red, green, blue] =
                    std::array::from_fn(|i| old[i] + (new[i] - old[i]) * strength);
                return [red, green, blue, alpha].map(f16::from_f32);
            }
            let [source_x, source_y] = self.replacement(x, y);
            let mut color = source.encoded(source_x, source_y);
            if let Some(difference) = &difference {
                let add =
                    difference.at([0, 1].map(|axis| position[axis] - area.start[axis] as f32));
                color = std::array::from_fn(|i| (color[i] + add[i]).max(0.0));
            }
            if strength < 1.0 {
                let old = target.encoded(x, y);
                color = std::array::from_fn(|i| old[i] + (color[i] - old[i]) * strength);
            }
            let [red, green, blue] = multiply(&SRGB_FROM_WIDE, color.map(decode));
            [red, green, blue, before[3]].map(f16::from_f32)
        };
        let render = |tile: &Tile| {
            let area = tile.area;
            let pixels = area.positions().map(|[x, y]| pixel(tile, x, y)).collect();
            let [width, height] = area.size();
            let image = LinearImage::from_pixels(width, height, pixels)?;
            Some(Arc::new(Patch { area, image }))
        };
        for_each_part(&self.tiles(self.radius), |tiles| {
            tiles.iter().filter_map(render).collect::<Vec<_>>()
        })
        .concat()
    }

    /// How the color around the area differs from that around the source, continued
    /// smoothly to the inside.
    fn difference(&self, target: &Patched, source: &Patched, area: &Area) -> Grid {
        /// Limits the work for long lines.
        const MOST_CELLS: f32 = 1024.0;

        let longest = area.size()[0].max(area.size()[1]) as f32;
        let cell = (self.radius / CELLS).max(longest / MOST_CELLS).floor();
        let cell = cell.max(1.0);
        let size = area
            .size()
            .map(|side| (side as f32 / cell).ceil().max(1.0) as usize);
        // Enough for an average, however large the cells are.
        let step = (cell / 8.0).max(1.0) as u32;
        let mut grid = Grid::new(cell, size);
        let reach = self.radius + self.border;
        let parts = for_each_part(&self.tiles(reach), |tiles| {
            let mut found: Vec<(usize, Rgb)> = Vec::new();
            for tile in tiles {
                for [x, y] in tile.area.every(step) {
                    let position = [x as f32 + 0.5, y as f32 + 0.5];
                    let distance = self.distance(&tile.pieces, position);
                    if distance < self.radius || distance >= reach {
                        continue;
                    }
                    let [source_x, source_y] = self.replacement(x, y);
                    let (new, old) = (target.encoded(x, y), source.encoded(source_x, source_y));
                    let place = [x - area.start[0], y - area.start[1]]
                        .map(|position| (position as f32 / cell) as usize);
                    let difference = std::array::from_fn(|i| new[i] - old[i]);
                    found.push((place[1] * size[0] + place[0], difference));
                }
            }
            found
        });
        for (index, [red, green, blue]) in parts.into_iter().flatten() {
            let sum = &mut grid.cells[index];
            for (sum, value) in sum.iter_mut().zip([red, green, blue, 1.0]) {
                *sum += value;
            }
        }
        grid.fill();
        grid
    }
}

/// Values for squares of pixels.
struct Grid {
    cell: f32,
    size: [usize; 2],
    /// The sum of values, and how many there are.
    cells: Vec<[f32; 4]>,
}

impl Grid {
    fn new(cell: f32, size: [usize; 2]) -> Self {
        Self {
            cell,
            size,
            cells: vec![[0.0; 4]; size[0] * size[1]],
        }
    }

    /// Turn sums into averages, and fill the cells without values from those around them.
    fn fill(&mut self) {
        /// Makes the result as smooth as a soap film between the known values.
        const SMOOTHINGS: usize = 40;

        let is_known: Vec<bool> = self.cells.iter().map(|cell| cell[3] > 0.0).collect();
        self.fill_from_coarser();
        let [width, height] = self.size;
        for _ in 0..SMOOTHINGS {
            for y in 0..height {
                for x in 0..width {
                    let index = y * width + x;
                    if is_known[index] {
                        continue;
                    }
                    let near = [
                        self.cells[index - usize::from(x > 0)],
                        self.cells[index + usize::from(x + 1 < width)],
                        self.cells[if y > 0 { index - width } else { index }],
                        self.cells[if y + 1 < height { index + width } else { index }],
                    ];
                    self.cells[index] =
                        std::array::from_fn(|i| near.iter().map(|cell| cell[i]).sum::<f32>() / 4.0);
                }
            }
        }
    }

    fn fill_from_coarser(&mut self) {
        let [width, height] = self.size;
        if width > 1 || height > 1 {
            let mut coarse = Self::new(2.0, [width.div_ceil(2), height.div_ceil(2)]);
            for (index, cell) in self.cells.iter().enumerate() {
                let place = index / width / 2 * coarse.size[0] + index % width / 2;
                for (sum, value) in coarse.cells[place].iter_mut().zip(cell) {
                    *sum += value;
                }
            }
            coarse.fill_from_coarser();
            for (index, cell) in self.cells.iter_mut().enumerate() {
                if cell[3] <= 0.0 {
                    let place = [index % width, index / width].map(|at| at as f32 + 0.5);
                    let [red, green, blue] = coarse.at(place);
                    *cell = [red, green, blue, 1.0];
                }
            }
        }
        for cell in &mut self.cells {
            let count = cell[3].max(1.0);
            *cell = [cell[0] / count, cell[1] / count, cell[2] / count, 1.0];
        }
    }

    /// The value at a position in pixels, between the centers of the nearest cells.
    fn at(&self, position: [f32; 2]) -> Rgb {
        let axis = |axis: usize| {
            let last = self.size[axis] - 1;
            let place = (position[axis] / self.cell - 0.5).clamp(0.0, last as f32);
            let low = place as usize;
            (low, (low + 1).min(last), place - low as f32)
        };
        let ((left, right, across), (top, bottom, down)) = (axis(0), axis(1));
        let cell = |x: usize, y: usize| self.cells[y * self.size[0] + x];
        let corners =
            [(left, top), (right, top), (left, bottom), (right, bottom)].map(|(x, y)| cell(x, y));
        std::array::from_fn(|i| {
            let upper = corners[0][i] + (corners[1][i] - corners[0][i]) * across;
            let lower = corners[2][i] + (corners[3][i] - corners[2][i]) * across;
            upper + (lower - upper) * down
        })
    }
}

/// Find a part of the photo that fits to the surroundings of a repair. `patches` are those of
/// earlier repairs. `avoid` is an offset that the user does not want. `None` if there is no
/// room.
pub fn find_offset(
    photo: &LinearImage,
    patches: &[Arc<Patch>],
    repair: &Repair,
    avoid: Option<[f32; 2]>,
) -> Option<[f32; 2]> {
    const DISTANCES: [f32; 7] = [2.2, 2.8, 3.6, 5.0, 7.0, 10.0, 15.0];
    const DIRECTIONS: u16 = 24;
    /// Farther parts have to fit better.
    const DISTANCE_COST: f32 = 2e-6;

    let path = Path::new(repair, photo.dimensions());
    let area = path.area?;
    let sides = path.whole.end.map(|side| side as f32);
    let samples = Samples::new(&path, &Patched::new(photo, patches, &area));
    let whole = Patched::new(photo, patches, &path.whole);
    let [low, high] = path.bounds();
    // Distances that also leave a large painted area.
    let extent = (high[0] - low[0]).hypot(high[1] - low[1]);
    let distances = DISTANCES.map(|factor| factor * path.radius);
    let far = [1.05, 1.6].map(|factor| factor * (extent + 2.0 * path.radius));

    let pieces: Vec<_> = path.pieces().collect();
    let mut best: Option<(f32, [f32; 2])> = None;
    for distance in distances.into_iter().chain(far) {
        for direction in 0..DIRECTIONS {
            let angle = f32::from(direction) * std::f32::consts::TAU / f32::from(DIRECTIONS);
            let offset = [distance * angle.cos(), distance * angle.sin()].map(f32::round);
            let fits = (0..2).all(|axis| {
                low[axis] + offset[axis] >= path.radius
                    && high[axis] + offset[axis] <= sides[axis] - path.radius
            });
            let is_free = || {
                path.points.iter().all(|[x, y]| {
                    path.distance(&pieces, [x + offset[0], y + offset[1]]) >= 2.0 * path.radius
                })
            };
            let is_avoided = avoid.is_some_and(|avoid| {
                let gap = [0, 1].map(|axis| avoid[axis] * sides[axis] - offset[axis]);
                gap[0].hypot(gap[1]) < 1.5 * path.radius
            });
            if !fits || is_avoided || !is_free() {
                continue;
            }
            let cost = samples.cost(&whole, offset.map(|value| value as i64), &path.whole)
                + DISTANCE_COST * distance / path.radius;
            if best.is_none_or(|(lowest, _)| cost < lowest) {
                best = Some((cost, offset));
            }
        }
    }
    best.map(|(_, offset)| [0, 1].map(|axis| offset[axis] / sides[axis]))
}

/// Pixels to compare a repair with possible replacements.
struct Samples {
    /// Positions around the area, and their colors.
    around: Vec<([u32; 2], Rgb)>,
    inside: Vec<[u32; 2]>,
    /// How much the brightness around the area varies.
    variance: f32,
}

impl Samples {
    fn new(path: &Path, target: &Patched) -> Self {
        /// Enough to recognize edges, and still fast for large areas.
        const MOST: usize = 600;

        let mut around = Vec::new();
        let mut inside = Vec::new();
        let step = (path.radius / 6.0).max(1.0) as u32;
        for tile in path.tiles(path.radius + path.border) {
            for [x, y] in tile.area.every(step) {
                let distance = path.distance(&tile.pieces, [x as f32 + 0.5, y as f32 + 0.5]);
                if distance < path.radius {
                    inside.push([x, y]);
                } else if distance < path.radius + path.border {
                    around.push([x, y]);
                }
            }
        }
        let thin = |length: usize| length.div_ceil(MOST).max(1);
        let around: Vec<_> = around
            .iter()
            .step_by(thin(around.len()))
            .map(|[x, y]| ([*x, *y], target.encoded(*x, *y)))
            .collect();
        let inside = inside.iter().step_by(thin(inside.len())).copied().collect();
        Self {
            variance: variance(around.iter().map(|(_, color)| wide_luminance(*color))),
            around,
            inside,
        }
    }

    /// How badly another part fits.
    fn cost(&self, photo: &Patched, offset: [i64; 2], whole: &Area) -> f32 {
        /// A different color can be corrected, but not without limits.
        const COLOR: f32 = 0.1;
        /// The part should not contain another blemish.
        const STRUCTURE: f32 = 0.5;

        let color_at = |position: [u32; 2]| {
            let [x, y] = [0, 1].map(|axis| {
                let last = i64::from(whole.end[axis]) - 1;
                (i64::from(position[axis]) + offset[axis]).clamp(0, last) as u32
            });
            photo.encoded(x, y)
        };
        let mut sum = [0.0; 3];
        let mut squares = 0.0;
        for (position, wanted) in &self.around {
            let color = color_at(*position);
            for i in 0..3 {
                let difference = color[i] - wanted[i];
                sum[i] += difference;
                squares += difference * difference;
            }
        }
        let count = self.around.len().max(1) as f32;
        let mean: f32 = sum.iter().map(|sum| (sum / count) * (sum / count)).sum();
        let inside = variance(self.inside.iter().map(|at| wide_luminance(color_at(*at))));
        (squares / count - mean).max(0.0)
            + COLOR * mean
            + STRUCTURE * (inside - self.variance).max(0.0)
    }
}

fn variance(values: impl Iterator<Item = f32>) -> f32 {
    let (mut count, mut sum, mut squares) = (0.0, 0.0, 0.0);
    for value in values {
        count += 1.0;
        sum += value;
        squares += value * value;
    }
    if count == 0.0 {
        return 0.0;
    }
    let mean = sum / count;
    (squares / count - mean * mean).max(0.0)
}

#[cfg(test)]
mod tests {
    use image::{Rgba, RgbaImage};

    use super::*;

    const SIZE: [u32; 2] = [200, 120];

    /// A gradient with a dark spot at 60, 60.
    fn photo() -> LinearImage {
        RgbaImage::from_fn(SIZE[0], SIZE[1], |x, y| {
            let (dx, dy) = (x as f32 - 60.0, y as f32 - 60.0);
            if dx.hypot(dy) < 6.0 {
                Rgba([20, 15, 10, 255])
            } else {
                clean(x, y)
            }
        })
        .into()
    }

    fn clean(x: u32, y: u32) -> Rgba<u8> {
        let value = 60 + x as u8 / 2;
        Rgba([value, 90, value + y as u8 / 3, 255])
    }

    fn spot(kind: RepairKind, offset: [f32; 2]) -> Repair {
        Repair {
            kind,
            points: vec![[0.3, 0.5]],
            radius: 0.05,
            softness: 0.2,
            offset: [offset[0] / SIZE[0] as f32, offset[1] / SIZE[1] as f32],
        }
    }

    fn repaired(photo: &LinearImage, repairs: &[Repair]) -> RgbaImage {
        let patches = PatchCache::default().patches(photo, repairs);
        let whole = Area::whole(photo.dimensions());
        Patched::new(photo, &patches, &whole)
            .copy(&whole)
            .to_rgba8()
    }

    #[test]
    fn test_heal_continues_the_surroundings() {
        let photo = photo();
        // Brighter, but the gradient at the target must be continued.
        let result = repaired(&photo, &[spot(RepairKind::Heal, [60.0, 20.0])]);
        for (x, y, pixel) in result.enumerate_pixels() {
            let expected = clean(x, y);
            let is_close = (0..3).all(|i| pixel[i].abs_diff(expected[i]) <= 2);
            assert!(is_close, "{pixel:?} instead of {expected:?} at {x}, {y}");
        }
    }

    #[test]
    fn test_clone_copies() {
        let photo = photo();
        let result = repaired(&photo, &[spot(RepairKind::Clone, [60.0, 20.0])]);
        assert_eq!(
            result.get_pixel(60, 60),
            photo.to_rgba8().get_pixel(120, 80)
        );
        assert_eq!(result.get_pixel(80, 60), &clean(80, 60));
    }

    #[test]
    fn test_red_eye_only_changes_red_pixels() {
        const LAMP: Rgba<u8> = Rgba([255, 250, 250, 255]);
        let photo = |pupil| {
            let photo = RgbaImage::from_fn(SIZE[0], SIZE[1], |x, y| {
                let distance = (x as f32 + 0.5 - 60.0).hypot(y as f32 + 0.5 - 60.0);
                if (x, y) == (62, 58) {
                    LAMP
                } else if distance < 5.0 {
                    pupil
                } else {
                    Rgba([225, 175, 150, 255])
                }
            });
            LinearImage::from(photo)
        };
        let red = photo(Rgba([200, 50, 50, 255]));
        let before = red.to_rgba8();
        let result = repaired(&red, &[spot(RepairKind::RedEye, [0.0, 0.0])]);
        for (x, y, pixel) in result.enumerate_pixels() {
            if before.get_pixel(x, y)[1] == 50 {
                assert!(
                    pixel[0].abs_diff(35) <= 1 && pixel[0] == pixel[1],
                    "{pixel:?}"
                );
            } else {
                assert_eq!(pixel, before.get_pixel(x, y), "{x}, {y}");
            }
        }
        // Nothing to correct.
        let brown = photo(Rgba([110, 72, 45, 255]));
        let same = repaired(&brown, &[spot(RepairKind::RedEye, [0.0, 0.0])]);
        assert_eq!(same, brown.to_rgba8());
    }

    #[test]
    fn test_finds_a_clean_source() {
        let photo = photo();
        let repair = spot(RepairKind::Heal, [0.0, 0.0]);
        let offset = find_offset(&photo, &[], &repair, None).unwrap();
        let mut found = repair.clone();
        found.offset = offset;
        let result = repaired(&photo, &[found]);
        assert!(result.get_pixel(60, 60)[1].abs_diff(90) <= 1);

        let other = find_offset(&photo, &[], &repair, Some(offset)).unwrap();
        assert_ne!(other, offset);

        // A source must not contain the blemish that is repaired elsewhere.
        let mut near = repair.clone();
        near.points = vec![[0.3 + 25.0 / 200.0, 0.5]];
        near.offset = find_offset(&photo, &[], &near, None).unwrap();
        let result = repaired(&photo, &[near]);
        assert!(result.get_pixel(85, 60)[1].abs_diff(90) <= 1);
    }

    #[test]
    fn test_no_room() {
        let mut repair = spot(RepairKind::Heal, [0.0, 0.0]);
        repair.radius = 0.4;
        assert_eq!(find_offset(&photo(), &[], &repair, None), None);
        // Outside of the photo.
        repair.radius = 0.02;
        repair.points = vec![[-0.5, 3.0]];
        assert_eq!(find_offset(&photo(), &[], &repair, None), None);
        assert!(
            PatchCache::default()
                .patches(&photo(), &[repair])
                .is_empty()
        );
    }

    #[test]
    fn test_painted_line() {
        let mut image = photo().to_rgba8();
        for x in 20..180 {
            image.put_pixel(x, 30, Rgba([255, 255, 255, 255]));
        }
        let photo = LinearImage::from(image);
        let mut line = spot(RepairKind::Heal, [0.0, 0.0]);
        line.points = vec![[0.08, 0.254], [0.5, 0.254], [0.92, 0.254]];
        line.radius = 0.02;
        line.offset = find_offset(&photo, &[], &line, None).unwrap();
        let result = repaired(&photo, &[line]);
        for x in 20..180 {
            assert!(result.get_pixel(x, 30)[1].abs_diff(90) <= 2, "{x}");
        }
    }

    #[test]
    fn test_long_lines_only_replace_what_is_near() {
        let photo = LinearImage::new(1500, 1500);
        let mut line = spot(RepairKind::Heal, [20.0, 0.0]);
        line.points = (0..=90).map(|i| [0.05 + i as f32 / 100.0; 2]).collect();
        line.radius = 0.005;
        let patches = PatchCache::default().patches(&photo, &[line]);
        let pixels: u32 = patches
            .iter()
            .map(|patch| patch.area.size()[0] * patch.area.size()[1])
            .sum();
        assert!(patches.len() > 10 && pixels < 1500 * 1500 / 3, "{pixels}");
    }

    #[test]
    fn test_only_affected_patches_change() {
        let photo = photo();
        let first = spot(RepairKind::Heal, [30.0, 0.0]);
        // Copies from the first one.
        let mut second = spot(RepairKind::Clone, [-90.0, 0.0]);
        second.points = vec![[0.75, 0.5]];
        let mut third = spot(RepairKind::Clone, [40.0, 0.0]);
        third.points = vec![[0.3, 0.15]];

        let mut cache = PatchCache::default();
        let before = cache.patches(&photo, &[first.clone(), second.clone(), third.clone()]);
        let after = cache.patches(&photo, &[second.clone(), third.clone()]);
        assert!(!Arc::ptr_eq(&before[1], &after[0]));
        assert!(Arc::ptr_eq(&before[2], &after[1]));
        assert!(!changed_areas(&before, &after).contains(&after[1].area));
        // Showing the photo without repairs for a moment costs nothing.
        assert!(cache.patches(&photo, &[]).is_empty());
        let again = cache.patches(&photo, &[second.clone(), third.clone()]);
        assert!(changed_areas(&after, &again).is_empty());
        // The spot itself is visible again in the copy.
        let whole = Area::whole(photo.dimensions());
        let result = Patched::new(&photo, &after, &whole).copy(&whole);
        assert_eq!(result.to_rgba8().get_pixel(150, 60)[1], 15);
        let expected = PatchCache::default().patches(&photo, &[second, third]);
        assert!(after.iter().zip(&expected).all(|(a, b)| a == b));
    }
}
