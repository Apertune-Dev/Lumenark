//! Finds the sky, without its reflections.

use lumenark_core::MaskImage;
use lumenark_image::{LinearImage, blur, follow_edges};

use crate::crop::{Crop, Picture};
use crate::faces::run_all;
use crate::models::SKY;
use crate::{MASK_SIDE, PeopleError, stored};

/// Pixels that the network expects in both directions.
const SIDE: usize = 256;
/// Pixels that it returns.
const RESULT: usize = 128;

/// How likely each part of a crop is sky, as the network sees it.
struct Look {
    crop: Crop,
    sky: Vec<f32>,
}

/// Select the sky above the horizon. `quarter_turns` is how often the photo has to be turned
/// clockwise to be upright. `None` if there is no sky. This is slow.
pub fn find_sky(image: &LinearImage, quarter_turns: u8) -> Result<Option<MaskImage>, PeopleError> {
    /// Smaller areas are mistakes. As a part of the photo.
    const LEAST: f32 = 0.003;

    let picture = Picture::new(image, MASK_SIDE);
    let whole = Look::new(&picture, picture.whole(quarter_turns))?;
    // Closer at the edges, where the first look is not exact.
    let crops: Vec<_> = whole.closer();
    let looks = run_all(&crops, |crop| Look::new(&picture, *crop))?;

    let count = picture.width * picture.height;
    let places = (0..count).map(|i| [i % picture.width, i / picture.width]);
    let places = places.map(|place| place.map(|i| i as f32 + 0.5));
    let mut sky: Vec<f32> = places
        .map(|at| combined(&picture, &whole, &looks, at))
        .collect();
    keep_above_horizon(&mut sky, &picture, &whole.crop);
    if sky.iter().filter(|value| **value > 0.5).count() as f32 <= LEAST * count as f32 {
        return Ok(None);
    }

    match_colors(&mut sky, &picture);

    // The sky is blue or bright, and what is in front of it is mostly neither.
    let guide = picture.pixels.iter();
    let guide: Vec<f32> = guide.map(|[r, g, b]| r * 0.1 + g * 0.3 + b * 0.6).collect();
    let finest = crops.first().map_or(whole.crop.side, |crop| crop.side);
    let radius = (finest / RESULT as f32 * 1.5).round().max(1.0) as usize;
    let sky = follow_edges(&guide, &sky, picture.width, radius);
    let values = sky.into_iter().map(|value| stored(clear(value))).collect();
    Ok(MaskImage::new(
        picture.width as u32,
        picture.height as u32,
        values,
    ))
}

/// Almost nothing and almost everything are noise.
fn clear(value: f32) -> f32 {
    ramp(value, 0.15, 0.85)
}

impl Look {
    fn new(picture: &Picture, crop: Crop) -> Result<Self, PeopleError> {
        let results = SKY.run(&crop.cut(picture, SIDE))?;
        let sky = results.into_iter().next();
        let sky = sky.filter(|sky| sky.len() == RESULT * RESULT);
        let sky = sky.ok_or_else(|| PeopleError::Model("unexpected results".into()))?;
        Ok(Self { crop, sky })
    }

    /// The value at a position in the crop, between the pixels (bilinear).
    fn at(&self, position: [f32; 2]) -> f32 {
        let last = (RESULT - 1) as f32;
        let [x, y] = position.map(|part| (part * RESULT as f32 - 0.5).clamp(0.0, last));
        let (left, top) = (x as usize, y as usize);
        let (right, bottom) = ((left + 1).min(RESULT - 1), (top + 1).min(RESULT - 1));
        let row = |y: usize| {
            let [a, b] = [left, right].map(|x| self.sky[y * RESULT + x]);
            a + (b - a) * (x - left as f32)
        };
        row(top) + (row(bottom) - row(top)) * (y - top as f32)
    }

    /// Overlapping parts with half the size that have an edge of the sky.
    fn closer(&self) -> Vec<Crop> {
        const STEPS: usize = 3;

        let half = RESULT / 2;
        let step = (RESULT - half) / (STEPS - 1);
        let parts = (0..STEPS).flat_map(|row| (0..STEPS).map(move |column| [column, row]));
        let has_edge = |[left, top]: &[usize; 2]| {
            let rows = (*top..top + half).map(|y| &self.sky[y * RESULT + left..][..half]);
            let values = rows.flatten();
            let (least, most) = values.fold((1.0_f32, 0.0_f32), |(least, most), value| {
                (least.min(*value), most.max(*value))
            });
            most > 0.3 && least < 0.7
        };
        parts
            .map(|part| part.map(|i| i * step))
            .filter(has_edge)
            .map(|corner| Crop {
                center: self
                    .crop
                    .to_photo(corner.map(|i| (i + half / 2) as f32 / RESULT as f32)),
                side: self.crop.side / 2.0,
                angle: self.crop.angle,
            })
            .collect()
    }
}

/// The closer looks decide at the edges, and the first one everywhere else, because it saw
/// everything.
fn combined(picture: &Picture, whole: &Look, looks: &[Look], at: [f32; 2]) -> f32 {
    /// Part of a crop at its edges where it slowly replaces the rest.
    const EDGE: f32 = 0.15;
    /// How far from an edge the closer looks count, as a part of the photo.
    const NEAR: f32 = 0.025;

    // What the network returns beyond the photo must not get into it.
    let border = whole.crop.side / RESULT as f32;
    let sides = [picture.width, picture.height];
    let inside = |at: [f32; 2]| {
        std::array::from_fn(|axis| {
            let side = sides[axis] as f32;
            let border = border.min(side / 2.0);
            at[axis].clamp(border, side - border)
        })
    };
    let at = inside(at);
    let rough = whole.at(whole.crop.to_crop(at));
    let near = NEAR * whole.crop.side;
    let around = [[-near, 0.0], [near, 0.0], [0.0, -near], [0.0, near]];
    let around = around.map(|[x, y]| {
        let place = inside([at[0] + x, at[1] + y]);
        whole.at(whole.crop.to_crop(place))
    });
    let least = around.iter().copied().fold(rough, f32::min);
    let most = around.iter().copied().fold(rough, f32::max);
    // 1 where the first look changes from one side to the other.
    let near = ((most - least) * 2.0 - 0.2).clamp(0.0, 1.0);
    if near == 0.0 {
        return rough;
    }
    let (mut sum, mut weights) = (0.0, 0.0);
    for look in looks {
        let place = look.crop.to_crop(at);
        let inside = place.map(|part| part.min(1.0 - part));
        let weight = (inside[0].min(inside[1]) / EDGE).clamp(0.0, 1.0);
        if weight > 0.0 {
            sum += look.at(place) * weight;
            weights += weight;
        }
    }
    if weights == 0.0 {
        return rough;
    }
    let share = near * weights.min(1.0);
    rough + (sum / weights - rough) * share
}

/// The network is not sure around trees and masts. There, compare the colors with those of the sky
/// and of other things nearby.
fn match_colors(sky: &mut [f32], picture: &Picture) {
    /// How far the known colors can be away, and how far around the sky they are compared, as
    /// parts of the photo.
    const REACH: f32 = 0.08;
    const NEAR: f32 = 0.03;
    /// Differences between colors that can be seen clearly.
    const CLEAR: f32 = 0.12;

    let pixels = |part: f32| (picture.longest() * part).round().max(1.0) as usize;
    let known_sky = Known::new(picture, pixels(REACH), |i| sky[i] > 0.85);
    // Sky between branches is often not known as such, so do not mix it into the other colors.
    let known_rest = Known::new(picture, pixels(REACH), |i| {
        sky[i] < 0.02 && distance(picture.pixels[i], known_sky.color(i)) > CLEAR
    });
    let around = blur(sky, picture.width, pixels(NEAR));
    for (i, value) in sky.iter_mut().enumerate() {
        let near = ramp(around[i], 0.02, 0.1) * ramp(1.0 - around[i], 0.02, 0.1);
        let shares = ramp(known_sky.share[i], 0.0, 0.05) * ramp(known_rest.share[i], 0.0, 0.05);
        if near * shares == 0.0 {
            continue;
        }
        let (sky_color, rest_color) = (known_sky.color(i), known_rest.color(i));
        let contrast = ramp(distance(sky_color, rest_color), CLEAR, 0.3);
        let to_sky = distance(picture.pixels[i], sky_color);
        let to_rest = distance(picture.pixels[i], rest_color);
        let matching = 1.0 - ramp(to_sky / (to_sky + to_rest).max(1e-6), 0.3, 0.55);
        // White planes and waves look like clouds, but the network is sure about them.
        let doubt = if matching > *value {
            ramp(*value, 0.003, 0.04)
        } else {
            1.0
        };
        *value += (matching - *value) * near * shares * contrast * doubt;
    }
}

/// The average color of something around each pixel.
struct Known {
    /// How much of the surroundings it is.
    share: Vec<f32>,
    /// The channels, multiplied with the share.
    colors: [Vec<f32>; 3],
}

impl Known {
    fn new(picture: &Picture, radius: usize, is_known: impl Fn(usize) -> bool) -> Self {
        let known: Vec<_> = (0..picture.pixels.len()).map(is_known).collect();
        let smooth = |value: &dyn Fn(usize) -> f32| {
            let values = known.iter().enumerate();
            let values: Vec<_> = values
                .map(|(i, is_known)| if *is_known { value(i) } else { 0.0 })
                .collect();
            blur(&values, picture.width, radius)
        };
        Self {
            share: smooth(&|_| 1.0),
            colors: std::array::from_fn(|channel| smooth(&|i| picture.pixels[i][channel])),
        }
    }

    fn color(&self, i: usize) -> [f32; 3] {
        let share = self.share[i].max(1e-6);
        std::array::from_fn(|channel| self.colors[channel][i] / share)
    }
}

/// From 0.0 to 1.0 between two values.
fn ramp(value: f32, from: f32, to: f32) -> f32 {
    ((value - from) / (to - from)).clamp(0.0, 1.0)
}

fn distance(a: [f32; 3], b: [f32; 3]) -> f32 {
    let squares = a.iter().zip(b).map(|(a, b)| (a - b) * (a - b));
    squares.sum::<f32>().sqrt()
}

/// Remove areas that lie below the sky, because these are reflections in water or windows.
fn keep_above_horizon(sky: &mut [f32], picture: &Picture, whole: &Crop) {
    let areas = areas(sky, picture.width, |[x, y]| {
        whole.to_crop([x as f32 + 0.5, y as f32 + 0.5])[1]
    });
    // Large, and near the top.
    let weight = |area: &Area| area.members.len() as f32 * (1.0 - area.middle).max(0.0);
    let Some(main) = areas.iter().max_by(|a, b| weight(a).total_cmp(&weight(b))) else {
        return;
    };
    let below = areas.iter().filter(|area| area.middle > main.lowest);
    for index in below.flat_map(|area| &area.members) {
        sky[*index] = 0.0;
    }
}

/// Pixels that are connected.
struct Area {
    members: Vec<usize>,
    /// From the top (0.0) to the bottom (1.0) of the upright photo.
    middle: f32,
    lowest: f32,
}

fn areas(sky: &[f32], width: usize, height_of: impl Fn([usize; 2]) -> f32) -> Vec<Area> {
    /// Also the faint surroundings, so that nothing of a reflection stays.
    const FAINT: f32 = 0.2;

    let mut is_open: Vec<bool> = sky.iter().map(|value| *value > FAINT).collect();
    let mut areas = Vec::new();
    for start in 0..sky.len() {
        if !std::mem::take(&mut is_open[start]) {
            continue;
        }
        let mut members = vec![start];
        let (mut sum, mut lowest) = (0.0_f64, 0.0_f32);
        let mut next = 0;
        while let Some(index) = members.get(next).copied() {
            next += 1;
            let (x, y) = (index % width, index / width);
            let height = height_of([x, y]);
            sum += f64::from(height);
            lowest = lowest.max(height);
            let neighbors = [
                (x > 0).then(|| index - 1),
                (x + 1 < width).then_some(index + 1),
                index.checked_sub(width),
                (index + width < sky.len()).then_some(index + width),
            ];
            for neighbor in neighbors.into_iter().flatten() {
                if std::mem::take(&mut is_open[neighbor]) {
                    members.push(neighbor);
                }
            }
        }
        areas.push(Area {
            middle: (sum / members.len() as f64) as f32,
            members,
            lowest,
        });
    }
    areas
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZE: [usize; 2] = [40, 60];

    /// Which rows are still selected after removing what is below the horizon.
    fn kept(selected: impl Fn(usize, usize) -> bool, quarter_turns: u8) -> Vec<usize> {
        let [width, height] = SIZE;
        let picture = Picture {
            width,
            height,
            pixels: vec![[0.5; 3]; width * height],
        };
        let mut sky: Vec<_> = (0..width * height)
            .map(|i| f32::from(u8::from(selected(i % width, i / width))))
            .collect();
        keep_above_horizon(&mut sky, &picture, &picture.whole(quarter_turns));
        let rows = sky.chunks(width).enumerate();
        rows.filter(|(_, row)| row.contains(&1.0))
            .map(|(row, _)| row)
            .collect()
    }

    #[test]
    fn test_reflections_are_removed() {
        // The reflection is larger than the sky.
        let lake = |_, y| y < 15 || (25..50).contains(&y);
        assert_eq!(kept(lake, 0), (0..15).collect::<Vec<_>>());
        // The top is at the bottom of a photo that has to be turned twice.
        assert_eq!(kept(lake, 2), (25..50).collect::<Vec<_>>());
    }

    #[test]
    fn test_sky_between_branches_stays() {
        let holes = |x: usize, y: usize| y < 30 && x != 12 && !(x > 12 && y == 20);
        assert_eq!(kept(holes, 0), (0..30).collect::<Vec<_>>());
        assert_eq!(kept(|_, _| false, 0), [] as [usize; 0]);
    }

    #[test]
    fn test_sky_around_a_mast_is_selected() {
        const SIDE: usize = 200;
        // A dark mast before bright sky, and ground. The network is not sure around the mast.
        let is_mast = |x: usize, y: usize| (99..102).contains(&x) || y >= 150;
        let places = || (0..SIDE * SIDE).map(|i| (i % SIDE, i / SIDE));
        let picture = Picture {
            width: SIDE,
            height: SIDE,
            pixels: places()
                .map(|(x, y)| {
                    if is_mast(x, y) {
                        [0.1; 3]
                    } else {
                        [0.6, 0.7, 0.9]
                    }
                })
                .collect(),
        };
        let mut sky: Vec<_> = places()
            .map(|(x, y)| match x {
                _ if y >= 150 => 0.0,
                94..107 => 0.2,
                _ => 1.0,
            })
            .collect();
        match_colors(&mut sky, &picture);
        let at = |x: usize, y: usize| sky[y * SIDE + x];
        assert!(at(96, 140) > 0.9 && at(105, 140) > 0.9);
        assert!(at(100, 140) < 0.1 && at(50, 170) == 0.0);
    }
}
