//! Correction of converging lines, as if the camera had been held level.

use serde::{Deserialize, Serialize};

use crate::geometry::Geometry;

/// Degrees that the camera is turned by for a value of 1.
const DEGREES: f64 = 0.3;
/// Focal length that is assumed, as a part of the photo's diagonal. It is that of a common
/// wide-angle lens (28 mm). Another one changes proportions by about a percent only.
const FOCAL_LENGTH: f64 = 0.647;

/// How to turn the camera afterwards. The directions are those of the photo after its quarter
/// turns and flips.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct Perspective {
    /// From -100 to 100. Above 0, the top gets wider, for buildings seen from below.
    pub vertical: f32,
    /// From -100 to 100. Above 0, the left side gets taller.
    pub horizontal: f32,
}

impl Perspective {
    pub const RANGE: std::ops::RangeInclusive<f32> = -100.0..=100.0;

    pub fn is_neutral(&self) -> bool {
        *self == Self::default()
    }
}

/// A corrected perspective for a photo of a certain size. Positions are in pixels of the photo
/// after its quarter turns, and seen from its center.
///
/// The center stays where it is, and the photo keeps its size there.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Tilt {
    /// Where the camera is turned to, with a length of 1.
    direction: [f64; 2],
    sin: f64,
    cos: f64,
    focal_length: f64,
}

impl Tilt {
    pub fn new(perspective: &Perspective, [width, height]: [f64; 2]) -> Self {
        let toward = [perspective.horizontal, perspective.vertical].map(f64::from);
        let length = toward[0].hypot(toward[1]);
        let (sin, cos) = (length * DEGREES).to_radians().sin_cos();
        Self {
            direction: if length > 0.0 {
                toward.map(|value| value / length)
            } else {
                [1.0, 0.0]
            },
            sin,
            cos,
            focal_length: FOCAL_LENGTH * width.hypot(height),
        }
    }

    /// Where a position or a step in the corrected photo is in the original one, multiplied by
    /// a weight. The last value is the change of the weight, which is 1 in the center.
    pub fn original(&self, position: [f64; 2]) -> [f64; 3] {
        let along = self.along(position);
        let [x, y] =
            [0, 1].map(|axis| position[axis] - (1.0 - self.cos) * along * self.direction[axis]);
        [x, y, -self.sin * along / self.focal_length]
    }

    /// Where a position in the original photo is in the corrected one.
    pub fn corrected(&self, position: [f64; 2]) -> [f64; 2] {
        let along = self.along(position);
        let weight = self.cos + self.sin * along / self.focal_length;
        [0, 1].map(|axis| {
            let part = along * self.direction[axis];
            (part + (position[axis] - part) * self.cos) / weight
        })
    }

    fn along(&self, position: [f64; 2]) -> f64 {
        position[0] * self.direction[0] + position[1] * self.direction[1]
    }
}

/// A line in the photo that should be exactly vertical or horizontal.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Guide {
    /// Both ends, as fractions of the photo.
    pub ends: [[f32; 2]; 2],
    /// Whether it should be vertical, and not horizontal.
    pub is_vertical: bool,
}

/// What may change to make guides straight.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Upright {
    /// Only the angle.
    Level,
    /// Vertical lines get parallel.
    Vertical,
    /// Horizontal lines get parallel.
    Horizontal,
    /// Both.
    Full,
}

impl Upright {
    /// What lines can tell. Two are needed to know where they meet.
    pub fn for_guides(guides: &[Guide]) -> Self {
        let vertical = guides.iter().filter(|guide| guide.is_vertical).count();
        let horizontal = guides.len() - vertical;
        match (vertical, horizontal) {
            (2.., 0) => Self::Vertical,
            (0, 2..) => Self::Horizontal,
            (2.., _) | (_, 2..) => Self::Full,
            _ => Self::Level,
        }
    }

    /// Whether angle, vertical, and horizontal may change.
    fn free(self) -> [bool; 3] {
        match self {
            Self::Level => [true, false, false],
            Self::Vertical => [true, true, false],
            Self::Horizontal => [true, false, true],
            Self::Full => [true; 3],
        }
    }
}

impl Geometry {
    /// How far a guide is from being straight: the sine of the angle, with a sign.
    pub fn slope_of(&self, guide: &Guide, photo: [u32; 2]) -> f64 {
        let [from, to] = guide.ends.map(|end| self.straightened(end, photo));
        let step = [to[0] - from[0], to[1] - from[1]];
        let length = step[0].hypot(step[1]).max(f64::EPSILON);
        let across = if guide.is_vertical { step[0] } else { step[1] };
        // Which end comes first makes no difference.
        let forward = if guide.is_vertical { step[1] } else { -step[0] };
        across / length * if forward < 0.0 { -1.0 } else { 1.0 }
    }

    /// Change angle and perspective so that guides become straight, as well as possible. The
    /// crop stays. `None` if that needs more than the allowed values.
    #[must_use]
    pub fn aligned(&self, guides: &[Guide], upright: Upright, photo: [u32; 2]) -> Option<Self> {
        const STEPS: usize = 12;
        /// Smaller changes make no visible difference.
        const CLOSE: f64 = 1e-3;
        /// For measuring how much a value changes the slopes.
        const SMALL: f64 = 0.01;
        /// Keeps values small that make no difference.
        const DAMPING: f64 = 1e-9;

        if guides.is_empty() {
            return None;
        }
        let free = upright.free();
        // In degrees.
        let mut values = [
            f64::from(self.angle),
            f64::from(self.perspective.vertical) * DEGREES,
            f64::from(self.perspective.horizontal) * DEGREES,
        ];
        let with = |values: [f64; 3]| Self {
            angle: values[0] as f32,
            perspective: Perspective {
                vertical: (values[1] / DEGREES) as f32,
                horizontal: (values[2] / DEGREES) as f32,
            },
            ..*self
        };
        for _ in 0..STEPS {
            let current = with(values);
            let changed: [Self; 3] = std::array::from_fn(|i| {
                let mut values = values;
                values[i] += SMALL;
                with(values)
            });
            // Least squares: the change that brings all slopes closest to 0.
            let mut matrix = [[0.0; 3]; 3];
            let mut target = [0.0; 3];
            for guide in guides {
                let slope = current.slope_of(guide, photo);
                let effect: [f64; 3] = std::array::from_fn(|i| {
                    if free[i] {
                        (changed[i].slope_of(guide, photo) - slope) / SMALL
                    } else {
                        0.0
                    }
                });
                for row in 0..3 {
                    target[row] -= effect[row] * slope;
                    for column in 0..3 {
                        matrix[row][column] += effect[row] * effect[column];
                    }
                }
            }
            for (i, row) in matrix.iter_mut().enumerate() {
                row[i] += DAMPING;
            }
            let change = solve(matrix, target);
            for (value, change) in values.iter_mut().zip(change) {
                // Large steps can miss the solution.
                *value += change.clamp(-10.0, 10.0);
            }
            if change.iter().all(|change| change.abs() < CLOSE) {
                break;
            }
        }
        let result = with(values);
        let range = Perspective::RANGE;
        let is_allowed = Self::ANGLE_RANGE.contains(&result.angle)
            && range.contains(&result.perspective.vertical)
            && range.contains(&result.perspective.horizontal);
        is_allowed.then_some(result)
    }
}

/// Solve three linear equations. The matrix must be symmetric and positive.
fn solve(matrix: [[f64; 3]; 3], target: [f64; 3]) -> [f64; 3] {
    let determinant = |m: [[f64; 3]; 3]| {
        m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
            - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
            + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0])
    };
    let whole = determinant(matrix);
    std::array::from_fn(|column| {
        let mut replaced = matrix;
        for (row, value) in replaced.iter_mut().zip(target) {
            row[column] = value;
        }
        let value = determinant(replaced) / whole;
        if value.is_finite() { value } else { 0.0 }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const PHOTO: [u32; 2] = [600, 400];

    fn guide(is_vertical: bool, from: [f32; 2], to: [f32; 2]) -> Guide {
        Guide {
            ends: [from, to],
            is_vertical,
        }
    }

    #[test]
    fn test_tilt_and_back() {
        let perspective = Perspective {
            vertical: 70.0,
            horizontal: -40.0,
        };
        let tilt = Tilt::new(&perspective, [600.0, 400.0]);
        for position in [[0.0, 0.0], [300.0, 200.0], [-300.0, 120.0]] {
            let [x, y] = tilt.corrected(position);
            let [x, y, weight] = tilt.original([x, y]);
            let weight = weight + 1.0;
            assert!((x / weight - position[0]).abs() < 1e-6);
            assert!((y / weight - position[1]).abs() < 1e-6);
        }
        assert_eq!(tilt.corrected([0.0; 2]), [0.0; 2]);
    }

    #[test]
    fn test_top_gets_wider() {
        let perspective = Perspective {
            vertical: 50.0,
            horizontal: 0.0,
        };
        let tilt = Tilt::new(&perspective, [600.0, 400.0]);
        assert!(tilt.corrected([100.0, -200.0])[0] > 110.0);
        assert!(tilt.corrected([100.0, 200.0])[0] < 90.0);
    }

    /// Lines of a photo that needs a known correction.
    #[test]
    fn test_guides_become_straight() {
        let vertical = [
            guide(true, [0.2, 0.9], [0.3, 0.1]),
            guide(true, [0.85, 0.2], [0.9, 0.8]),
        ];
        let horizontal = [
            guide(false, [0.1, 0.2], [0.9, 0.25]),
            guide(false, [0.9, 0.8], [0.1, 0.9]),
        ];
        let mut turned = Geometry::default();
        turned.turn(true);
        turned.flip();
        for (geometry, swaps) in [(Geometry::default(), false), (turned, true)] {
            for (vertical, horizontal) in [
                (&vertical[..], &[][..]),
                (&[], &horizontal),
                (&vertical, &horizontal[..1]),
                (&vertical[..1], &[]),
            ] {
                let mut guides = [vertical, horizontal].concat();
                for guide in &mut guides {
                    guide.is_vertical ^= swaps;
                }
                let upright = Upright::for_guides(&guides);
                let aligned = geometry.aligned(&guides, upright, PHOTO).unwrap();
                for guide in &guides {
                    let slope = aligned.slope_of(guide, PHOTO);
                    assert!(slope.abs() < 1e-4, "{slope} {upright:?} {aligned:?}");
                }
            }
        }
    }

    #[test]
    fn test_too_much_is_refused() {
        let guides = [
            guide(true, [0.1, 0.9], [0.45, 0.1]),
            guide(true, [0.9, 0.9], [0.55, 0.1]),
        ];
        let geometry = Geometry::default();
        assert_eq!(geometry.aligned(&guides, Upright::Vertical, PHOTO), None);
        assert_eq!(geometry.aligned(&[], Upright::Full, PHOTO), None);
    }
}
