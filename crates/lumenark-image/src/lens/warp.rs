//! Where the pixels of a corrected photo are in the original one.

use lumenark_core::{Fringes, LensCorrection};

/// A manual value of 100 moves corners by this part of their distance.
const MANUAL_DISTORTION: f32 = 0.2;
/// A manual value of 100 changes the size of a color channel by this part.
const MANUAL_FRINGES: f32 = 0.004;
/// A manual value of 100 changes corners by this many stops.
const MANUAL_CORNERS: f32 = 2.0;
/// Limits how much corners are brightened.
const LEAST_LIGHT: f32 = 0.1;

/// Lens correction for a photo of a certain size.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Warp {
    /// Center of the photo in pixels.
    pub center: [f32; 2],
    /// Half of the diagonal in pixels.
    pub radius: f32,
    /// How much of the original photo is shown. Chosen so that nothing outside of it is
    /// visible, and as little as possible is lost.
    pub scale: f32,
    /// Factors for r to r⁴.
    pub distortion: [f32; 4],
    /// Factors for 1, r, and r².
    pub red: [f32; 3],
    pub blue: [f32; 3],
    /// Factors for r², r⁴, and r⁶.
    pub vignetting: [f32; 3],
    /// How much of the vignetting to correct, from 0 to 2.
    pub vignetting_amount: f32,
    /// Stops at the corners.
    pub corners: f32,
}

impl Warp {
    const SAME_SIZE: [f32; 3] = [1.0, 0.0, 0.0];

    /// The same movement of all colors, without a change of brightness.
    pub fn only_moves(self) -> Self {
        Self {
            red: Self::SAME_SIZE,
            blue: Self::SAME_SIZE,
            vignetting_amount: 0.0,
            corners: 0.0,
            ..self
        }
    }

    /// `None` if there is nothing to correct.
    pub fn new(lens: &LensCorrection, size: [u32; 2]) -> Option<Self> {
        if !lens.is_warping() {
            return None;
        }
        let [width, height] = size.map(|side| side as f32);
        let profile = lens.profile.as_ref();
        let amount = lens.distortion_amount / 100.0;
        let mut distortion = profile
            .and_then(|profile| profile.distortion)
            .unwrap_or_default()
            .map(|factor| factor * amount);
        distortion[1] -= lens.manual.distortion / 100.0 * MANUAL_DISTORTION;

        let fringes = profile
            .and_then(|profile| profile.fringes)
            .filter(|_| lens.corrects_fringes);
        let Fringes { mut red, mut blue } = fringes.unwrap_or(Fringes {
            red: Self::SAME_SIZE,
            blue: Self::SAME_SIZE,
        });
        red[0] += lens.manual.red_cyan / 100.0 * MANUAL_FRINGES;
        blue[0] += lens.manual.blue_yellow / 100.0 * MANUAL_FRINGES;

        let mut warp = Self {
            center: [width / 2.0, height / 2.0],
            radius: width.hypot(height) / 2.0,
            scale: 1.0,
            distortion,
            red,
            blue,
            vignetting: profile
                .and_then(|profile| profile.vignetting)
                .unwrap_or_default(),
            vignetting_amount: lens.vignetting_amount / 100.0,
            corners: lens.manual.corners / 100.0 * MANUAL_CORNERS,
        };
        warp.scale = warp.largest_scale(width.min(height) / width.hypot(height));
        Some(warp)
    }

    /// Whether color channels have different positions.
    pub fn has_fringes(&self) -> bool {
        self.red != Self::SAME_SIZE || self.blue != Self::SAME_SIZE
    }

    /// Whether pixels have different positions than before. If not, only the light changes.
    pub fn moves(&self) -> bool {
        self.distortion != [0.0; 4] || self.has_fringes()
    }

    fn bend(&self, r: f32) -> f32 {
        let [a, b, c, d] = self.distortion;
        1.0 + r * (a + r * (b + r * (c + r * d)))
    }

    /// The largest scale that shows nothing outside of the photo. `nearest` is the distance
    /// of the closest point on its border.
    fn largest_scale(&self, nearest: f32) -> f32 {
        /// Distances on the border to check.
        const CHECKS: u16 = 32;
        const STEP: f32 = 0.002;
        const RANGE: [f32; 2] = [0.5, 1.6];

        if self.distortion == [0.0; 4] {
            return 1.0;
        }
        let distances = |i: u16| nearest + (1.0 - nearest) * f32::from(i) / f32::from(CHECKS);
        // A point on the border must not move outwards.
        let fits =
            |scale: f32| (0..=CHECKS).all(|i| scale * self.bend(distances(i) * scale) <= 1.0);
        let mut scale = RANGE[0];
        // Larger ones can fit again with strange values, but show the photo twice.
        while scale + STEP <= RANGE[1] && fits(scale + STEP) {
            scale += STEP;
        }
        let (mut low, mut high) = (scale, scale + STEP);
        for _ in 0..12 {
            let middle = (low + high) / 2.0;
            if fits(middle) {
                low = middle;
            } else {
                high = middle;
            }
        }
        low
    }

    /// Where red, green, and blue of a corrected position are, and how much brighter the
    /// light has to be. Must match `sample.wgsl`.
    pub fn source(&self, position: [f32; 2]) -> ([[f32; 2]; 3], f32) {
        let offset = [0, 1].map(|axis| (position[axis] - self.center[axis]) * self.scale);
        let r = offset[0].hypot(offset[1]) / self.radius;
        let bend = self.bend(r);
        let green = offset.map(|value| value * bend);
        // From here on, distances are those in the original photo.
        let r = r * bend;
        let resized = |[a, b, c]: [f32; 3]| {
            let factor = a + r * (b + r * c);
            [0, 1].map(|axis| self.center[axis] + green[axis] * factor)
        };
        let square = r * r;
        let [a, b, c] = self.vignetting;
        let light = 1.0 + square * (a + square * (b + square * c));
        let gain = 1.0 + self.vignetting_amount * (1.0 / light.max(LEAST_LIGHT) - 1.0);
        (
            [
                resized(self.red),
                resized(Self::SAME_SIZE),
                resized(self.blue),
            ],
            gain * (self.corners * square).exp2(),
        )
    }
}

#[cfg(test)]
mod tests {
    use lumenark_core::{LensProfile, ManualLens};

    use super::*;

    const SIZE: [u32; 2] = [3000, 2000];

    fn manual(manual: ManualLens) -> LensCorrection {
        LensCorrection {
            manual,
            ..LensCorrection::default()
        }
    }

    /// Positions along the border of the photo.
    fn border() -> impl Iterator<Item = [f32; 2]> {
        let [width, height] = SIZE.map(|side| side as f32);
        (0..=100u8).flat_map(move |i| {
            let part = f32::from(i) / 100.0;
            [
                [part * width, 0.0],
                [part * width, height],
                [0.0, part * height],
                [width, part * height],
            ]
        })
    }

    #[test]
    fn test_nothing_to_correct() {
        assert_eq!(Warp::new(&LensCorrection::default(), SIZE), None);
        let mut lens = manual(ManualLens {
            distortion: 50.0,
            ..ManualLens::default()
        });
        lens.is_enabled = false;
        assert_eq!(Warp::new(&lens, SIZE), None);
    }

    #[test]
    fn test_border_stays_inside_and_little_is_lost() {
        let [width, height] = SIZE.map(|side| side as f32);
        for distortion in [-100.0, -30.0, 5.0, 40.0, 100.0] {
            let lens = manual(ManualLens {
                distortion,
                ..ManualLens::default()
            });
            let warp = Warp::new(&lens, SIZE).unwrap();
            let mut closest = f32::MAX;
            for position in border() {
                let ([_, [x, y], _], gain) = warp.source(position);
                assert_eq!(gain, 1.0);
                let gap = x.min(width - x).min(y).min(height - y);
                assert!(gap > -0.5, "{distortion} at {position:?}: {gap}");
                closest = closest.min(gap);
            }
            assert!(closest < 2.0, "{distortion}: {closest}");
            // The center stays, and further out is always further out.
            let center = warp.source([width / 2.0, height / 2.0]).0[1];
            assert_eq!(center, [width / 2.0, height / 2.0]);
            let diagonal = |part: f32| warp.source([part * width, part * height]).0[1][0];
            assert!(
                (50..100u8).all(|i| {
                    diagonal(f32::from(i + 1) / 100.0) > diagonal(f32::from(i) / 100.0)
                })
            );
        }
    }

    #[test]
    fn test_light_and_colors() {
        let mut lens = LensCorrection {
            profile: Some(LensProfile {
                lens: "Test".into(),
                is_embedded: false,
                focal_length: 24.0,
                aperture: Some(2.8),
                distortion: None,
                fringes: Some(Fringes {
                    red: [1.001, 0.0, 0.0],
                    blue: [1.0, 0.0, -0.002],
                }),
                vignetting: Some([-0.5, 0.0, 0.0]),
            }),
            ..LensCorrection::default()
        };
        let corner =
            |lens: &LensCorrection| Warp::new(lens, SIZE).unwrap().source([3000.0, 2000.0]);
        let ([red, green, blue], gain) = corner(&lens);
        assert_eq!(green, [3000.0, 2000.0]);
        assert!((red[0] - 3001.5).abs() < 0.01, "{red:?}");
        assert!((blue[0] - 2997.0).abs() < 0.01, "{blue:?}");
        assert!((gain - 2.0).abs() < 1e-4);

        lens.vignetting_amount = 50.0;
        lens.corrects_fringes = false;
        let ([red, green, _], gain) = corner(&lens);
        assert_eq!(red, green);
        assert!((gain - 1.5).abs() < 1e-4);
    }
}
