//! Which part of a photo is shown, and how it is turned.

use serde::{Deserialize, Serialize};

/// Smallest side of a crop, as a fraction of the photo.
const MIN_SIDE: f32 = 0.02;
/// Allows for rounded numbers when checking whether a crop fits, in fractions.
const TOLERANCE: f64 = 1e-6;

/// Crop, straightening, turns, and flips.
///
/// The photo is flipped first, then turned, then rotated by `angle` around the center of
/// the crop. `center` and `size` are fractions of the turned photo.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Geometry {
    /// Whether left and right are swapped.
    pub flipped: bool,
    /// Quarter turns clockwise, from 0 to 3.
    pub quarter_turns: u8,
    /// Clockwise rotation in degrees, see [`ANGLE_RANGE`](Self::ANGLE_RANGE).
    pub angle: f32,
    /// Center of the crop.
    pub center: [f32; 2],
    /// Width and height of the crop.
    pub size: [f32; 2],
}

impl Default for Geometry {
    fn default() -> Self {
        Self {
            flipped: false,
            quarter_turns: 0,
            angle: 0.0,
            center: [0.5; 2],
            size: [1.0; 2],
        }
    }
}

impl Geometry {
    /// Angles offered to users, in degrees.
    pub const ANGLE_RANGE: std::ops::RangeInclusive<f32> = -45.0..=45.0;

    pub fn is_neutral(&self) -> bool {
        *self == Self::default()
    }

    /// Size of the photo after the quarter turns.
    pub fn turned_size(&self, [width, height]: [u32; 2]) -> [f32; 2] {
        let (width, height) = (width as f32, height as f32);
        if self.quarter_turns.is_multiple_of(2) {
            [width, height]
        } else {
            [height, width]
        }
    }

    /// Width and height of the result in pixels.
    pub fn output_size(&self, photo: [u32; 2]) -> [u32; 2] {
        let turned = self.turned_size(photo);
        [0, 1].map(|axis| ((turned[axis] * self.size[axis]).round() as u32).max(1))
    }

    /// Where the pixels of the result come from.
    pub fn frame(&self, photo: [u32; 2]) -> Frame {
        let turned = self.turned_size(photo).map(f64::from);
        let output = self.output_size(photo).map(f64::from);
        let (sin, cos) = f64::from(self.angle).to_radians().sin_cos();
        let rotated = |[x, y]: [f64; 2]| [x * cos + y * sin, y * cos - x * sin];

        let corner = rotated([-output[0] / 2.0, -output[1] / 2.0]);
        let mut origin =
            [0, 1].map(|axis| f64::from(self.center[axis]) * turned[axis] + corner[axis]);
        if self.angle == 0.0 {
            // Whole pixels keep the photo as sharp as it is.
            origin = origin.map(f64::round);
        }

        // Undo the turns and the flip.
        let mut size = turned;
        let mut across = rotated([1.0, 0.0]);
        let mut down = rotated([0.0, 1.0]);
        for _ in 0..self.quarter_turns {
            origin = [origin[1], size[0] - origin[0]];
            across = [across[1], -across[0]];
            down = [down[1], -down[0]];
            size = [size[1], size[0]];
        }
        if self.flipped {
            origin[0] = size[0] - origin[0];
            across[0] = -across[0];
            down[0] = -down[0];
        }
        let single = |[x, y]: [f64; 2]| [x as f32, y as f32];
        Frame {
            origin: single(origin),
            across: single(across),
            down: single(down),
        }
    }

    /// Turn what is shown by a quarter.
    pub fn turn(&mut self, clockwise: bool) {
        let [x, y] = self.center;
        self.center = if clockwise {
            [1.0 - y, x]
        } else {
            [y, 1.0 - x]
        };
        self.size.swap(0, 1);
        self.quarter_turns = (self.quarter_turns + if clockwise { 1 } else { 3 }) % 4;
    }

    /// Swap left and right of what is shown.
    pub fn flip(&mut self) {
        self.flipped = !self.flipped;
        self.quarter_turns = (4 - self.quarter_turns) % 4;
        self.angle = -self.angle;
        self.center[0] = 1.0 - self.center[0];
    }

    /// The same turns and angle, but showing the whole photo, with empty corners around
    /// it if it is rotated.
    #[must_use]
    pub fn uncropped(&self, photo: [u32; 2]) -> Self {
        debug_assert!(
            photo[0] > 0 && photo[1] > 0,
            "uncropped requires positive photo dimensions: {photo:?}"
        );
        let [width, height] = self.turned_size(photo);
        let (sin, cos) = self.angle.to_radians().sin_cos();
        let (sin, cos) = (sin.abs(), cos.abs());
        Self {
            center: [0.5; 2],
            size: [
                (width * cos + height * sin) / width,
                (width * sin + height * cos) / height,
            ],
            ..*self
        }
    }

    /// The crop inside the result of [`uncropped`](Self::uncropped), as the top left and
    /// bottom right corner in fractions.
    pub fn rect(&self, photo: [u32; 2]) -> [[f32; 2]; 2] {
        let turned = self.turned_size(photo);
        let whole = self.uncropped(photo).size;
        let (sin, cos) = self.angle.to_radians().sin_cos();
        let [x, y] = [0, 1].map(|axis| (self.center[axis] - 0.5) * turned[axis]);
        let center = [x * cos - y * sin, y * cos + x * sin];
        [-0.5, 0.5].map(|side| {
            [0, 1].map(|axis| {
                let corner = center[axis] / turned[axis] + side * self.size[axis];
                corner / whole[axis] + 0.5
            })
        })
    }

    /// The opposite of [`rect`](Self::rect). It can reach beyond the photo.
    #[must_use]
    pub fn with_rect(&self, [from, to]: [[f32; 2]; 2], photo: [u32; 2]) -> Self {
        debug_assert!(
            from[0] <= to[0] && from[1] <= to[1],
            "with_rect requires normalized coordinates: from={from:?} to={to:?}"
        );
        debug_assert!(
            photo[0] > 0 && photo[1] > 0,
            "with_rect requires positive photo dimensions: {photo:?}"
        );
        let turned = self.turned_size(photo);
        let whole = self.uncropped(photo).size;
        let (sin, cos) = self.angle.to_radians().sin_cos();
        let [x, y] =
            [0, 1].map(|axis| ((from[axis] + to[axis]) / 2.0 - 0.5) * whole[axis] * turned[axis]);
        let center = [x * cos + y * sin, y * cos - x * sin];
        Self {
            center: [0, 1].map(|axis| center[axis] / turned[axis] + 0.5),
            size: [0, 1].map(|axis| (to[axis] - from[axis]) * whole[axis]),
            ..*self
        }
    }

    /// Reduce the crop around its center until it does not reach beyond the photo.
    #[must_use]
    pub fn fitted(&self, photo: [u32; 2]) -> Self {
        let mut center = self.center.map(|value| value.clamp(0.0, 1.0));
        for axis in [0, 1] {
            // Room for the smallest crop.
            center[axis] = center[axis].clamp(MIN_SIDE, 1.0 - MIN_SIDE);
        }
        let point = Self {
            center,
            size: [0.0; 2],
            ..*self
        };
        let wanted = Self { center, ..*self };
        point.toward(&wanted, photo)
    }

    /// The largest crop with this center and ratio of width to height.
    #[must_use]
    pub fn with_ratio(&self, ratio: f32, photo: [u32; 2]) -> Self {
        let [width, height] = self.turned_size(photo);
        // Larger than the photo in both directions.
        let side = 2.0 * (width + height) * ratio.max(1.0 / ratio);
        Self {
            size: [side / width, side / ratio / height],
            ..*self
        }
        .fitted(photo)
    }

    /// Change the crop to that of `target`, or as far as the photo reaches.
    ///
    /// The angle and the turns must be the same.
    #[must_use]
    pub fn toward(&self, target: &Self, photo: [u32; 2]) -> Self {
        let from = self.corners(photo);
        let to = target.corners(photo);
        let mut part = 1.0_f64;
        for (from, to) in from.iter().flatten().zip(to.iter().flatten()) {
            let change = to - from;
            if *to > 1.0 + TOLERANCE {
                part = part.min(((1.0 - from) / change).max(0.0));
            } else if *to < -TOLERANCE {
                part = part.min((-from / change).max(0.0));
            }
        }
        let part = part as f32;
        let mix = |from: [f32; 2], to: [f32; 2]| {
            [0, 1].map(|axis| from[axis] + (to[axis] - from[axis]) * part)
        };
        Self {
            center: mix(self.center, target.center),
            size: mix(self.size, target.size),
            ..*self
        }
    }

    /// Corners of the crop as fractions of the turned photo.
    fn corners(&self, photo: [u32; 2]) -> [[f64; 2]; 4] {
        let [width, height] = self.turned_size(photo).map(f64::from);
        let (sin, cos) = f64::from(self.angle).to_radians().sin_cos();
        let half = [
            f64::from(self.size[0]) * width / 2.0,
            f64::from(self.size[1]) * height / 2.0,
        ];
        [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]].map(|[right, bottom]| {
            let (x, y) = (right * half[0], bottom * half[1]);
            [
                f64::from(self.center[0]) + (x * cos + y * sin) / width,
                f64::from(self.center[1]) + (y * cos - x * sin) / height,
            ]
        })
    }
}

/// Maps positions in the result to positions in the photo. All are in pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frame {
    /// Where the top left corner of the result is in the photo.
    pub origin: [f32; 2],
    /// Step in the photo for one pixel to the right.
    pub across: [f32; 2],
    /// Step in the photo for one pixel down.
    pub down: [f32; 2],
}

impl Frame {
    pub fn to_photo(self, [x, y]: [f32; 2]) -> [f32; 2] {
        [0, 1].map(|axis| self.origin[axis] + x * self.across[axis] + y * self.down[axis])
    }

    /// The opposite of [`to_photo`](Self::to_photo).
    pub fn from_photo(&self, position: [f32; 2]) -> [f32; 2] {
        let offset = [0, 1].map(|axis| position[axis] - self.origin[axis]);
        // Both steps have a length of 1 and are at a right angle.
        [self.across, self.down].map(|step| offset[0] * step[0] + offset[1] * step[1])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PHOTO: [u32; 2] = [600, 400];

    fn assert_close(actual: [f32; 2], expected: [f32; 2]) {
        let is_close = (0..2).all(|i| (actual[i] - expected[i]).abs() < 1e-2);
        assert!(is_close, "{actual:?} instead of {expected:?}");
    }

    #[test]
    fn test_neutral() {
        let geometry = Geometry::default();
        assert!(geometry.is_neutral());
        assert_eq!(geometry.output_size(PHOTO), PHOTO);
        assert_eq!(geometry.frame(PHOTO).to_photo([7.0, 9.0]), [7.0, 9.0]);
    }

    #[test]
    fn test_turns_and_flips() {
        let mut geometry = Geometry::default();
        geometry.turn(true);
        assert_eq!(geometry.output_size(PHOTO), [400, 600]);
        // Clockwise, the bottom left corner moves to the top left.
        assert_close(geometry.frame(PHOTO).to_photo([0.0, 0.0]), [0.0, 400.0]);
        assert_close(geometry.frame(PHOTO).to_photo([400.0, 0.0]), [0.0, 0.0]);
        // Now the top left one is there.
        geometry.flip();
        assert_close(geometry.frame(PHOTO).to_photo([0.0, 0.0]), [0.0, 0.0]);
        assert_close(geometry.frame(PHOTO).to_photo([400.0, 0.0]), [0.0, 400.0]);
    }

    /// What is in the middle of the crop must stay there.
    #[test]
    fn test_crop_follows_turns_and_flips() {
        let mut geometry = Geometry {
            angle: 10.0,
            center: [0.4, 0.6],
            size: [0.3, 0.2],
            ..Geometry::default()
        };
        let center = |geometry: &Geometry| {
            let [width, height] = geometry.output_size(PHOTO).map(|side| side as f32 / 2.0);
            geometry.frame(PHOTO).to_photo([width, height])
        };
        let before = geometry;
        assert_close(center(&geometry), [240.0, 240.0]);
        for step in 0..12 {
            match step % 3 {
                0 => geometry.turn(true),
                1 => geometry.flip(),
                _ => geometry.turn(false),
            }
            assert_close(center(&geometry), [240.0, 240.0]);
        }
        assert_eq!(geometry.output_size(PHOTO), before.output_size(PHOTO));
    }

    #[test]
    fn test_angle_is_clockwise() {
        let geometry = Geometry {
            angle: 30.0,
            ..Geometry::default()
        };
        // Something to the right of the center moves down.
        let [x, y] = geometry.frame(PHOTO).from_photo([400.0, 200.0]);
        assert!(x < 400.0 && y > 200.0);
        let position = [123.0, 45.0];
        let frame = geometry.frame(PHOTO);
        assert_close(frame.to_photo(frame.from_photo(position)), position);
    }

    #[test]
    fn test_crop_stays_inside_the_photo() {
        for angle in [-45.0, -3.0, 0.0, 20.0] {
            let geometry = Geometry {
                angle,
                ..Geometry::default()
            };
            for center in [[0.5, 0.5], [0.1, 0.9], [2.0, 0.5]] {
                let fitted = Geometry { center, ..geometry }.fitted(PHOTO);
                assert!(fitted.size.iter().all(|side| *side > 0.0));
                let is_inside = |value: &f64| (-1e-4..=1.0 + 1e-4).contains(value);
                assert!(fitted.corners(PHOTO).iter().flatten().all(is_inside));
            }
            let square = geometry.with_ratio(1.0, PHOTO).output_size(PHOTO);
            assert!(square[0].abs_diff(square[1]) <= 1, "{square:?}");
        }
        assert_eq!(Geometry::default().fitted(PHOTO), Geometry::default());
    }

    #[test]
    fn test_moving_stops_at_the_edge() {
        let crop = Geometry {
            size: [0.5, 0.5],
            ..Geometry::default()
        };
        let target = Geometry {
            center: [1.0, 0.5],
            ..crop
        };
        let moved = crop.toward(&target, PHOTO);
        assert_close(moved.center, [0.75, 0.5]);
        assert_eq!(moved.size, crop.size);
    }

    #[test]
    fn test_uncropped_contains_the_rotated_photo() {
        let geometry = Geometry {
            angle: 90.0,
            size: [0.1, 0.1],
            ..Geometry::default()
        };
        assert_eq!(geometry.uncropped(PHOTO).output_size(PHOTO), [400, 600]);
    }

    #[test]
    fn test_rect_and_back() {
        assert_eq!(Geometry::default().rect(PHOTO), [[0.0; 2], [1.0; 2]]);
        let geometry = Geometry {
            quarter_turns: 1,
            angle: 12.0,
            center: [0.4, 0.55],
            size: [0.3, 0.2],
            ..Geometry::default()
        };
        let rect = geometry.rect(PHOTO);
        let restored = geometry.with_rect(rect, PHOTO);
        assert_close(restored.center, geometry.center);
        assert_close(restored.size, geometry.size);

        // Both ways to the corner of the crop lead to the same place in the photo.
        let whole = geometry.uncropped(PHOTO);
        let turned = whole.turned_size(PHOTO);
        let corner = [0, 1].map(|axis| rect[0][axis] * whole.size[axis] * turned[axis]);
        let expected = geometry.frame(PHOTO).to_photo([0.0, 0.0]);
        let actual = whole.frame(PHOTO).to_photo(corner);
        assert!((actual[0] - expected[0]).hypot(actual[1] - expected[1]) < 1.5);
    }
}
