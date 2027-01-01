//! Finds hair, skin, and clothes.

use lumenark_image::follow_edges;

use crate::PeopleError;
use crate::crop::{Crop, Picture};
use crate::faces::{Face, run_all};
use crate::models::PARTS;

/// Pixels that the network expects in both directions, and that it returns.
const SIDE: usize = 256;
/// What the network tells apart. The first one is everything except people.
const CLASSES: usize = 6;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    Hair = 0,
    BodySkin = 1,
    FaceSkin = 2,
    Clothes = 3,
    /// Things that people wear or hold, such as glasses.
    Other = 4,
}

impl Class {
    pub const ALL: [Self; CLASSES - 1] = [
        Self::Hair,
        Self::BodySkin,
        Self::FaceSkin,
        Self::Clothes,
        Self::Other,
    ];
}

/// How much of each pixel belongs to each class.
pub struct Areas([Vec<f32>; CLASSES - 1]);

/// A part of the photo that the network looked at.
struct Look {
    from: [usize; 2],
    to: [usize; 2],
    /// Rows of the area for each class.
    classes: Vec<Vec<f32>>,
    /// How much this replaces what is known already.
    weight: Vec<f32>,
}

impl Areas {
    /// For tests, because the network does not know what is hair in a drawing.
    #[cfg(test)]
    pub fn known([width, height]: [usize; 2], class: impl Fn([usize; 2]) -> Option<Class>) -> Self {
        let pixels = (0..width * height).map(|index| class([index % width, index / width]));
        let pixels: Vec<_> = pixels.collect();
        let share = |class: Class| {
            let pixels = pixels.iter();
            pixels
                .map(|found| f32::from(u8::from(*found == Some(class))))
                .collect()
        };
        Self(Class::ALL.map(share))
    }

    /// Look at the whole photo, and closer at every person.
    pub fn find(picture: &Picture, faces: &[Face], quarter_turns: u8) -> Result<Self, PeopleError> {
        /// Side of the crops in sizes of the face: the upper body, then the head.
        const CLOSER: [f32; 2] = [7.0, 2.6];

        let whole = picture.whole(quarter_turns);
        let mut crops = vec![(whole, true)];
        for scale in CLOSER {
            let crops_of_faces = faces.iter().map(|face| {
                let side = face.size * scale;
                // The body is below the face.
                let below = if scale > 3.0 { 0.25 } else { 0.0 };
                let crop = Crop {
                    center: face.center,
                    side,
                    angle: if scale > 3.0 { whole.angle } else { face.angle },
                };
                Crop {
                    center: crop.to_photo([0.5, 0.5 + below]),
                    ..crop
                }
            });
            let crops_of_faces = crops_of_faces.filter(|crop| crop.side < whole.side * 0.8);
            crops.extend(crops_of_faces.map(|crop| (crop, false)));
        }
        let brightness: Vec<f32> = picture
            .pixels
            .iter()
            .map(|[red, green, blue]| red * 0.3 + green * 0.6 + blue * 0.1)
            .collect();
        let count = picture.pixels.len();
        let mut areas = Self(std::array::from_fn(|_| vec![0.0; count]));
        // Few at a time, because each one can need as much memory as the photo.
        for crops in crops.chunks(4) {
            let looks = run_all(crops, |(crop, is_whole)| {
                look(picture, &brightness, *crop, *is_whole)
            })?;
            for look in looks {
                areas.add(&look, picture.width);
            }
        }
        Ok(areas)
    }

    fn add(&mut self, look: &Look, width: usize) {
        for (area, class) in self.0.iter_mut().zip(&look.classes) {
            let columns = look.to[0] - look.from[0];
            for (index, value) in class.iter().enumerate() {
                let (x, y) = (
                    look.from[0] + index % columns,
                    look.from[1] + index / columns,
                );
                let old = &mut area[y * width + x];
                *old += (value - *old) * look.weight[index];
            }
        }
    }

    pub fn sum(&self, classes: &[Class]) -> Vec<f32> {
        let mut sum = vec![0.0; self.0[0].len()];
        for class in classes {
            for (sum, value) in sum.iter_mut().zip(&self.0[*class as usize]) {
                *sum += value;
            }
        }
        for value in &mut sum {
            *value = clear(*value);
        }
        sum
    }
}

/// Almost nothing and almost everything are noise.
fn clear(value: f32) -> f32 {
    ((value - 0.15) / 0.7).clamp(0.0, 1.0)
}

fn look(
    picture: &Picture,
    brightness: &[f32],
    crop: Crop,
    is_whole: bool,
) -> Result<Look, PeopleError> {
    /// Part of the crop at its edges where it slowly replaces the rest.
    const EDGE: f32 = 0.1;

    let results = PARTS.run(&crop.cut(picture, SIDE))?;
    let scores = results.first().filter(|r| r.len() == SIDE * SIDE * CLASSES);
    let scores = scores.ok_or_else(|| PeopleError::Model("unexpected results".into()))?;
    let parts: Vec<_> = scores.as_chunks().0.iter().map(shares).collect();

    let size = [picture.width, picture.height];
    let [from, to] = crop.bounds(size);
    let columns = to[0].saturating_sub(from[0]);
    let places = (from[1]..to[1]).flat_map(|y| (from[0]..to[0]).map(move |x| [x, y]));
    let places: Vec<_> = places
        .map(|place| crop.to_crop(place.map(|i| i as f32 + 0.5)))
        .collect();
    let weight = places.iter().map(|place| {
        let inside = place.map(|part| part.min(1.0 - part));
        if is_whole {
            1.0
        } else {
            (inside[0].min(inside[1]) / EDGE).clamp(0.0, 1.0)
        }
    });
    let weight = weight.collect();
    let rows = (from[1]..to[1]).map(|y| &brightness[y * size[0] + from[0]..y * size[0] + to[0]]);
    let guide: Vec<f32> = rows.flatten().copied().collect();
    // One pixel of the network covers several ones of the photo.
    let radius = (crop.side / SIDE as f32 * 1.5).round().max(1.0) as usize;
    let classes = (1..CLASSES)
        .map(|class| {
            let rough: Vec<f32> = places
                .iter()
                .map(|at| between(&parts, *at, class))
                .collect();
            if rough.iter().all(|value| *value < 0.01) {
                return rough;
            }
            follow_edges(&guide, &rough, columns, radius)
        })
        .collect();
    Ok(Look {
        from,
        to,
        classes,
        weight,
    })
}

/// The scores as parts of 1 (softmax).
fn shares(scores: &[f32; CLASSES]) -> [f32; CLASSES] {
    let highest = scores.iter().copied().fold(f32::MIN, f32::max);
    let powers: [f32; CLASSES] = std::array::from_fn(|i| (scores[i] - highest).exp());
    let sum: f32 = powers.iter().sum();
    powers.map(|power| power / sum)
}

/// The value at a position in parts of the crop, between the pixels (bilinear).
fn between(parts: &[[f32; CLASSES]], position: [f32; 2], class: usize) -> f32 {
    let last = (SIDE - 1) as f32;
    let [x, y] = position.map(|part| (part * SIDE as f32 - 0.5).clamp(0.0, last));
    let (left, top) = (x as usize, y as usize);
    let (right, bottom) = ((left + 1).min(SIDE - 1), (top + 1).min(SIDE - 1));
    let row = |y: usize| {
        let [a, b] = [left, right].map(|x| parts[y * SIDE + x][class]);
        a + (b - a) * (x - left as f32)
    };
    row(top) + (row(bottom) - row(top)) * (y - top as f32)
}
