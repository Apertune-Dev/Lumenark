//! Combines photos with different exposures.

use std::fs::OpenOptions;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

use half::f16;

use super::align::{Movement, Searched, find_movement};
use super::{MergeError, SensorImage, color, dng};
use crate::decode::photo_info;
use crate::linear_image::{LinearImage, Pixel};
use crate::parallel::for_each_row;

pub const MAX_EXPOSURES: usize = 9;

/// From here to [`FULL`], a photo counts less, because its sensor was at its limit.
const NEARLY_FULL: f32 = 0.7;
const FULL: f32 = 0.88;
/// Movement is searched in squares with this many pixels on each side.
const CELL: u32 = 8;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HdrOptions {
    /// Move and turn the photos so that they fit to each other.
    pub align: bool,
    /// Use only one photo where something moved.
    pub remove_movement: bool,
}

impl Default for HdrOptions {
    fn default() -> Self {
        Self {
            align: true,
            remove_movement: true,
        }
    }
}

/// What the user should know about a merged photo.
#[derive(Debug, Clone, PartialEq)]
pub struct HdrReport {
    /// The photo with the middle exposure.
    pub reference: PathBuf,
    /// Photos that show too little of the same to be aligned. They were used as they are.
    pub not_aligned: Vec<PathBuf>,
}

/// One of the photos, before it is read.
struct Source<'a> {
    path: &'a Path,
    /// How much light its sensor got, compared to the others.
    exposure: f32,
}

/// Which of these photos the merged one looks like: that with the middle exposure. Fails if they cannot be merged.
pub fn hdr_reference(paths: &[PathBuf]) -> Result<PathBuf, MergeError> {
    let sources = check(paths)?;
    Ok(sources[sources.len() / 2].path.to_path_buf())
}

/// Merge RAW photos with different exposures into a new DNG file at `target`, which must not exist.
///
/// `keep_going` gets the progress from 0 to 1. If it returns `false`, or if anything fails, no file stays behind.
pub fn merge_hdr(
    paths: &[PathBuf],
    options: HdrOptions,
    target: &Path,
    keep_going: &(dyn Fn(f32) -> bool + Sync),
) -> Result<HdrReport, MergeError> {
    let sources = check(paths)?;
    // Two photos for reading and combining each one, and as much for writing.
    let steps = sources.len() as f32 * 2.0 + 1.0;
    let progress = |step: f32| {
        if keep_going(step / steps) {
            Ok(())
        } else {
            Err(MergeError::Cancelled)
        }
    };
    progress(0.0)?;
    let middle = &sources[sources.len() / 2];
    let reference = SensorImage::read(middle.path)?;
    progress(1.0)?;
    let searched = options.align.then(|| Searched::new(&reference.image, 1.0));
    let mut sum = Sum::new(&reference.image, sources.len() / 2 == 0);
    progress(2.0)?;

    let mut not_aligned = Vec::new();
    let others = sources.iter().enumerate();
    for (step, (index, source)) in others.filter(|(i, _)| *i != sources.len() / 2).enumerate() {
        let photo = SensorImage::read(source.path)?;
        if photo.image.dimensions() != reference.image.dimensions() {
            return Err(MergeError::OtherSize(source.path.to_path_buf()));
        }
        progress(step as f32 * 2.0 + 3.0)?;
        let stated = source.exposure / middle.exposure;
        let movement = searched.as_ref().and_then(|first| {
            let found = find_movement(first, &Searched::new(&photo.image, 1.0 / stated));
            if found.is_none() {
                not_aligned.push(source.path.to_path_buf());
            }
            found
        });
        let image = match movement {
            // Reading between pixels would only make it softer.
            Some(movement) if movement.distance(photo.image.dimensions()) > 0.15 => {
                moved(&photo.image, &movement)
            }
            _ => photo.image,
        };
        let exposure = measured_exposure(&reference.image, &image, stated);
        let squares = compare(&reference.image, &image, exposure);
        if !is_same_scene(&squares) {
            return Err(MergeError::OtherScene(source.path.to_path_buf()));
        }
        let still = options
            .remove_movement
            .then(|| Stillness::new(&squares, reference.image.dimensions(), exposure));
        sum.add(&image, exposure, index == 0, still.as_ref());
        progress(step as f32 * 2.0 + 4.0)?;
    }

    let (image, stops) = sum.finish();
    let result = SensorImage { image, ..reference };
    let done = sources.len() as f32 * 2.0;
    save(&result, stops, target, &|part| {
        keep_going((done + part) / steps)
    })?;
    // It is too late to stop.
    keep_going(1.0);
    Ok(HdrReport {
        reference: middle.path.to_path_buf(),
        not_aligned,
    })
}

/// The photos from the darkest to the brightest exposure.
fn check(paths: &[PathBuf]) -> Result<Vec<Source<'_>>, MergeError> {
    /// Exposures that differ by less than this factor are the same.
    const SMALLEST_RANGE: f32 = 1.3;

    if !(2..=MAX_EXPOSURES).contains(&paths.len()) {
        return Err(MergeError::Count);
    }
    let mut sources = Vec::new();
    let mut first = None;
    for path in paths {
        let extension = path.extension().and_then(|extension| extension.to_str());
        let format = extension.and_then(lumenark_core::ImageFormat::from_extension);
        if !format.is_some_and(|format| format.is_raw()) {
            return Err(MergeError::NotRaw(path.clone()));
        }
        let info = photo_info(path)?;
        let shot = &info.shot;
        let camera = (shot.camera_maker.clone(), shot.camera.clone());
        let (first_camera, size) = first.get_or_insert_with(|| (camera.clone(), info.size));
        if camera != *first_camera {
            return Err(MergeError::OtherCamera(path.clone()));
        }
        if info.size != *size {
            return Err(MergeError::OtherSize(path.clone()));
        }
        let Some(time) = shot.shutter_speed else {
            return Err(MergeError::UnknownExposure(path.clone()));
        };
        // Lenses without electronics do not have an aperture, but it is the same for all then.
        let aperture = shot.aperture.unwrap_or(1.0);
        sources.push(Source {
            path,
            exposure: time * shot.iso.unwrap_or(100.0) / (aperture * aperture),
        });
    }
    sources.sort_by(|a, b| a.exposure.total_cmp(&b.exposure));
    let range = sources[sources.len() - 1].exposure / sources[0].exposure;
    if range < SMALLEST_RANGE {
        return Err(MergeError::SameExposure);
    }
    Ok(sources)
}

/// The photo as if the camera had not moved. Outside of it is `NAN`.
fn moved(image: &LinearImage, movement: &Movement) -> LinearImage {
    let mut result = LinearImage::new(image.width(), image.height());
    result.for_each_row(|y, row, _: &mut ()| {
        for (x, pixel) in (0..).zip(row) {
            let place = movement.apply([f64::from(x), f64::from(y)]);
            *pixel = sharp(image, place).unwrap_or([f16::NAN; 4]);
        }
    });
    result
}

/// A color between pixels, from 4 × 4 of them (Catmull and Rom). It stays as sharp as the photo.
fn sharp(image: &LinearImage, [x, y]: [f64; 2]) -> Option<Pixel> {
    let (left, top) = (x.floor(), y.floor());
    // Half a pixel outside still belongs to the photo.
    if !(-1.0..f64::from(image.width())).contains(&left)
        || !(-1.0..f64::from(image.height())).contains(&top)
    {
        return None;
    }
    let weights = |t: f32| {
        [
            ((2.0 - t) * t - 1.0) * t / 2.0,
            ((3.0 * t - 5.0) * t * t + 2.0) / 2.0,
            ((4.0 - 3.0 * t) * t + 1.0) * t / 2.0,
            (t - 1.0) * t * t / 2.0,
        ]
    };
    let (across, down) = (weights((x - left) as f32), weights((y - top) as f32));
    let inside = |place: f64, k: usize, size: u32| {
        (place as i64 + k as i64 - 1).clamp(0, i64::from(size) - 1) as u32
    };
    let mut sum = [0.0; 3];
    let mut range = [[f32::MAX; 3], [f32::MIN; 3]];
    for (j, down) in down.into_iter().enumerate() {
        let row = image.row(inside(top, j, image.height()));
        for (i, across) in across.into_iter().enumerate() {
            let near = color(row[inside(left, i, image.width()) as usize]);
            let is_next = (1..3).contains(&i) && (1..3).contains(&j);
            for k in 0..3 {
                sum[k] += near[k] * across * down;
                if is_next {
                    range[0][k] = range[0][k].min(near[k]);
                    range[1][k] = range[1][k].max(near[k]);
                }
            }
        }
    }
    // Around very bright lights, the weights below zero would make dark lines.
    let [r, g, b] = std::array::from_fn(|k| {
        let room = (range[1][k] - range[0][k]) * 0.25;
        f16::from_f32(sum[k].clamp(range[0][k] - room, range[1][k] + room))
    });
    Some([r, g, b, f16::ONE])
}

/// How much more light `other` got than `reference`. Cameras round what they state, by up to a third of a stop.
fn measured_exposure(reference: &LinearImage, other: &LinearImage, stated: f32) -> f32 {
    const STEP: u32 = 7;
    const FEWEST: usize = 500;
    /// Something else than rounding, such as clouds.
    const LARGEST: f32 = 1.5;

    let is_good = |light: f32| (0.03..0.6).contains(&light);
    let mut ratios = Vec::new();
    for y in (0..reference.height()).step_by(STEP as usize) {
        let rows = reference.row(y).iter().zip(other.row(y));
        for (a, b) in rows.step_by(STEP as usize) {
            // Green has the least noise.
            let (a, b) = (a[1].to_f32(), b[1].to_f32());
            if is_good(a) && is_good(b) {
                ratios.push(b / a);
            }
        }
    }
    if ratios.len() < FEWEST {
        return stated;
    }
    let middle = ratios.len() / 2;
    let (_, median, _) = ratios.select_nth_unstable_by(middle, f32::total_cmp);
    if (1.0 / LARGEST..LARGEST).contains(&(*median / stated)) {
        *median
    } else {
        stated
    }
}

/// Where nothing moved: 1, and where something did: 0.
struct Stillness {
    width: u32,
    height: u32,
    cells: Vec<f32>,
}

impl Stillness {
    /// `exposure` is how much more light the other photo got.
    fn new(squares: &[Square], (width, height): (u32, u32), exposure: f32) -> Self {
        let normal = normal_differences(squares, exposure);
        // How far each square is above what is normal. More than 1 is movement for sure.
        let moved: Vec<f32> = squares
            .iter()
            .map(|square| {
                if square.known < FEWEST_PIXELS {
                    // White in the other photo, although nothing in the reference is bright enough for it.
                    let is_dark = square.highest * exposure < NEARLY_FULL * 0.6;
                    return if is_dark && square.is_inside {
                        2.0
                    } else {
                        0.0
                    };
                }
                // Edges that are not aligned exactly are no movement.
                let light = square.first[1].max(square.second[1]);
                let limit = 6.0 * normal[square.band()] + 0.1 * light + 0.35 * square.contrast;
                square.difference() / limit
            })
            .collect();
        let (width, height) = (width.div_ceil(CELL), height.div_ceil(CELL));
        let cells = softened(&grown(&moved, width as usize), width as usize);
        Self {
            width,
            height,
            cells,
        }
    }

    /// Without steps between the squares.
    fn at(&self, x: u32, y: u32) -> f32 {
        let place = |place: u32, size: u32| {
            let place = ((place as f32 + 0.5) / CELL as f32 - 0.5).clamp(0.0, (size - 1) as f32);
            let before = place as u32;
            (before, (before + 1).min(size - 1), place - before as f32)
        };
        let (left, right, u) = place(x, self.width);
        let (top, bottom, v) = place(y, self.height);
        let cell = |x: u32, y: u32| self.cells[(y * self.width + x) as usize];
        let above = cell(left, top) * (1.0 - u) + cell(right, top) * u;
        let below = cell(left, bottom) * (1.0 - u) + cell(right, bottom) * u;
        above * (1.0 - v) + below * v
    }
}

/// Squares with a similar brightness are in the same band.
const BANDS: usize = 24;

/// Fewer pixels of a square say nothing.
const FEWEST_PIXELS: f32 = 10.0;

/// The light in one square of both photos, only from pixels that both could measure.
#[derive(Clone, Copy, Default)]
struct Square {
    first: [f32; 3],
    second: [f32; 3],
    /// How different the quarters of the square are, in the photo where they differ less.
    contrast: f32,
    /// How many pixels both could measure.
    known: f32,
    /// The brightest channel of all pixels in the first photo.
    highest: f32,
    /// Whether the second photo shows all of it.
    is_inside: bool,
}

impl Square {
    fn band(&self) -> usize {
        ((self.first[1].max(1e-5).log2() + 17.0) as usize).min(BANDS - 1)
    }

    fn difference(&self) -> f32 {
        let parts = (0..3).map(|k| (self.first[k] - self.second[k]).abs());
        parts.fold(0.0, f32::max)
    }
}

/// Whether the photos show the same at all. If not, the result would be a mixture that nobody wants.
fn is_same_scene(squares: &[Square]) -> bool {
    let mut differences: Vec<f32> = squares
        .iter()
        .filter(|square| square.known >= FEWEST_PIXELS && square.first[1] > 0.002)
        .map(|square| square.difference() / square.first[1].max(square.second[1]))
        .collect();
    // Very different exposures have few parts that both could measure, or none.
    if differences.len() < squares.len() / 50 + 1 {
        return true;
    }
    let middle = differences.len() / 2;
    *differences.select_nth_unstable_by(middle, f32::total_cmp).1 < 0.35
}

/// How different squares are that show the same, for each band. This depends on the noise. Most of the photo does not
/// move, so it shows what is normal.
fn normal_differences(squares: &[Square], exposure: f32) -> [f32; BANDS] {
    const FEWEST: usize = 20;

    let mut bands: [Vec<f32>; BANDS] = std::array::from_fn(|_| Vec::new());
    for square in squares {
        // Edges say more about the alignment than about the noise.
        let is_plain = square.contrast < 0.25 * square.first[1].max(square.second[1]);
        // Where the second photo should be white, only what moved can be measured.
        let is_expected = square.highest * exposure < NEARLY_FULL;
        if square.known >= FEWEST_PIXELS && is_plain && is_expected {
            bands[square.band()].push(square.difference());
        }
    }
    bands.map(|mut values| {
        let middle = values.len() / 2;
        if values.len() < FEWEST {
            return 0.0;
        }
        *values.select_nth_unstable_by(middle, f32::total_cmp).1
    })
}

/// The squares around one, and itself, inside of a picture with this width.
fn around(index: usize, width: usize, count: usize, radius: usize) -> impl Iterator<Item = usize> {
    let (x, y) = (index % width, index / width);
    let rows = y.saturating_sub(radius)..=(y + radius).min(count / width - 1);
    rows.flat_map(move |v| {
        (x.saturating_sub(radius)..=(x + radius).min(width - 1)).map(move |u| v * width + u)
    })
}

/// Which squares moved. Those that are only a little different count if they touch others.
fn grown(moved: &[f32], width: usize) -> Vec<bool> {
    /// Enough next to a square that moved for sure.
    const WEAK: f32 = 0.35;
    const GROW: usize = 2;

    let count = moved.len();
    let near = |index, radius| around(index, width, count, radius);
    let mut found = vec![false; count];
    // Single squares are noise.
    let mut open: Vec<usize> = (0..count)
        .filter(|index| {
            moved[*index] > 1.0 && near(*index, 1).filter(|near| moved[*near] > 1.0).count() >= 3
        })
        .collect();
    while let Some(index) = open.pop() {
        if !std::mem::replace(&mut found[index], true) {
            open.extend(near(index, 1).filter(|near| !found[*near] && moved[*near] > WEAK));
        }
    }
    // The outline is never found completely.
    (0..count)
        .map(|index| near(index, GROW).any(|near| found[near]))
        .collect()
}

fn softened(moved: &[bool], width: usize) -> Vec<f32> {
    let part = |index| {
        let near: Vec<bool> = around(index, width, moved.len(), 1)
            .map(|i| moved[i])
            .collect();
        near.iter().filter(|is_moved| !**is_moved).count() as f32 / near.len() as f32
    };
    (0..moved.len()).map(part).collect()
}

/// `exposure` is how much more light the second photo got.
fn compare(first: &LinearImage, second: &LinearImage, exposure: f32) -> Vec<Square> {
    let (width, height) = first.dimensions();
    let (columns, rows) = (width.div_ceil(CELL), height.div_ceil(CELL));
    let mut result = vec![Square::default(); (columns * rows) as usize];
    for_each_row(&mut result, columns, |row, squares, _: &mut ()| {
        for (column, square) in (0..).zip(squares) {
            square.is_inside = true;
            let mut counts = [0.0_f32; 4];
            // Of each photo, for each quarter.
            let mut sums = [[[0.0; 3]; 4]; 2];
            for y in row * CELL..((row + 1) * CELL).min(height) {
                let places = (column * CELL) as usize..((column + 1) * CELL).min(width) as usize;
                let pixels = first.row(y)[places.clone()]
                    .iter()
                    .zip(&second.row(y)[places]);
                for (x, (a, b)) in pixels.enumerate() {
                    let (a, b) = (color(*a), color(*b));
                    square.is_inside &= !b[0].is_nan();
                    square.highest = a.into_iter().fold(square.highest, f32::max);
                    // Pixels outside of the photo are not below anything.
                    if !a.iter().chain(&b).all(|value| *value < NEARLY_FULL) {
                        continue;
                    }
                    let half = CELL / 2;
                    let quarter = usize::from(y % CELL >= half) * 2 + usize::from(x as u32 >= half);
                    counts[quarter] += 1.0;
                    for k in 0..3 {
                        sums[0][quarter][k] += a[k];
                        sums[1][quarter][k] += b[k] / exposure;
                    }
                }
            }
            square.known = counts.iter().sum();
            if square.known == 0.0 {
                continue;
            }
            let average = |quarters: &[[f32; 3]; 4]| {
                std::array::from_fn(|k| {
                    quarters.iter().map(|sum| sum[k]).sum::<f32>() / square.known
                })
            };
            let contrast = |quarters: &[[f32; 3]; 4]| {
                let light = (0..4)
                    .filter(|quarter| counts[*quarter] > 0.0)
                    .map(|quarter| quarters[quarter][1] / counts[quarter]);
                let (low, high) = light.fold((f32::MAX, f32::MIN), |(low, high), light| {
                    (low.min(light), high.max(light))
                });
                high - low
            };
            let (first, second) = (average(&sums[0]), average(&sums[1]));
            square.contrast = contrast(&sums[0]).min(contrast(&sums[1]));
            (square.first, square.second) = (first, second);
        }
    });
    result
}

/// The light of all photos so far, each multiplied with how much it counts.
struct Sum {
    width: u32,
    /// Red, green, and blue, and how much the photos count together.
    pixels: Vec<[f32; 4]>,
}

/// How much a photo counts for a pixel. A photo with twice the light has half of the noise, or less.
fn weight(pixel: [f32; 3], exposure: f32, is_darkest: bool) -> f32 {
    let highest = pixel[0].max(pixel[1]).max(pixel[2]);
    let full = ((highest - NEARLY_FULL) / (FULL - NEARLY_FULL)).clamp(0.0, 1.0);
    let known = 1.0 - full * full * (3.0 - 2.0 * full);
    // Nothing is known about what is white in all photos, but the darkest one is closest.
    let known = if is_darkest { known.max(1e-5) } else { known };
    exposure * exposure * known
}

impl Sum {
    fn new(reference: &LinearImage, is_darkest: bool) -> Self {
        let mut result = Self {
            width: reference.width(),
            pixels: vec![[0.0; 4]; reference.pixels().len()],
        };
        result.add(reference, 1.0, is_darkest, None);
        result
    }

    fn add(
        &mut self,
        image: &LinearImage,
        exposure: f32,
        is_darkest: bool,
        still: Option<&Stillness>,
    ) {
        for_each_row(&mut self.pixels, self.width, |y, row, _: &mut ()| {
            for ((x, sum), pixel) in (0..).zip(row).zip(image.row(y)) {
                let pixel = color(*pixel);
                if pixel[0].is_nan() {
                    continue;
                }
                let still = still.map_or(1.0, |still| still.at(x, y));
                // A bright photo counts much more, so its share must not end suddenly.
                let share = still / (still + (1.0 - still) * (exposure * exposure).max(1.0));
                let weight = weight(pixel, exposure, is_darkest) * share.max(1e-7);
                for k in 0..3 {
                    sum[k] += pixel[k] / exposure * weight;
                }
                sum[3] += weight;
            }
        });
    }

    /// The merged photo, darker by the returned number of stops, so that nothing is brighter than 1.
    fn finish(mut self) -> (LinearImage, f32) {
        for_each_row(&mut self.pixels, self.width, |_, row, _: &mut ()| {
            for [r, g, b, weight] in row {
                let gain = if *weight > 0.0 { 1.0 / *weight } else { 0.0 };
                (*r, *g, *b) = (*r * gain, *g * gain, *b * gain);
            }
        });
        let highest = |pixels: &[[f32; 4]]| {
            pixels
                .iter()
                .flat_map(|pixel| &pixel[..3])
                .fold(1.0_f32, |a, b| a.max(*b))
        };
        let highest = crate::parallel::for_each_part(&self.pixels, highest);
        let stops = highest.into_iter().fold(1.0_f32, f32::max).log2().ceil();
        let gain = (-stops).exp2();
        let height = self.pixels.len() as u32 / self.width.max(1);
        let mut image = LinearImage::new(self.width, height);
        let (width, pixels) = (self.width as usize, &self.pixels);
        image.for_each_row(|y, row, _: &mut ()| {
            for (pixel, [r, g, b, _]) in row.iter_mut().zip(&pixels[y as usize * width..]) {
                *pixel = [r * gain, g * gain, b * gain, 1.0].map(f16::from_f32);
            }
        });
        (image, stops)
    }
}

/// Write a file that did not exist. If this fails, there is none again.
fn save(
    photo: &SensorImage,
    stops: f32,
    target: &Path,
    keep_going: &(dyn Fn(f32) -> bool + Sync),
) -> Result<(), MergeError> {
    let file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(target)?;
    let mut writer = BufWriter::new(file);
    let result = dng::write(photo, stops, &mut writer, keep_going).and_then(|()| {
        writer.flush()?;
        Ok(writer.get_ref().sync_all()?)
    });
    if result.is_err() {
        drop(writer);
        if let Err(error) = std::fs::remove_file(target) {
            tracing::warn!(%error, path = %target.display(), "An incomplete file stays behind");
        }
    }
    result
}

#[cfg(test)]
mod tests;
