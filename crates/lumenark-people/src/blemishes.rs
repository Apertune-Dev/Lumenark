//! Finds small spots on the skin of faces, such as pimples (ADR-051).
//!
//! No network is needed for this. Pimples and spots are darker in green light than the skin around
//! them, small, about round, and stand out from the usual structure of the skin.

use lumenark_image::{LinearImage, encode_srgb};

use crate::People;
use crate::faces::Face;

/// Faces are searched with at most this many pixels for their longer side.
const SIDE: f32 = 640.0;
/// Smaller faces do not show single spots.
const LEAST_SIDE: f32 = 160.0;
/// Radii of the spots to look for, as parts of the size of the face.
const RADII: [f32; 4] = [0.007, 0.011, 0.017, 0.025];
/// The least contrast with the lowest and the highest sensitivity, in encoded values.
const CONTRAST: [f32; 2] = [0.06, 0.012];
/// Stronger ones are moles and nostrils. Moles belong to a face, so users have to choose them.
const STRONGEST: f32 = 0.16;
/// How much a spot has to stand out from the skin around it.
const STANDS_OUT: f32 = 2.4;
/// Hardly any face has more, and other things look similar, such as a beard.
const MOST: usize = 60;

/// A round spot. Both values are fractions of the photo.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Blemish {
    pub center: [f32; 2],
    /// As a fraction of the width.
    pub radius: f32,
}

/// Numbers for the pixels around a face.
#[derive(Clone)]
struct Plane {
    width: usize,
    height: usize,
    values: Vec<f32>,
}

impl Plane {
    fn new(width: usize, height: usize, value: impl Fn(usize, usize) -> f32) -> Self {
        let places = (0..height).flat_map(|y| (0..width).map(move |x| (x, y)));
        Self {
            width,
            height,
            values: places.map(|(x, y)| value(x, y)).collect(),
        }
    }

    fn at(&self, x: usize, y: usize) -> f32 {
        self.values[y * self.width + x]
    }

    fn with(&self, other: &Self, change: impl Fn(f32, f32) -> f32) -> Self {
        let pairs = self.values.iter().zip(&other.values);
        Self {
            values: pairs.map(|(a, b)| change(*a, *b)).collect(),
            ..*self
        }
    }

    /// Average with the pixels around, with weights of a normal distribution. Pixels outside count
    /// as 0.
    fn blurred(&self, deviation: f32) -> Self {
        let reach = (3.0 * deviation).ceil() as usize;
        let weights: Vec<_> = (0..=reach)
            .map(|at| (-0.5 * (at as f32 / deviation).powi(2)).exp())
            .collect();
        let total = weights[0] + 2.0 * weights[1..].iter().sum::<f32>();
        let average = |at: usize, end: usize, value: &dyn Fn(usize) -> f32| {
            let mut sum = weights[0] * value(at);
            for (distance, weight) in weights.iter().enumerate().skip(1) {
                if at >= distance {
                    sum += weight * value(at - distance);
                }
                if at + distance < end {
                    sum += weight * value(at + distance);
                }
            }
            sum / total
        };
        let (width, height) = (self.width, self.height);
        let across = Self::new(width, height, |x, y| average(x, width, &|x| self.at(x, y)));
        Self::new(width, height, |x, y| {
            average(y, height, &|y| across.at(x, y))
        })
    }
}

/// A spot in pixels of the plane.
struct Found {
    center: [usize; 2],
    radius: f32,
    contrast: f32,
}

impl People {
    /// How many pixels the longer side of a photo needs to show [`blemishes`](Self::blemishes) on
    /// all faces.
    pub fn blemish_side(&self) -> u32 {
        /// Enough for groups. More takes long, and needs much memory.
        const MOST: f32 = 6000.0;

        let sizes = self.faces.iter().map(|face| face.size);
        let smallest = sizes.fold(f32::INFINITY, f32::min);
        let longest = self.size[0].max(self.size[1]) as f32;
        (longest * SIDE / smallest).clamp(longest, MOST.max(longest)) as u32
    }

    /// Find spots on the skin of all faces. `image` is the same photo, and can be larger than the
    /// one that was searched for people. A higher `sensitivity`, from 0 to 1, finds more.
    pub fn blemishes(&self, image: &LinearImage, sensitivity: f32) -> Vec<Blemish> {
        if self.faces.is_empty() {
            return Vec::new();
        }
        let everyone: Vec<_> = (0..self.faces.len()).collect();
        let skin = self.part(lumenark_core::PersonPart::FaceSkin, &everyone);
        let nostrils = self.draw(&everyone, Face::nostrils);
        let skin: Vec<_> = skin
            .into_iter()
            .zip(nostrils)
            .map(|(skin, nostril)| skin * (1.0 - nostril))
            .collect();
        let part = sensitivity.clamp(0.0, 1.0);
        // Equal steps look equal.
        let least = CONTRAST[0] * (CONTRAST[1] / CONTRAST[0]).powf(part);
        let faces = self.faces.iter();
        faces
            .flat_map(|face| self.blemishes_of(face, image, &skin, least))
            .collect()
    }

    fn blemishes_of(
        &self,
        face: &Face,
        image: &LinearImage,
        skin: &[f32],
        least: f32,
    ) -> Vec<Blemish> {
        /// Of the area to search, compared with the face.
        const REACH: f32 = 0.6;

        // From pixels in which the face was found to those of the image.
        let scale = image.width() as f32 / self.size[0] as f32;
        let size = face.size * scale;
        if size < LEAST_SIDE {
            return Vec::new();
        }
        // How many pixels of the image are averaged in both directions.
        let step = (size / SIDE).ceil().max(1.0);
        let limits = [image.width() as f32, image.height() as f32];
        let from = [0, 1].map(|axis| (face.center[axis] * scale - REACH * size).max(0.0).floor());
        let to = [0, 1].map(|axis| {
            (face.center[axis] * scale + REACH * size)
                .min(limits[axis])
                .ceil()
        });
        let [width, height] = [0, 1].map(|axis| ((to[axis] - from[axis]) / step).max(0.0) as usize);
        if width == 0 || height == 0 {
            return Vec::new();
        }
        let count = step as u32;
        let first = from.map(|value| value as u32);
        let green = Plane::new(width, height, |x, y| {
            let [left, top] = [first[0] + x as u32 * count, first[1] + y as u32 * count];
            let pixels = (0..count).flat_map(|y| (0..count).map(move |x| [left + x, top + y]));
            let light: f32 = pixels.map(|[x, y]| image.get(x, y)[1].max(0.0)).sum();
            encode_srgb(light / (count * count) as f32)
        });
        let known = Plane::new(width, height, |x, y| {
            let place = [x, y].map(|at| (at as f32 + 0.5) * step);
            let [x, y] = [0, 1].map(|axis| {
                let at = (from[axis] + place[axis]) / scale;
                (at as usize).min(self.size[axis] - 1)
            });
            skin[y * self.size[0] + x]
        });
        let found = find(&green, &known, size / step, least);
        found
            .into_iter()
            .map(|spot| Blemish {
                center: [0, 1].map(|axis| {
                    (from[axis] + (spot.center[axis] as f32 + 0.5) * step) / limits[axis]
                }),
                radius: spot.radius * step / limits[0],
            })
            .collect()
    }
}

/// Find spots in a face with this size. `skin` is 1 for pixels that show it.
fn find(green: &Plane, skin: &Plane, size: f32, least: f32) -> Vec<Found> {
    /// Of the skin around a spot, compared with the spot.
    const AROUND: f32 = 2.2;

    let visible = green.with(skin, |value, skin| value * skin);
    let average = |deviation: f32| {
        let share = skin.blurred(deviation);
        let sum = visible.blurred(deviation);
        (sum.with(&share, |sum, share| sum / share.max(1e-3)), share)
    };
    let mut found = Vec::new();
    for radius in RADII.map(|radius| radius * size) {
        if radius < 1.2 {
            continue;
        }
        let (inner, _) = average(0.6 * radius);
        let (outer, share) = average(AROUND * radius);
        // How much darker each place is than the skin around it.
        let darker = outer.with(&inner, |outer, inner| outer - inner);
        let usual = darker.with(skin, |value, skin| value * value * skin);
        let usual = usual.blurred(4.0 * radius);
        let usual = usual.with(&skin.blurred(4.0 * radius), |sum, share| {
            (sum / share.max(1e-3)).sqrt()
        });
        let border = (2.0 * radius).ceil() as usize + 1;
        for y in border..darker.height.saturating_sub(border) {
            for x in border..darker.width.saturating_sub(border) {
                let contrast = darker.at(x, y);
                let is_spot = (least..STRONGEST).contains(&contrast)
                    && share.at(x, y) > 0.9
                    && contrast > STANDS_OUT * usual.at(x, y)
                    && is_highest(&darker, [x, y])
                    && is_round(&darker, [x, y], radius);
                if is_spot {
                    found.push(Found {
                        center: [x, y],
                        // Spots fade out.
                        radius: 1.7 * radius,
                        contrast,
                    });
                }
            }
        }
    }
    found.sort_by(|a, b| b.contrast.total_cmp(&a.contrast));
    let mut spots: Vec<Found> = Vec::new();
    for new in found {
        let is_new = spots.iter().all(|spot| {
            let [x, y] = [0, 1].map(|axis| spot.center[axis].abs_diff(new.center[axis]) as f32);
            x.hypot(y) > 0.8 * (spot.radius + new.radius)
        });
        if is_new && spots.len() < MOST {
            spots.push(new);
        }
    }
    spots
}

fn is_highest(plane: &Plane, [x, y]: [usize; 2]) -> bool {
    let value = plane.at(x, y);
    (y - 1..=y + 1).all(|y| (x - 1..=x + 1).all(|x| plane.at(x, y) <= value))
}

/// Whether the contrast ends in every direction, unlike for wrinkles and hair.
fn is_round(darker: &Plane, [x, y]: [usize; 2], radius: f32) -> bool {
    const DIRECTIONS: u8 = 16;
    /// The contrast that can be left at the border of a spot.
    const LEFT: f32 = 0.5;

    let limit = LEFT * darker.at(x, y);
    (0..DIRECTIONS).all(|direction| {
        let angle = f32::from(direction) * std::f32::consts::TAU / f32::from(DIRECTIONS);
        let place = [
            x as f32 + 1.7 * radius * angle.cos(),
            y as f32 + 1.7 * radius * angle.sin(),
        ];
        darker.at(place[0].round() as usize, place[1].round() as usize) < limit
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Skin with fine structure.
    fn skin_color(x: usize, y: usize) -> f32 {
        0.6 + 0.008 * ((x * 7 + y * 13) % 5) as f32 + 0.0002 * x as f32
    }

    fn found(
        green: impl Fn(usize, usize) -> f32,
        skin: impl Fn(usize, usize) -> f32,
    ) -> Vec<Found> {
        let green = Plane::new(300, 300, green);
        find(&green, &Plane::new(300, 300, skin), 400.0, 0.025)
    }

    fn away([x, y]: [f32; 2], (left, top): (usize, usize)) -> f32 {
        (left as f32 - x).hypot(top as f32 - y)
    }

    #[test]
    fn test_spots_are_found() {
        let color = |x, y| {
            let spot = |at, radius: f32| 0.1 * (-(away(at, (x, y)) / radius).powi(2)).exp();
            skin_color(x, y) - spot([100.0, 80.0], 5.0) - spot([200.0, 210.0], 9.0)
        };
        let spots = found(color, |_, _| 1.0);
        assert_eq!(spots.len(), 2);
        for expected in [[100, 80], [200, 210]] {
            let is_near = |spot: &Found| {
                let [x, y] = [0, 1].map(|axis| spot.center[axis].abs_diff(expected[axis]));
                x <= 2 && y <= 2
            };
            assert!(spots.iter().any(is_near), "{expected:?}");
        }
        // Outside of the skin, nothing is a blemish.
        assert!(found(color, |x, _| f32::from(u8::from(x > 240))).is_empty());
    }

    #[test]
    fn test_other_things_stay() {
        assert!(found(skin_color, |_, _| 1.0).is_empty());
        // A wrinkle, and a mole.
        let wrinkle = |x, y: usize| {
            let away = (y as f32 - 150.0) / 4.0;
            skin_color(x, y) - 0.1 * (-away * away).exp()
        };
        assert!(found(wrinkle, |_, _| 1.0).is_empty());
        let mole = |x, y| {
            let is_mole = away([150.0; 2], (x, y)) < 9.0;
            skin_color(x, y) - if is_mole { 0.4 } else { 0.0 }
        };
        assert!(found(mole, |_, _| 1.0).is_empty());
    }
}
