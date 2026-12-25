//! Where the pixels of a corrected photo are in the original one.

use lumenark_core::{Frame, Fringes, LensCorrection};
use tracing::warn;

use crate::error::ImageError;

/// A manual value of 100 moves corners by this part of their distance.
const MANUAL_DISTORTION: f32 = 0.2;
/// A manual value of 100 changes the size of a color channel by this part.
const MANUAL_FRINGES: f32 = 0.004;
/// A manual value of 100 changes corners by this many stops.
const MANUAL_CORNERS: f32 = 2.0;
/// Limits how much corners are brightened.
const LEAST_LIGHT: f32 = 0.1;
/// Keep corrected positions within straightforward CPU/GPU integer sampling conversions.
const MAX_COORDINATE: f64 = 1e9;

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

/// Signed position limits of a continuous sampling domain.
#[derive(Clone, Copy)]
struct PositionBounds {
    min: [f64; 2],
    max: [f64; 2],
}

/// Roots of the derivative of `1 + aS + bS² + cS³`.
fn light_derivative_roots([a, b, c]: [f64; 3]) -> [Option<f64>; 2] {
    let quadratic = 3.0 * c;
    let linear = 2.0 * b;
    if quadratic == 0.0 {
        return if linear == 0.0 {
            [None, None]
        } else {
            [Some(-a / linear), None]
        };
    }
    let discriminant = linear * linear - 4.0 * quadratic * a;
    if discriminant < 0.0 {
        [None, None]
    } else if discriminant == 0.0 {
        [Some(-linear / (2.0 * quadratic)), None]
    } else {
        let root = discriminant.sqrt();
        // Use the sign that adds magnitudes, then recover the other root from C/q.
        // Direct (-B ± root) division cancels the near root when B² dominates 4AC.
        let signed_root = if linear >= 0.0 { root } else { -root };
        let q = -0.5 * (linear + signed_root);
        [Some(q / quadratic), Some(a / q)]
    }
}

/// Exact extrema of the cubic light polynomial over the conservative square domain.
/// Independent interval terms treat repeated S values as unrelated and can report a
/// negative gain for a polynomial that is positive everywhere.
fn light_extrema([a, b, c]: [f64; 3], max_square: f64) -> (f64, f64) {
    let light = |square: f64| 1.0 + square * (a + square * (b + square * c));
    let mut min = light(0.0);
    let mut max = min;
    let mut evaluate = |square: f64| {
        if square.is_finite() && (0.0..=max_square).contains(&square) {
            let value = light(square);
            min = min.min(value);
            max = max.max(value);
        }
    };
    evaluate(max_square);
    for root in light_derivative_roots([a, b, c]).into_iter().flatten() {
        evaluate(root);
    }
    (min, max)
}

/// Final and intermediate values of one source calculation, so validation cannot miss an
/// overflow that cancels out or is hidden by a later clamp.
struct CalculatedSource {
    positions: [[f32; 2]; 3],
    gain: f32,
    input_r: f32,
    corrected_r: f32,
    bend: f32,
    square: f32,
    light: f32,
}

impl CalculatedSource {
    fn is_finite(&self) -> bool {
        self.gain.is_finite()
            && self.gain >= 0.0
            && [
                self.input_r,
                self.corrected_r,
                self.bend,
                self.square,
                self.light,
            ]
            .into_iter()
            .all(|value| value.is_finite())
            && self
                .positions
                .iter()
                .flatten()
                .all(|value| value.is_finite() && f64::from(value.abs()) <= MAX_COORDINATE)
    }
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

    /// Build a warp for every position in the full photo. `Ok(None)` means no correction.
    pub fn new(lens: &LensCorrection, size: [u32; 2]) -> Result<Option<Self>, ImageError> {
        Self::build(
            lens,
            size,
            PositionBounds {
                min: [0.0; 2],
                max: size.map(f64::from),
            },
        )
    }

    /// Build a warp for the complete continuous domain of a sampling frame, including filter
    /// margins outside the photo. This conservatively covers every interior GPU/CPU sample.
    pub fn for_frame(
        lens: &LensCorrection,
        size: [u32; 2],
        frame: Frame,
        output: [u32; 2],
    ) -> Result<Option<Self>, ImageError> {
        if !lens.is_warping() {
            return Ok(None);
        }
        Self::build(lens, size, frame_bounds(frame, output)?)
    }

    fn build(
        lens: &LensCorrection,
        size: [u32; 2],
        bounds: PositionBounds,
    ) -> Result<Option<Self>, ImageError> {
        if !lens.is_warping() {
            return Ok(None);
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
        if !warp.is_finite_for(bounds) {
            warn!("Lens correction is outside the supported numeric range");
            return Err(ImageError::LensCorrection);
        }
        Ok(Some(warp))
    }

    /// Reject a correction that cannot be rendered safely as an error the user can see.
    pub fn validate(lens: &LensCorrection, size: [u32; 2]) -> Result<(), ImageError> {
        Self::new(lens, size).map(|_| ())
    }

    /// Conservative absolute bounds for every intermediate over the whole position domain.
    /// The wide margin below `f32::MAX` also covers floating-point rounding in the actual f32
    /// operations. Absolute-value polynomial bounds include interior extrema that samples miss.
    fn is_finite_for(&self, bounds: PositionBounds) -> bool {
        /// Leave a factor of 32 for rounding and operation-order differences between CPU/GPU.
        const SAFE: f64 = f32::MAX as f64 / 32.0;
        /// Beyond this, even the exponential alone is outside the supported numeric range.
        const MAX_EXPONENT: f64 = 120.0;
        fn safe(value: f64) -> bool {
            value.is_finite() && (0.0..=SAFE).contains(&value)
        }
        fn safe_coordinate(value: f64) -> bool {
            value.is_finite() && (0.0..=MAX_COORDINATE).contains(&value)
        }

        let fields = [
            self.center[0],
            self.center[1],
            self.radius,
            self.scale,
            self.distortion[0],
            self.distortion[1],
            self.distortion[2],
            self.distortion[3],
            self.red[0],
            self.red[1],
            self.red[2],
            self.blue[0],
            self.blue[1],
            self.blue[2],
            self.vignetting[0],
            self.vignetting[1],
            self.vignetting[2],
            self.vignetting_amount,
            self.corners,
        ];
        if fields.into_iter().any(|value| !value.is_finite())
            || self.radius <= 0.0
            || self.scale <= 0.0
            || !(0.0..=2.0).contains(&self.vignetting_amount)
            || [bounds.min, bounds.max]
                .into_iter()
                .flatten()
                .any(|value| !value.is_finite())
            || (0..2).any(|axis| bounds.min[axis] > bounds.max[axis])
        {
            return false;
        }

        let center = self.center.map(f64::from);
        let scale = f64::from(self.scale);
        let offset = [0, 1].map(|axis| {
            (bounds.min[axis] - center[axis])
                .abs()
                .max((bounds.max[axis] - center[axis]).abs())
                * scale
        });
        let offset_r = offset[0].hypot(offset[1]);
        let r = offset_r / f64::from(self.radius);
        if !safe(r) {
            return false;
        }
        let r2 = r * r;
        let r3 = r2 * r;
        let r4 = r2 * r2;
        let d = self.distortion.map(|value| f64::from(value.abs()));
        let bend = 1.0 + d[0] * r + d[1] * r2 + d[2] * r3 + d[3] * r4;
        let green = offset_r * bend;
        let corrected = r * bend;
        let square = corrected * corrected;
        if !safe(bend) || !safe(green) || !safe(corrected) || !safe(square) {
            return false;
        }

        let max_center = center[0].abs().max(center[1].abs());
        let channel_fits = |coefficients: [f32; 3]| {
            let [a, b, c] = coefficients.map(|value| f64::from(value.abs()));
            let factor = a + b * corrected + c * square;
            safe(factor) && safe_coordinate(max_center + green * factor)
        };
        if !channel_fits(self.red)
            || !channel_fits(self.blue)
            || !safe_coordinate(max_center + green)
        {
            return false;
        }

        let signed = self.vignetting.map(f64::from);
        let [a, b, c] = signed.map(|value| value.abs());
        let square2 = square * square;
        let light = 1.0 + a * square + b * square2 + c * square2 * square;
        // max(light, 0.1) makes the reciprocal at most 10, hence the factor 11 here.
        let amount = 1.0 + f64::from(self.vignetting_amount.abs()) * 11.0;
        let exponent = f64::from(self.corners.abs()) * square;
        if !safe(light) || !safe(amount) || !safe(exponent) || exponent > MAX_EXPONENT {
            return false;
        }

        // Square is nonnegative, so [0, square] conservatively contains every actual value.
        // Base gain decreases monotonically as light increases, including the lower clamp.
        // Exact cubic extrema therefore bound its sign without dependent-interval false positives.
        let (light_min, light_max) = light_extrema(signed, square);
        if !light_min.is_finite() || !light_max.is_finite() {
            return false;
        }
        let amount_value = f64::from(self.vignetting_amount);
        let gain_at =
            |light: f64| 1.0 + amount_value * (1.0 / light.max(f64::from(LEAST_LIGHT)) - 1.0);
        let min_gain = gain_at(light_max);
        let max_gain = gain_at(light_min);
        // The absolute bounds above also conservatively bound the final product. Unlike an
        // arbitrary f16 gain ceiling, this only rejects values outside the f32 calculation range;
        // larger finite positive output is clipped to the supported f16 range during rendering.
        let final_bound = amount * 2.0_f64.powf(exponent);
        min_gain.is_finite()
            && max_gain.is_finite()
            && min_gain >= 0.0
            && final_bound.is_finite()
            && final_bound <= f32::MAX as f64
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

    /// Calculate final and intermediate values. Must match `sample.wgsl`.
    fn calculate(&self, position: [f32; 2]) -> CalculatedSource {
        let offset = [0, 1].map(|axis| (position[axis] - self.center[axis]) * self.scale);
        let input_r = offset[0].hypot(offset[1]) / self.radius;
        let bend = self.bend(input_r);
        let green = offset.map(|value| value * bend);
        // From here on, distances are those in the original photo.
        let corrected_r = input_r * bend;
        let resized = |[a, b, c]: [f32; 3]| {
            let factor = a + corrected_r * (b + corrected_r * c);
            [0, 1].map(|axis| self.center[axis] + green[axis] * factor)
        };
        let square = corrected_r * corrected_r;
        let [a, b, c] = self.vignetting;
        let light = 1.0 + square * (a + square * (b + square * c));
        let gain = 1.0 + self.vignetting_amount * (1.0 / light.max(LEAST_LIGHT) - 1.0);
        CalculatedSource {
            positions: [
                resized(self.red),
                resized(Self::SAME_SIZE),
                resized(self.blue),
            ],
            gain: gain * (self.corners * square).exp2(),
            input_r,
            corrected_r,
            bend,
            square,
            light,
        }
    }

    /// Where red, green, and blue of a corrected position are, and how much brighter the
    /// light has to be. The actual calculation is checked too, independently of the domain bound.
    pub fn source(&self, position: [f32; 2]) -> Result<([[f32; 2]; 3], f32), ImageError> {
        let calculated = self.calculate(position);
        if !calculated.is_finite() {
            warn!("Lens correction is outside the supported numeric range");
            return Err(ImageError::LensCorrection);
        }
        Ok((calculated.positions, calculated.gain))
    }
}

/// Signed position bounds for a projective frame. Numerators and weights are linear, so their
/// extrema over the output rectangle occur at corners. All numerator/weight limit combinations
/// conservatively bound the ratio even when its extrema occur inside the rectangle.
fn frame_bounds(frame: Frame, output: [u32; 2]) -> Result<PositionBounds, ImageError> {
    let [start, across_weight, down_weight] = frame.weight.map(f64::from);
    let mut least_weight = f64::INFINITY;
    let mut greatest_weight = f64::NEG_INFINITY;
    let mut least_numerator = [f64::INFINITY; 2];
    let mut greatest_numerator = [f64::NEG_INFINITY; 2];
    for x in [0.0, f64::from(output[0])] {
        for y in [0.0, f64::from(output[1])] {
            let weight = start + x * across_weight + y * down_weight;
            let numerator = [0, 1].map(|axis| {
                f64::from(frame.origin[axis])
                    + x * f64::from(frame.across[axis])
                    + y * f64::from(frame.down[axis])
            });
            if !weight.is_finite() || numerator.into_iter().any(|value| !value.is_finite()) {
                return Err(ImageError::LensCorrection);
            }
            least_weight = least_weight.min(weight);
            greatest_weight = greatest_weight.max(weight);
            for axis in 0..2 {
                least_numerator[axis] = least_numerator[axis].min(numerator[axis]);
                greatest_numerator[axis] = greatest_numerator[axis].max(numerator[axis]);
            }
        }
    }
    least_weight = least_weight.max(f64::from(Frame::LEAST_WEIGHT));
    greatest_weight = greatest_weight.max(f64::from(Frame::LEAST_WEIGHT));
    if least_weight <= 0.0 || !greatest_weight.is_finite() {
        return Err(ImageError::LensCorrection);
    }

    let mut bounds = PositionBounds {
        min: [0.0; 2],
        max: [0.0; 2],
    };
    for axis in 0..2 {
        let ratios = [
            least_numerator[axis] / least_weight,
            least_numerator[axis] / greatest_weight,
            greatest_numerator[axis] / least_weight,
            greatest_numerator[axis] / greatest_weight,
        ];
        bounds.min[axis] = ratios.into_iter().fold(f64::INFINITY, f64::min);
        bounds.max[axis] = ratios.into_iter().fold(f64::NEG_INFINITY, f64::max);
    }
    if [bounds.min, bounds.max]
        .into_iter()
        .flatten()
        .all(|value| value.is_finite())
    {
        Ok(bounds)
    } else {
        Err(ImageError::LensCorrection)
    }
}

/// Validate a saved or newly selected correction for a photo of this size.
pub fn validate_lens_correction(lens: &LensCorrection, size: [u32; 2]) -> Result<(), ImageError> {
    Warp::validate(lens, size)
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
        assert!(matches!(
            Warp::new(&LensCorrection::default(), SIZE),
            Ok(None)
        ));
        let mut lens = manual(ManualLens {
            distortion: 50.0,
            ..ManualLens::default()
        });
        lens.is_enabled = false;
        assert!(matches!(Warp::new(&lens, SIZE), Ok(None)));
    }

    #[test]
    fn test_border_stays_inside_and_little_is_lost() {
        let [width, height] = SIZE.map(|side| side as f32);
        for distortion in [-100.0, -30.0, 5.0, 40.0, 100.0] {
            let lens = manual(ManualLens {
                distortion,
                ..ManualLens::default()
            });
            let warp = Warp::new(&lens, SIZE).unwrap().unwrap();
            let mut closest = f32::MAX;
            for position in border() {
                let ([_, [x, y], _], gain) = warp.source(position).unwrap();
                assert_eq!(gain, 1.0);
                let gap = x.min(width - x).min(y).min(height - y);
                assert!(gap > -0.5, "{distortion} at {position:?}: {gap}");
                closest = closest.min(gap);
            }
            assert!(closest < 2.0, "{distortion}: {closest}");
            // The center stays, and further out is always further out.
            let center = warp.source([width / 2.0, height / 2.0]).unwrap().0[1];
            assert_eq!(center, [width / 2.0, height / 2.0]);
            let diagonal = |part: f32| warp.source([part * width, part * height]).unwrap().0[1][0];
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
        let corner = |lens: &LensCorrection| {
            Warp::new(lens, SIZE)
                .unwrap()
                .unwrap()
                .source([3000.0, 2000.0])
                .unwrap()
        };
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

    #[test]
    fn test_non_finite_correction_is_rejected() {
        let lens = LensCorrection {
            profile: Some(LensProfile {
                lens: "Extreme".into(),
                is_embedded: false,
                focal_length: 50.0,
                aperture: Some(2.8),
                distortion: Some([0.0, 1e37, 0.0, 0.0]),
                fringes: None,
                vignetting: Some([0.0; 3]),
            }),
            ..LensCorrection::default()
        };
        assert!(matches!(
            Warp::new(&lens, SIZE),
            Err(ImageError::LensCorrection)
        ));
    }

    #[test]
    fn test_non_finite_vignetting_intermediate_is_an_error() {
        let lens = LensCorrection {
            profile: Some(LensProfile {
                lens: "Extreme vignetting".into(),
                is_embedded: false,
                focal_length: 25.0,
                aperture: Some(2.8),
                distortion: None,
                fringes: None,
                vignetting: Some([0.0, 2e38, 2e38]),
            }),
            vignetting_amount: 200.0,
            ..LensCorrection::default()
        };
        // The final gain can be finite (-1) when `light` overflows to infinity. The
        // intermediate itself must nevertheless reject the correction.
        assert!(matches!(
            Warp::new(&lens, SIZE),
            Err(ImageError::LensCorrection)
        ));
    }

    #[test]
    fn test_interior_overflow_is_rejected() {
        let lens = LensCorrection {
            profile: Some(LensProfile {
                lens: "Interior overflow".into(),
                is_embedded: false,
                focal_length: 25.0,
                aperture: Some(2.8),
                distortion: None,
                fringes: None,
                vignetting: Some([3.4e38, 1e38, -3.4e38]),
            }),
            vignetting_amount: 200.0,
            ..LensCorrection::default()
        };
        // Boundary and center samples stay finite for these coefficients, but the continuous
        // domain bound rejects the overflow at an interior position such as [1860.5, 1000.5].
        assert!(matches!(
            Warp::new(&lens, SIZE),
            Err(ImageError::LensCorrection)
        ));
    }

    #[test]
    fn test_dependent_polynomial_terms_do_not_false_reject() {
        let coefficients = [-2.0, 4.0, -2.0];
        let (min, max) = light_extrema(coefficients, 1.0);
        assert!((min - 19.0 / 27.0).abs() < 1e-12, "{min}");
        assert!((max - 1.0).abs() < 1e-12, "{max}");

        let lens = LensCorrection {
            profile: Some(LensProfile {
                lens: "Dependent terms".into(),
                is_embedded: false,
                focal_length: 25.0,
                aperture: Some(2.8),
                distortion: None,
                fringes: None,
                vignetting: Some(coefficients.map(|value| value as f32)),
            }),
            vignetting_amount: 200.0,
            ..LensCorrection::default()
        };
        let warp = Warp::new(&lens, [2, 2]).unwrap().unwrap();
        for x in [0.5, 1.5] {
            for y in [0.5, 1.5] {
                let (_, gain) = warp.source([x, y]).unwrap();
                assert!(gain.is_finite() && gain >= 0.0, "{gain} at {:?}", [x, y]);
            }
        }
    }

    #[test]
    fn test_quadratic_root_cancellation_cannot_hide_negative_gain() {
        let coefficients = [6.0_f32, -6.0, 1e-20].map(f64::from);
        let roots = light_derivative_roots(coefficients);
        assert!(
            roots
                .into_iter()
                .flatten()
                .any(|root| (root - 0.5).abs() < 1e-12),
            "{roots:?}"
        );
        let (_, max) = light_extrema(coefficients, 1.0);
        assert!((max - 2.5).abs() < 1e-12, "{max}");

        let lens = LensCorrection {
            profile: Some(LensProfile {
                lens: "Cancellation".into(),
                is_embedded: false,
                focal_length: 25.0,
                aperture: Some(2.8),
                distortion: None,
                fringes: None,
                vignetting: Some(coefficients.map(|value| value as f32)),
            }),
            vignetting_amount: 200.0,
            ..LensCorrection::default()
        };
        assert!(matches!(
            Warp::new(&lens, [2, 2]),
            Err(ImageError::LensCorrection)
        ));
    }
}
