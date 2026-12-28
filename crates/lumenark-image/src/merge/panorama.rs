//! Puts overlapping photos together to one wide photo.
//!
//! All photos are taken from the same place, so only the direction of the camera differs. [`find_cameras`] finds these
//! directions, [`Canvas`] makes the view flat, `seams` chooses which photo is shown where, and `blend` hides the seams. This
//! happens with small pictures. Only [`draw`] needs the photos in full size, one after the other.

mod blend;
mod camera;
mod canvas;
mod exposure;
mod seams;

use std::path::{Path, PathBuf};

use half::f16;

use self::blend::{Correction, corrections, full_rectangle};
use self::camera::{Cameras, Link, Vector, guess_focal, transposed, turned};
use self::canvas::Canvas;
use self::exposure::{Exposures, Sample};
use super::align::{Movement, Searched, find_common, find_near, product};
use super::dng::save;
use super::sample::sharp;
use super::{MergeError, SensorImage, color, similar_photos};
use crate::lens::{LensDatabase, Shot};
use crate::linear_image::LinearImage;
use crate::parallel::{for_each_part, for_each_row};

pub use canvas::Projection;

pub const MAX_PANORAMA_PHOTOS: usize = 40;

/// Photos are compared at most at this size. All of them are in memory then.
const LONGEST_SIDE: u32 = 3200;
/// Fewer places that two photos have in common can be a coincidence.
const FEWEST: usize = 20;
/// More of them are not more exact, but take longer.
const MOST_PAIRS: usize = 400;
/// The canvas is split into at most this many cells on its longest side, to find seams and differences.
const CELLS: u32 = 1600;
const SMALLEST_CELL: u32 = 4;
/// Keeps the logarithm of dark noise from being large.
const DARKEST: f32 = 0.002;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PanoramaOptions {
    pub projection: Projection,
    /// Leave out the empty parts at the edges.
    pub crop: bool,
}

impl Default for PanoramaOptions {
    fn default() -> Self {
        Self {
            projection: Projection::Automatic,
            crop: true,
        }
    }
}

/// What came out of merging.
#[derive(Debug, Clone, PartialEq)]
pub struct PanoramaReport {
    /// The photo whose brightness, camera, and time the panorama has.
    pub reference: PathBuf,
    /// Never [`Projection::Automatic`].
    pub projection: Projection,
}

/// Which of these photos gives the panorama its name and its brightness: the middle one. Fails if they cannot be merged.
pub fn panorama_reference(paths: &[PathBuf]) -> Result<PathBuf, MergeError> {
    check(paths)?;
    Ok(paths[paths.len() / 2].clone())
}

/// Merge overlapping RAW photos into a new DNG file at `target`, which must not exist. Merging is fastest if neighbors follow each
/// other in `paths`, but every order works.
///
/// `keep_going` gets the progress from 0 to 1. If it returns `false`, or if anything fails, no file stays behind.
pub fn merge_panorama(
    paths: &[PathBuf],
    options: PanoramaOptions,
    target: &Path,
    keep_going: &(dyn Fn(f32) -> bool + Sync),
) -> Result<PanoramaReport, MergeError> {
    let sources = check(paths)?;
    let reference = paths.len() / 2;
    // Each photo is read twice. Finding how they fit and drawing them take about as long as reading.
    let count = paths.len() as f32;
    let steps = count * 4.0 + 2.0;
    let progress = |step: f32| {
        if keep_going(step / steps) {
            Ok(())
        } else {
            Err(MergeError::Cancelled)
        }
    };
    let mut previews = Vec::new();
    for (index, path) in paths.iter().enumerate() {
        progress(index as f32)?;
        previews.push(Preview::read(path, sources.exposures[index], &previews)?);
    }
    // All photos have the light that the reference would have measured.
    let light = previews[reference].light;
    previews
        .iter_mut()
        .for_each(|preview| preview.light /= light);

    let (cameras, order) = find_cameras(paths, &previews, sources.focal, reference, &|part| {
        progress(count * (1.0 + part as f32))
    })?;
    let full = f64::from(previews[0].size.0.max(previews[0].size.1));
    let canvas = Canvas::new(
        options.projection,
        &shown_directions(&cameras, previews[0].size),
        cameras.lens.focal * full,
    );
    let cell = (canvas.width.max(canvas.height).div_ceil(CELLS)).max(SMALLEST_CELL);
    let view = View {
        cameras,
        canvas,
        cell,
    };
    let (plan, area) = view.plan(&previews, &order, reference, options.crop)?;
    let previews: Vec<_> = previews.iter().map(|preview| preview.light).collect();

    let mut drawing = LinearImage::new(area.size[0], area.size[1]);
    let mut looks = None;
    for (index, path) in paths.iter().enumerate() {
        progress(count * 2.0 + index as f32 * 2.0)?;
        let photo = SensorImage::read(path)?;
        progress(count * 2.0 + index as f32 * 2.0 + 1.0)?;
        view.draw(
            &mut drawing,
            &photo.image,
            &plan,
            index,
            previews[index],
            &area,
        );
        if index == reference {
            looks = Some((photo.camera, photo.exposure, photo.metadata));
        }
    }
    let Some((camera, exposure, metadata)) = looks else {
        return Err(MergeError::Count(MAX_PANORAMA_PHOTOS));
    };
    let stops = finish(&mut drawing);
    let result = SensorImage {
        image: drawing,
        camera,
        exposure,
        metadata,
        is_panorama: true,
    };
    save(&result, stops, target, &|part| {
        keep_going((count * 4.0 + part * 2.0) / steps)
    })?;
    // It is too late to stop.
    keep_going(1.0);
    Ok(PanoramaReport {
        reference: paths[reference].clone(),
        projection: view.canvas.projection(),
    })
}

/// What the files say, without decoding them.
struct Sources {
    /// The focal length, in parts of the longest side of a photo.
    focal: Option<f64>,
    /// How much light the sensor got for each photo, compared to the others.
    exposures: Vec<f32>,
}

fn check(paths: &[PathBuf]) -> Result<Sources, MergeError> {
    /// Lenses change the focal length a little when they focus, and some cameras store that.
    const SAME_FOCAL: f32 = 1.03;

    if !(2..=MAX_PANORAMA_PHOTOS).contains(&paths.len()) {
        return Err(MergeError::Count(MAX_PANORAMA_PHOTOS));
    }
    let photos = similar_photos(paths)?;
    let first = &photos[0].shot;
    for (path, photo) in paths.iter().zip(&photos) {
        if let (Some(a), Some(b)) = (first.focal_length, photo.shot.focal_length)
            && !(1.0 / SAME_FOCAL..SAME_FOCAL).contains(&(a / b))
        {
            return Err(MergeError::OtherFocalLength(path.clone()));
        }
    }
    let exposure = |shot: &Shot| {
        let aperture = shot.aperture.unwrap_or(1.0);
        Some(shot.shutter_speed? * shot.iso.unwrap_or(100.0) / (aperture * aperture))
    };
    let exposures: Option<Vec<f32>> = photos.iter().map(|photo| exposure(&photo.shot)).collect();
    let (width, height) = photos[0].size;
    let (width, height) = (f64::from(width), f64::from(height));
    // The diagonal of a full-frame sensor, in millimeters.
    let sensor = |crop: f32| 43.27 / f64::from(crop) * width.max(height) / width.hypot(height);
    let focal = first.focal_length.and_then(|focal| {
        let crop = LensDatabase::shared().crop_factor(first)?;
        Some(f64::from(focal) / sensor(crop))
    });
    Ok(Sources {
        // Otherwise, somebody typed something else into the camera.
        focal: focal.filter(|focal| (0.2..30.0).contains(focal)),
        exposures: exposures.unwrap_or_else(|| vec![1.0; photos.len()]),
    })
}

/// A small version of a photo.
struct Preview {
    image: LinearImage,
    /// Of the photo.
    size: (u32, u32),
    /// Makes the light as bright as that of the others.
    light: f32,
}

impl Preview {
    fn read(path: &Path, exposure: f32, others: &[Self]) -> Result<Self, MergeError> {
        let photo = SensorImage::read(path)?;
        let size = photo.image.dimensions();
        if others.first().is_some_and(|other| other.size != size) {
            return Err(MergeError::OtherSize(path.to_path_buf()));
        }
        let step = size.0.max(size.1).div_ceil(LONGEST_SIDE);
        Ok(Self {
            image: photo.image.reduced_to(size.0 / step, size.1 / step),
            size,
            // Merged photos are stored darker, and say so.
            light: photo.exposure.exp2() / exposure,
        })
    }
}

/// Changes pixels to positions for [`camera::Lens`], and back: relative to the center, in parts of the longest side.
#[derive(Clone, Copy)]
struct Frame {
    /// Pixels for each unit.
    scale: [f64; 2],
    center: [f64; 2],
}

impl Frame {
    /// For a picture with `size` that shows all of a photo with the size `full`.
    fn new(size: (u32, u32), full: (u32, u32)) -> Self {
        let longest = f64::from(full.0.max(full.1));
        let scale = |size: u32, full: u32| f64::from(size) / f64::from(full) * longest;
        Self {
            scale: [scale(size.0, full.0), scale(size.1, full.1)],
            center: [size.0, size.1].map(|size| f64::from(size) / 2.0 - 0.5),
        }
    }

    fn position(&self, pixel: [f64; 2]) -> [f64; 2] {
        std::array::from_fn(|k| (pixel[k] - self.center[k]) / self.scale[k])
    }

    fn pixel(&self, position: [f64; 2]) -> [f64; 2] {
        std::array::from_fn(|k| position[k] * self.scale[k] + self.center[k])
    }

    /// A movement of pixels as one of positions.
    fn movement(&self, Movement(pixels): &Movement) -> [[f64; 3]; 3] {
        let ([a, b], [x, y]) = (self.scale, self.center);
        let to_pixels = [[a, 0.0, x], [0.0, b, y], [0.0, 0.0, 1.0]];
        let to_positions = [
            [1.0 / a, 0.0, -x / a],
            [0.0, 1.0 / b, -y / b],
            [0.0, 0.0, 1.0],
        ];
        product(&to_positions, &product(pixels, &to_pixels))
    }
}

/// Half of the width and height of a photo, as positions.
fn half_size((width, height): (u32, u32)) -> [f64; 2] {
    let longest = f64::from(width.max(height));
    [width, height].map(|size| f64::from(size) / longest / 2.0)
}

/// Places of a photo that are spread over it, up to its edges.
fn grid(size: (u32, u32), count: u32) -> impl Iterator<Item = [f64; 2]> {
    let [right, bottom] = half_size(size);
    let place = move |k: u32| f64::from(k) / f64::from(count) * 2.0 - 1.0;
    (0..=count).flat_map(move |y| (0..=count).map(move |x| [place(x) * right, place(y) * bottom]))
}

fn shown_directions(cameras: &Cameras, size: (u32, u32)) -> Vec<Vector> {
    let photos = cameras.turns.iter().map(transposed);
    photos
        .flat_map(|to_world| {
            grid(size, 24).map(move |place| turned(&to_world, cameras.lens.direction(place)))
        })
        .collect()
}

/// Finds what photos have in common.
struct Finder<'a> {
    photos: Vec<Searched<'a>>,
    frame: Frame,
    size: (u32, u32),
}

impl Finder<'_> {
    fn link(&self, a: usize, b: usize) -> Option<Link> {
        let common = find_common(&self.photos[a], &self.photos[b])?;
        (common.pairs.len() >= FEWEST).then(|| Link {
            photos: [a, b],
            movement: self.frame.movement(&common.movement),
            pairs: self.positions(&common.pairs),
        })
    }

    fn positions(&self, pairs: &[[[f64; 2]; 2]]) -> Vec<[[f64; 2]; 2]> {
        let step = pairs.len().div_ceil(MOST_PAIRS).max(1);
        let pairs = pairs.iter().step_by(step);
        pairs
            .map(|pair| pair.map(|place| self.frame.position(place)))
            .collect()
    }

    /// Find the same places again. It is known now how the lens distorts them.
    fn improve(&self, link: &mut Link, cameras: &Cameras) {
        let [a, b] = link.photos;
        let pairs = find_near(&self.photos[a], &self.photos[b], 2 * MOST_PAIRS, |place| {
            let seen = cameras.seen_from(link.photos, self.frame.position(place))?;
            Some(self.frame.pixel(seen))
        });
        if pairs.len() >= FEWEST {
            link.pairs = self.positions(&pairs);
        }
    }

    /// Whether two photos show some of the same, as far as it is known.
    fn overlap(&self, cameras: &Cameras, photos: [usize; 2]) -> bool {
        const MARGIN: f64 = 0.1;
        let [right, bottom] = half_size(self.size).map(|half| half + MARGIN);
        grid(self.size, 8).any(|place| {
            let seen = cameras.seen_from(photos, place);
            seen.is_some_and(|[x, y]| x.abs() < right && y.abs() < bottom)
        })
    }
}

/// The photos in the order in which they are added, starting with `first`, each with the link to one that was
/// there before. Photos that are not connected are missing.
fn connected(links: &[Link], count: usize, first: usize) -> Vec<(usize, Option<usize>)> {
    let mut result = vec![(first, None)];
    let mut is_there = vec![false; count];
    is_there[first] = true;
    loop {
        let next = links.iter().enumerate().filter(|(_, link)| {
            let [a, b] = link.photos;
            is_there[a] != is_there[b]
        });
        let Some((index, link)) = next.max_by_key(|(_, link)| link.pairs.len()) else {
            return result;
        };
        let [a, b] = link.photos;
        let photo = if is_there[a] { b } else { a };
        is_there[photo] = true;
        result.push((photo, Some(index)));
    }
}

/// Find in which direction each photo was taken, and in which order they should be drawn.
fn find_cameras(
    paths: &[PathBuf],
    previews: &[Preview],
    focal: Option<f64>,
    first: usize,
    progress: &dyn Fn(f64) -> Result<(), MergeError>,
) -> Result<(Cameras, Vec<usize>), MergeError> {
    /// A few pixels at first, and less than one at the end.
    const TOLERANCES: [f64; 2] = [0.001, 0.0003];
    /// If places that should be the same are farther away, the camera was moved.
    const WORST: f64 = 0.004;

    let count = previews.len();
    let photos = previews
        .iter()
        .map(|preview| Searched::new(&preview.image, preview.light));
    let finder = Finder {
        photos: photos.collect(),
        frame: Frame::new(previews[0].image.dimensions(), previews[0].size),
        size: previews[0].size,
    };
    // Mostly, neighbors follow each other. Other pairs are only tried as long as something is missing.
    let mut links: Vec<Link> = Vec::new();
    for distance in 1..count {
        let order = connected_groups(&links, count);
        if order.iter().all(|group| *group == order[0]) {
            break;
        }
        for a in 0..count - distance {
            progress(0.5 * distance as f64 / count as f64)?;
            let groups = connected_groups(&links, count);
            if groups[a] != groups[a + distance] {
                links.extend(finder.link(a, a + distance));
            }
        }
    }
    let order = connected(&links, count, first);
    if let Some(missing) = (0..count).find(|photo| order.iter().all(|(there, _)| there != photo)) {
        return Err(MergeError::NoOverlap(paths[missing].clone()));
    }

    // What the camera says is only wrong with a lens that it does not know.
    let guessed = guess_focal(&links);
    let start = |focal: f64, stated: Option<f64>| {
        let mut cameras = Cameras::from_links(focal, count, &order, &links)?;
        cameras.improve(&links, TOLERANCES[0], stated);
        Some(cameras)
    };
    let found = [focal, None].map(|stated| start(stated.unwrap_or(guessed), stated));
    let wrong = |cameras: &Option<Cameras>| {
        let cameras = cameras.as_ref();
        cameras.map_or(1.0, |cameras| cameras.typical_error(links.iter()))
    };
    let is_right = focal.is_some() && wrong(&found[0]) < 2.0 * wrong(&found[1]) + TOLERANCES[1];
    let stated = focal.filter(|_| is_right);
    let [with_stated, without] = found;
    let mut cameras = if is_right { with_stated } else { without }.ok_or(MergeError::Moved)?;

    // Now it is known which other photos overlap.
    for a in 0..count {
        progress(0.5 + 0.4 * a as f64 / count as f64)?;
        for b in a + 1..count {
            let is_known = links.iter().any(|link| link.photos == [a, b]);
            if !is_known && finder.overlap(&cameras, [a, b]) {
                links.extend(finder.link(a, b));
            }
        }
    }
    cameras.improve(&links, TOLERANCES[0], stated);
    progress(0.9)?;
    for link in &mut links {
        finder.improve(link, &cameras);
    }
    cameras.improve(&links, TOLERANCES[1], stated);
    for photo in 0..count {
        let own = links.iter().filter(|link| link.photos.contains(&photo));
        if cameras.typical_error(own) > WORST {
            return Err(MergeError::Moved);
        }
    }
    cameras.straighten();
    Ok((cameras, order.into_iter().map(|(photo, _)| photo).collect()))
}

/// A number for each photo. Those with the same number are connected.
fn connected_groups(links: &[Link], count: usize) -> Vec<usize> {
    let mut groups: Vec<usize> = (0..count).collect();
    for link in links {
        let [a, b] = link.photos.map(|photo| groups[photo]);
        groups
            .iter_mut()
            .filter(|group| **group == b)
            .for_each(|group| *group = a);
    }
    groups
}

/// What one photo shows, in cells of the canvas.
struct Tile {
    x: usize,
    y: usize,
    width: usize,
    height: usize,
    /// The logarithm of the light. `NAN` where the photo ends.
    cells: Vec<[f32; 3]>,
}

impl Tile {
    /// The light of a cell of the canvas, if the photo shows it completely.
    fn at(&self, x: usize, y: usize) -> Option<[f32; 3]> {
        let (x, y) = (x.checked_sub(self.x)?, y.checked_sub(self.y)?);
        if x >= self.width || y >= self.height {
            return None;
        }
        Some(self.cells[y * self.width + x]).filter(|cell| !cell[0].is_nan())
    }
}

/// What must change in the photos so that they fit.
struct Plan {
    exposures: Exposures,
    corrections: Vec<Correction>,
}

/// The part of the canvas that is written.
struct Area {
    start: [u32; 2],
    size: [u32; 2],
}

/// Where the photos are on the canvas.
struct View {
    cameras: Cameras,
    canvas: Canvas,
    /// Pixels on each side of a cell.
    cell: u32,
}

impl View {
    /// Where a photo shows a pixel of the canvas. It can be outside.
    fn position(&self, photo: usize, pixel: [f64; 2]) -> Option<[f64; 2]> {
        let direction = turned(&self.cameras.turns[photo], self.canvas.direction(pixel));
        self.cameras.lens.project(direction)
    }

    /// The middle of a cell, as a pixel of the canvas.
    fn middle(&self, x: usize, y: usize) -> [f64; 2] {
        [x, y].map(|place| (place as f64 + 0.5) * f64::from(self.cell) - 0.5)
    }

    fn cells(&self) -> [usize; 2] {
        [self.canvas.width, self.canvas.height].map(|size| size.div_ceil(self.cell) as usize)
    }

    fn tile(&self, photo: usize, preview: &Preview) -> Tile {
        let [columns, rows] = self.cells();
        let frame = Frame::new(preview.image.dimensions(), preview.size);
        // How far a corner of a cell is from its middle, as a position.
        let half = 0.75 * f64::from(self.cell) * self.cameras.lens.focal / self.canvas.scale;
        let [right, bottom] = half_size(preview.size).map(|size| size - half);
        let mut cells = vec![[f32::NAN; 3]; columns * rows];
        for_each_row(&mut cells, columns as u32, |y, row, _: &mut ()| {
            for (x, cell) in row.iter_mut().enumerate() {
                let middle = self.middle(x, y as usize);
                let is_inside = self
                    .position(photo, middle)
                    .is_some_and(|[x, y]| x.abs() < right && y.abs() < bottom);
                if is_inside {
                    let light = self.light(photo, &preview.image, &frame, middle);
                    *cell = light.map(|light| (light * preview.light + DARKEST).max(1e-4).ln());
                }
            }
        });
        // Only the part with the photo.
        let is_there = |index: &usize| !cells[*index][0].is_nan();
        let there = || (0..cells.len()).filter(is_there);
        let left = there().map(|index| index % columns).min().unwrap_or(0);
        let right = there().map(|index| index % columns + 1).max().unwrap_or(1);
        let top = there().next().unwrap_or(0) / columns;
        let bottom = there().next_back().unwrap_or(0) / columns + 1;
        let kept = (top..bottom).flat_map(|y| &cells[y * columns + left..y * columns + right]);
        Tile {
            x: left,
            y: top,
            width: right - left,
            height: bottom - top,
            cells: kept.copied().collect(),
        }
    }

    /// The average light in the cell around a pixel of the canvas.
    fn light(
        &self,
        photo: usize,
        image: &LinearImage,
        frame: &Frame,
        [x, y]: [f64; 2],
    ) -> [f32; 3] {
        const SIDE: usize = 3;
        let step = f64::from(self.cell) / SIDE as f64;
        let mut sum = [0.0_f32; 3];
        let mut count = 0.0_f32;
        for index in 0..SIDE * SIDE {
            let near = |k: usize| (k as f64 - (SIDE - 1) as f64 / 2.0) * step;
            let place = [x + near(index % SIDE), y + near(index / SIDE)];
            let Some(position) = self.position(photo, place) else {
                continue;
            };
            let [x, y] = frame
                .pixel(position)
                .map(|place| place.round().max(0.0) as u32);
            let pixel = image.row(y.min(image.height() - 1))[x.min(image.width() - 1) as usize];
            let pixel = color(pixel);
            for k in 0..3 {
                sum[k] += pixel[k];
            }
            count += 1.0;
        }
        sum.map(|sum| sum / count.max(1.0))
    }

    /// Places that two photos show, to compare their brightness.
    fn samples(&self, tiles: &[Tile], previews: &[Preview]) -> Vec<Sample> {
        /// For each pair of photos.
        const MOST: usize = 4000;
        /// Darker cells are mostly noise, and brighter ones can be at the limit of the sensor.
        const RANGE: std::ops::Range<f32> = 0.004..0.7;
        let mut result = Vec::new();
        for (a, first) in tiles.iter().enumerate() {
            for (b, second) in tiles.iter().enumerate().skip(a + 1) {
                let columns =
                    first.x.max(second.x)..(first.x + first.width).min(second.x + second.width);
                let rows =
                    first.y.max(second.y)..(first.y + first.height).min(second.y + second.height);
                let step = (columns.len() * rows.len()).div_ceil(MOST).max(1);
                let places = rows.flat_map(|y| columns.clone().map(move |x| (x, y)));
                for (x, y) in places.step_by(step) {
                    let measure = |photo: usize, tile: &Tile| {
                        let cell = tile.at(x, y)?;
                        let measured = cell.map(|v| (v.exp() - DARKEST) / previews[photo].light);
                        if !measured.iter().all(|light| RANGE.contains(light)) {
                            return None;
                        }
                        let [u, v] = self.position(photo, self.middle(x, y))?;
                        Some((cell.iter().sum::<f32>() / 3.0, (u * u + v * v) as f32))
                    };
                    let (Some(one), Some(two)) = (measure(a, first), measure(b, second)) else {
                        continue;
                    };
                    result.push(Sample {
                        photos: [a, b],
                        light: [one.0, two.0],
                        far: [one.1, two.1],
                    });
                }
            }
        }
        result
    }

    /// Choose which photo is shown where, how it must change, and how much of the canvas is used.
    fn plan(
        &self,
        previews: &[Preview],
        order: &[usize],
        reference: usize,
        crop: bool,
    ) -> Result<(Plan, Area), MergeError> {
        let [columns, rows] = self.cells();
        let photos = previews.iter().enumerate();
        let mut tiles: Vec<_> = photos
            .map(|(photo, preview)| self.tile(photo, preview))
            .collect();
        let exposures = Exposures::find(tiles.len(), &self.samples(&tiles, previews));
        let exposures = exposures.relative_to(reference);
        for (photo, tile) in tiles.iter_mut().enumerate() {
            let (left, top, width) = (tile.x, tile.y, tile.width);
            for (index, cell) in tile.cells.iter_mut().enumerate() {
                let middle = self.middle(left + index % width, top + index / width);
                let change = self.brighter(&exposures, photo, middle);
                *cell = cell.map(|light| light - change);
            }
        }
        let chosen = seams::choose(&tiles, order, [columns, rows]);
        let corrections = corrections(&tiles, &chosen, [columns, rows]);
        let area = if crop {
            let (start, size) = full_rectangle(&chosen, columns).ok_or(MergeError::Moved)?;
            let start = start.map(|place| place as u32 * self.cell);
            let limits = [self.canvas.width, self.canvas.height];
            Area {
                start,
                size: [0, 1].map(|k| (size[k] as u32 * self.cell).min(limits[k] - start[k])),
            }
        } else {
            Area {
                start: [0, 0],
                size: [self.canvas.width, self.canvas.height],
            }
        };
        Ok((
            Plan {
                exposures,
                corrections,
            },
            area,
        ))
    }

    /// How much brighter a photo is there than it should be, as a logarithm.
    fn brighter(&self, exposures: &Exposures, photo: usize, pixel: [f64; 2]) -> f32 {
        let position = self.position(photo, pixel);
        let far = position.map_or(0.0, |[x, y]| (x * x + y * y) as f32);
        exposures.at(photo, far)
    }

    /// Add one photo to the picture. The last number of each pixel is how much all photos count there together.
    fn draw(
        &self,
        drawing: &mut LinearImage,
        image: &LinearImage,
        plan: &Plan,
        photo: usize,
        light: f32,
        area: &Area,
    ) {
        let full = image.dimensions();
        // Leaving out pixels would add noise.
        let part = self.canvas.scale / (self.cameras.lens.focal * f64::from(full.0.max(full.1)));
        let smaller = (part < 0.75).then(|| {
            let [width, height] = [full.0, full.1].map(|size| (f64::from(size) * part) as u32);
            image.reduced_to(width.max(1), height.max(1))
        });
        let image = smaller.as_ref().unwrap_or(image);
        let frame = Frame::new(image.dimensions(), full);
        let correction = &plan.corrections[photo];
        let cell = |place: u32| (place as f32 + 0.5) / self.cell as f32 - 0.5;
        let rows = correction.rows();
        drawing.for_each_row(|y, row, _: &mut ()| {
            let y = y + area.start[1];
            if !(rows.start as u32 * self.cell..rows.end as u32 * self.cell).contains(&y) {
                return;
            }
            for (x, sum) in (area.start[0]..).zip(row) {
                let Some((change, weight)) = correction.at(cell(x), cell(y)) else {
                    continue;
                };
                let position = self.position(photo, [f64::from(x), f64::from(y)]);
                let Some([u, v]) = position else { continue };
                let Some(pixel) = sharp(image, frame.pixel([u, v])) else {
                    continue;
                };
                let brighter = plan.exposures.at(photo, (u * u + v * v) as f32);
                let pixel = color(pixel);
                for k in 0..3 {
                    let light = (pixel[k] * light + DARKEST) * (change[k] - brighter).exp();
                    let all = sum[k].to_f32() + (light - DARKEST) * weight;
                    sum[k] = f16::from_f32(all);
                }
                sum[3] = f16::from_f32(sum[3].to_f32() + weight);
            }
        });
    }
}

/// Divide by how much the photos count together, and make everything darker by the returned number of stops, so that nothing is
/// brighter than 1.
fn finish(drawing: &mut LinearImage) -> f32 {
    drawing.for_each_row(|_, row, _: &mut ()| {
        for pixel in row {
            let weight = pixel[3].to_f32();
            let gain = if weight > 0.0 { 1.0 / weight } else { 0.0 };
            let [r, g, b] = color(*pixel).map(|light| f16::from_f32(light * gain));
            *pixel = [r, g, b, f16::ONE];
        }
    });
    let highest = for_each_part(drawing.pixels(), |pixels| {
        let colors = pixels.iter().flat_map(|pixel| color(*pixel));
        colors.fold(1.0_f32, f32::max)
    });
    let stops = highest.into_iter().fold(1.0_f32, f32::max).log2().ceil();
    if stops > 0.0 {
        let gain = (-stops).exp2();
        drawing.for_each_row(|_, row, _: &mut ()| {
            for pixel in row {
                let [r, g, b] = color(*pixel).map(|light| f16::from_f32(light * gain));
                *pixel = [r, g, b, f16::ONE];
            }
        });
    }
    stops
}

#[cfg(test)]
mod tests;
