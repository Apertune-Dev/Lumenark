//! Where things in a photo are after its lens correction was changed.

use lumenark_core::{LensCorrection, MaskImage};

use super::Warp;
use crate::error::ImageError;

/// Moves positions in a photo from one lens correction to another, so that they stay at the same
/// part of the scene. Positions are fractions of the width and height.
#[derive(Debug, Clone, PartialEq)]
pub struct LensMove {
    size: [f64; 2],
    from: Bend,
    to: Bend,
}

impl LensMove {
    /// `Ok(None)` if everything stays where it is.
    pub fn new(
        from: &LensCorrection,
        to: &LensCorrection,
        size: [u32; 2],
    ) -> Result<Option<Self>, ImageError> {
        let bend = |lens: &LensCorrection| -> Result<Bend, ImageError> {
            let warp = Warp::new(lens, size)?;
            Ok(warp.as_ref().map_or(Bend::NONE, Bend::new))
        };
        let (from, to) = (bend(from)?, bend(to)?);
        Ok((from != to).then_some(Self {
            size: size.map(f64::from),
            from,
            to,
        }))
    }

    pub fn point(&self, point: [f32; 2]) -> [f32; 2] {
        let offset = self.offset(point.map(f64::from));
        let factor = self.factor(self.distance(offset));
        self.fraction(offset, factor).map(|value| value as f32)
    }

    /// The same for a picture that covers the whole photo. What was outside of it continues the
    /// border, as the sky does.
    pub fn picture(&self, picture: &MaskImage) -> Option<MaskImage> {
        self.move_picture(picture, |place| value_at(picture, place))
    }

    /// The same for a painted area, which has nothing outside of the photo.
    pub fn painted_picture(&self, picture: &MaskImage) -> Option<MaskImage> {
        self.move_picture(picture, |place| {
            let is_inside = place.iter().all(|value| (0.0..=1.0).contains(value));
            if is_inside {
                value_at(picture, place)
            } else {
                0
            }
        })
    }

    fn move_picture(
        &self,
        picture: &MaskImage,
        value_at: impl Fn([f64; 2]) -> u8,
    ) -> Option<MaskImage> {
        /// Distances are only calculated for this many steps.
        const STEPS: usize = 1024;

        let back = Self {
            from: self.to,
            to: self.from,
            ..*self
        };
        let step = |step: usize| back.factor(step as f64 / STEPS as f64);
        let factors: Vec<f64> = (0..=STEPS + 1).map(step).collect();
        let (width, height) = (picture.width(), picture.height());
        let sides = [f64::from(width), f64::from(height)];
        let mut values = Vec::with_capacity(picture.values().len());
        for y in 0..height {
            for x in 0..width {
                let center = [f64::from(x) + 0.5, f64::from(y) + 0.5];
                let offset = back.offset([center[0] / sides[0], center[1] / sides[1]]);
                let place = back.distance(offset) * STEPS as f64;
                let index = (place as usize).min(STEPS);
                let [low, high] = [factors[index], factors[index + 1]];
                let factor = low + (high - low) * (place - index as f64);
                values.push(value_at(back.fraction(offset, factor)));
            }
        }
        MaskImage::new(width, height, values)
    }

    /// Pixels from the center.
    fn offset(&self, point: [f64; 2]) -> [f64; 2] {
        [0, 1].map(|axis| (point[axis] - 0.5) * self.size[axis])
    }

    /// Corners are at 1.
    fn distance(&self, offset: [f64; 2]) -> f64 {
        offset[0].hypot(offset[1]) / (self.size[0].hypot(self.size[1]) / 2.0)
    }

    fn fraction(&self, offset: [f64; 2], factor: f64) -> [f64; 2] {
        [0, 1].map(|axis| offset[axis] * factor / self.size[axis] + 0.5)
    }

    /// How much further from the center things at this distance are afterwards.
    fn factor(&self, distance: f64) -> f64 {
        // The center itself stays, and the closest neighbors move by nearly the same factor.
        let distance = distance.max(1e-6);
        self.to.corrected(self.from.original(distance)) / distance
    }
}

/// Between four pixels. Parts outside continue the border.
fn value_at(picture: &MaskImage, point: [f64; 2]) -> u8 {
    let sides = [picture.width(), picture.height()];
    let place = [0, 1].map(|axis| {
        let last = f64::from(sides[axis] - 1);
        (point[axis] * f64::from(sides[axis]) - 0.5).clamp(0.0, last)
    });
    let [x, y] = place.map(|value| value as u32);
    let [right, down] = [place[0].fract(), place[1].fract()];
    let get = |x: u32, y: u32| {
        let (x, y) = (x.min(sides[0] - 1), y.min(sides[1] - 1));
        f64::from(picture.values()[(y * sides[0] + x) as usize])
    };
    let row = |y| get(x, y) * (1.0 - right) + get(x + 1, y) * right;
    (row(y) * (1.0 - down) + row(y + 1) * down).round() as u8
}

/// The part of a lens correction that moves things: distances from the center. Must match
/// [`Warp::source`].
#[derive(Debug, Clone, Copy, PartialEq)]
struct Bend {
    scale: f64,
    /// Factors for r to r⁴.
    distortion: [f64; 4],
    /// Things further away are moved as at this distance. Formulas are only made for distances
    /// in the photo, and can turn around outside of it.
    limit: f64,
}

impl Bend {
    const NONE: Self = Self {
        scale: 1.0,
        distortion: [0.0; 4],
        limit: 1.0,
    };

    fn new(warp: &Warp) -> Self {
        const STEP: f64 = 0.01;
        const MOST: f64 = 2.0;
        /// Distances must keep growing at least this fast.
        const LEAST_GROWTH: f64 = 0.25;

        if warp.distortion == [0.0; 4] {
            return Self::NONE;
        }
        let mut bend = Self {
            scale: f64::from(warp.scale),
            distortion: warp.distortion.map(f64::from),
            limit: MOST,
        };
        let grows = |r: f64| r * bend.at(r) - (r - STEP) * bend.at(r - STEP) > LEAST_GROWTH * STEP;
        let mut limit = STEP;
        while limit + STEP <= MOST && grows(limit + STEP) {
            limit += STEP;
        }
        bend.limit = limit;
        bend
    }

    fn at(&self, r: f64) -> f64 {
        let [a, b, c, d] = self.distortion;
        let r = r.min(self.limit);
        1.0 + r * (a + r * (b + r * (c + r * d)))
    }

    /// The distance in the photo without correction.
    fn original(&self, corrected: f64) -> f64 {
        let r = corrected * self.scale;
        r * self.at(r)
    }

    /// The reverse of `original`.
    fn corrected(&self, original: f64) -> f64 {
        let at_limit = self.at(self.limit);
        if original >= self.limit * at_limit {
            return original / at_limit / self.scale;
        }
        let (mut low, mut high) = (0.0, self.limit);
        for _ in 0..50 {
            let middle = (low + high) / 2.0;
            if middle * self.at(middle) < original {
                low = middle;
            } else {
                high = middle;
            }
        }
        (low + high) / 2.0 / self.scale
    }
}

#[cfg(test)]
mod tests {
    use lumenark_core::{LensProfile, ManualLens};

    use super::*;

    const SIZE: [u32; 2] = [3000, 2000];

    fn manual(distortion: f32) -> LensCorrection {
        LensCorrection {
            manual: ManualLens {
                distortion,
                ..ManualLens::default()
            },
            ..LensCorrection::default()
        }
    }

    fn profile() -> LensCorrection {
        LensCorrection {
            profile: Some(LensProfile {
                lens: "Test".into(),
                is_embedded: false,
                focal_length: 24.0,
                aperture: None,
                distortion: Some([0.02, -0.09, 0.03, 0.0]),
                fringes: None,
                vignetting: None,
            }),
            ..manual(-20.0)
        }
    }

    fn assert_near(a: [f32; 2], b: [f32; 2]) {
        for axis in [0, 1] {
            assert!((a[axis] - b[axis]).abs() < 1e-5, "{a:?} {b:?}");
        }
    }

    #[test]
    fn test_only_distortion_moves_things() {
        let none = LensCorrection::default();
        let mut light = none.clone();
        light.manual.corners = 80.0;
        light.manual.red_cyan = 50.0;
        light.defringe.purple = 50.0;
        assert_eq!(LensMove::new(&none, &light, SIZE).unwrap(), None);
        let mut off = manual(50.0);
        off.is_enabled = false;
        assert_eq!(LensMove::new(&none, &off, SIZE).unwrap(), None);
        assert_eq!(LensMove::new(&profile(), &profile(), SIZE).unwrap(), None);
        assert!(LensMove::new(&none, &manual(50.0), SIZE).unwrap().is_some());
    }

    /// Both positions show the same pixel of the file.
    #[test]
    fn test_things_stay_at_the_same_part_of_the_scene() {
        let lenses = [
            LensCorrection::default(),
            manual(100.0),
            manual(-100.0),
            profile(),
        ];
        let source = |lens: &LensCorrection, point: [f32; 2]| {
            let pixel = [0, 1].map(|axis| point[axis] * SIZE[axis] as f32);
            let place = match Warp::new(lens, SIZE).unwrap() {
                Some(warp) => warp.source(pixel).unwrap().0[1],
                None => pixel,
            };
            [0, 1].map(|axis| place[axis] / SIZE[axis] as f32)
        };
        for from in &lenses {
            for to in &lenses {
                let Some(moved) = LensMove::new(from, to, SIZE).unwrap() else {
                    continue;
                };
                let back = LensMove::new(to, from, SIZE).unwrap().unwrap();
                for point in [[0.5, 0.5], [0.0, 0.0], [0.9, 0.2], [0.31, 1.0]] {
                    let new = moved.point(point);
                    if new.iter().all(|value| (0.0..=1.0).contains(value)) {
                        assert_near(source(to, new), source(from, point));
                    }
                    assert_near(back.point(new), point);
                }
                // Far outside, nothing jumps to another place.
                let far = moved.point([3.0, 0.5]);
                assert!((1.5..6.0).contains(&far[0]), "{far:?}");
                assert_near(back.point(far), [3.0, 0.5]);
            }
        }
    }

    #[test]
    fn test_invalid_correction_is_an_error() {
        let mut invalid = manual(0.0);
        invalid.profile = Some(LensProfile {
            lens: "Invalid".into(),
            is_embedded: false,
            focal_length: 25.0,
            aperture: Some(2.8),
            distortion: None,
            fringes: None,
            vignetting: Some([0.0, 2e38, 2e38]),
        });
        invalid.vignetting_amount = 200.0;
        assert!(matches!(
            LensMove::new(&LensCorrection::default(), &invalid, SIZE),
            Err(ImageError::LensCorrection)
        ));
    }

    #[test]
    fn test_pictures() {
        // A bright spot near a corner.
        let spot = |[x, y]: [f32; 2], width: u32, height: u32| {
            let values = (0..height).flat_map(|row| {
                (0..width).map(move |column| {
                    let away = (column as f32 + 0.5 - x * width as f32)
                        .hypot(row as f32 + 0.5 - y * height as f32);
                    if away < 4.0 { 255 } else { 0 }
                })
            });
            MaskImage::new(width, height, values.collect()).unwrap()
        };
        let moved = LensMove::new(&manual(-100.0), &manual(100.0), SIZE)
            .unwrap()
            .unwrap();
        let picture = moved.picture(&spot([0.85, 0.2], 300, 200)).unwrap();
        let mut sum = [0.0; 3];
        for (i, value) in (0..).zip(picture.values()) {
            let weight = f32::from(*value);
            sum[0] += weight * ((i % 300) as f32 + 0.5) / 300.0;
            sum[1] += weight * ((i / 300) as f32 + 0.5) / 200.0;
            sum[2] += weight;
        }
        let expected = moved.point([0.85, 0.2]);
        assert!((expected[0] - 0.85).abs() > 0.01);
        for axis in [0, 1] {
            let place = sum[axis] / sum[2];
            assert!(
                (place - expected[axis]).abs() < 0.002,
                "{place} {expected:?}"
            );
        }
    }

    #[test]
    fn test_painted_pictures_do_not_grow_from_the_border() {
        let full = MaskImage::new(300, 200, vec![255; 300 * 200]).unwrap();
        // One of both directions shows places that were outside before.
        let corners = [(-100.0, 100.0), (100.0, -100.0)].map(|(from, to)| {
            let moved = LensMove::new(&manual(from), &manual(to), SIZE);
            let moved = moved.unwrap().unwrap();
            assert_eq!(moved.picture(&full).unwrap().values()[0], 255);
            let painted = moved.painted_picture(&full).unwrap();
            assert_eq!(painted.values()[100 * 300 + 150], 255);
            painted.values()[0]
        });
        assert!(corners.contains(&0));
    }
}
