//! Which part of a photo is shown, and how it is turned.

use serde::{Deserialize, Serialize};

use crate::perspective::{Perspective, Tilt};

/// Smallest side of a crop, as a fraction of the photo.
const MIN_SIDE: f32 = 0.02;
/// Allows for rounded numbers when checking whether a crop fits, in fractions.
const TOLERANCE: f64 = 1e-6;

/// Crop, straightening, perspective, turns, and flips.
///
/// The photo is flipped first, then turned. Then its perspective is corrected, and it is rotated
/// by `angle` around the center of the crop. `center` and `size` are fractions of the turned
/// photo. A corrected perspective stretches the photo beyond that size at some sides.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Geometry {
    /// Whether left and right are swapped.
    pub flipped: bool,
    /// Quarter turns clockwise, from 0 to 3.
    pub quarter_turns: u8,
    /// Clockwise rotation in degrees, see [`ANGLE_RANGE`](Self::ANGLE_RANGE).
    pub angle: f32,
    pub perspective: Perspective,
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
            perspective: Perspective::default(),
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
        let rotated = |step| self.unrotated(step);

        let corner = rotated([-output[0] / 2.0, -output[1] / 2.0]);
        let mut origin =
            [0, 1].map(|axis| f64::from(self.center[axis]) * turned[axis] + corner[axis]);
        if self.angle == 0.0 && self.perspective.is_neutral() {
            // Whole pixels keep the photo as sharp as it is.
            origin = origin.map(f64::round);
        }

        // Positions in the original perspective, multiplied by a weight.
        let tilt = Tilt::new(&self.perspective, turned);
        let original = |position: [f64; 2], weight: f64| {
            let [x, y, change] = tilt.original(position);
            let weight = weight + change;
            [
                x + weight * turned[0] / 2.0,
                y + weight * turned[1] / 2.0,
                weight,
            ]
        };
        let from_center = [0, 1].map(|axis| origin[axis] - turned[axis] / 2.0);
        let mut steps = [
            original(from_center, 1.0),
            original(rotated([1.0, 0.0]), 0.0),
            original(rotated([0.0, 1.0]), 0.0),
        ];

        // Undo the turns and the flip.
        let mut size = turned;
        for _ in 0..self.quarter_turns {
            steps = steps.map(|[x, y, weight]| [y, size[0] * weight - x, weight]);
            size = [size[1], size[0]];
        }
        if self.flipped {
            steps = steps.map(|[x, y, weight]| [size[0] * weight - x, y, weight]);
        }
        let [origin, across, down] = steps.map(|[x, y, _]| [x as f32, y as f32]);
        Frame {
            origin,
            across,
            down,
            weight: steps.map(|[.., weight]| weight as f32),
        }
    }

    /// Where a position in the photo, as fractions of its size, is after turning, correcting
    /// the perspective, and rotating. In pixels, seen from the center.
    pub(crate) fn straightened(&self, position: [f32; 2], photo: [u32; 2]) -> [f64; 2] {
        let mut size = photo.map(f64::from);
        let mut position = [0, 1].map(|axis| f64::from(position[axis]) * size[axis]);
        if self.flipped {
            position[0] = size[0] - position[0];
        }
        for _ in 0..self.quarter_turns {
            position = [size[1] - position[1], position[0]];
            size = [size[1], size[0]];
        }
        let from_center = [0, 1].map(|axis| position[axis] - size[axis] / 2.0);
        self.rotated(Tilt::new(&self.perspective, size).corrected(from_center))
    }

    /// Rotate by the angle.
    fn rotated(&self, [x, y]: [f64; 2]) -> [f64; 2] {
        let (sin, cos) = f64::from(self.angle).to_radians().sin_cos();
        [x * cos - y * sin, y * cos + x * sin]
    }

    /// Rotate back.
    fn unrotated(&self, [x, y]: [f64; 2]) -> [f64; 2] {
        let (sin, cos) = f64::from(self.angle).to_radians().sin_cos();
        [x * cos + y * sin, y * cos - x * sin]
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
        let Perspective {
            vertical,
            horizontal,
        } = &mut self.perspective;
        std::mem::swap(vertical, horizontal);
        let reversed = if clockwise { horizontal } else { vertical };
        *reversed = 0.0 - *reversed;
        self.quarter_turns = (self.quarter_turns + if clockwise { 1 } else { 3 }) % 4;
    }

    /// Swap left and right of what is shown.
    pub fn flip(&mut self) {
        self.flipped = !self.flipped;
        self.quarter_turns = (4 - self.quarter_turns) % 4;
        self.angle = -self.angle;
        self.perspective.horizontal = 0.0 - self.perspective.horizontal;
        self.center[0] = 1.0 - self.center[0];
    }

    /// The same turns, angle, and perspective, but showing the whole photo, with empty areas
    /// around it if it is no longer a rectangle.
    #[must_use]
    pub fn uncropped(&self, photo: [u32; 2]) -> Self {
        debug_assert!(
            photo[0] > 0 && photo[1] > 0,
            "uncropped requires positive photo dimensions: {photo:?}"
        );
        let turned = self.turned_size(photo).map(f64::from);
        let corners = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]
            .map(|corner| self.straightened(corner, photo));
        let limits = [0, 1].map(|axis| {
            let values = corners.iter().map(|corner| corner[axis]);
            [
                values.clone().fold(f64::MAX, f64::min),
                values.fold(f64::MIN, f64::max),
            ]
        });
        let center = self.unrotated(limits.map(|[from, to]| (from + to) / 2.0));
        Self {
            center: [0, 1].map(|axis| (center[axis] / turned[axis] + 0.5) as f32),
            size: [0, 1].map(|axis| ((limits[axis][1] - limits[axis][0]) / turned[axis]) as f32),
            ..*self
        }
    }

    /// The center of the crop after rotating. In pixels, seen from the center of the photo.
    fn rotated_center(&self, turned: [f64; 2]) -> [f64; 2] {
        self.rotated([0, 1].map(|axis| (f64::from(self.center[axis]) - 0.5) * turned[axis]))
    }

    /// The crop inside the result of [`uncropped`](Self::uncropped), as the top left and
    /// bottom right corner in fractions.
    pub fn rect(&self, photo: [u32; 2]) -> [[f32; 2]; 2] {
        let turned = self.turned_size(photo).map(f64::from);
        let whole = self.uncropped(photo);
        let (center, middle) = (self.rotated_center(turned), whole.rotated_center(turned));
        [-0.5, 0.5].map(|side| {
            [0, 1].map(|axis| {
                let corner = (center[axis] - middle[axis]) / turned[axis]
                    + side * f64::from(self.size[axis]);
                (corner / f64::from(whole.size[axis]) + 0.5) as f32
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
        let turned = self.turned_size(photo).map(f64::from);
        let whole = self.uncropped(photo);
        let middle = whole.rotated_center(turned);
        let center = self.unrotated([0, 1].map(|axis| {
            let part = f64::from(from[axis] + to[axis]) / 2.0 - 0.5;
            middle[axis] + part * f64::from(whole.size[axis]) * turned[axis]
        }));
        Self {
            center: [0, 1].map(|axis| (center[axis] / turned[axis] + 0.5) as f32),
            size: [0, 1].map(|axis| (to[axis] - from[axis]) * whole.size[axis]),
            ..*self
        }
    }

    /// Reduce the crop around its center until it does not reach beyond the photo.
    #[must_use]
    pub fn fitted(&self, photo: [u32; 2]) -> Self {
        // Room for the smallest crop.
        let inside = |value: f64| value.clamp(f64::from(MIN_SIDE), 1.0 - f64::from(MIN_SIDE));
        let center = if self.perspective.is_neutral() {
            self.center
                .map(|value| value.clamp(MIN_SIDE, 1.0 - MIN_SIDE))
        } else {
            let turned = self.turned_size(photo).map(f64::from);
            let tilt = Tilt::new(&self.perspective, turned);
            let from_center =
                [0, 1].map(|axis| (f64::from(self.center[axis]) - 0.5) * turned[axis]);
            let [x, y, change] = tilt.original(from_center);
            // Behind the camera, nothing can be seen.
            let weight = (1.0 + change).max(1e-3);
            let original = [x / weight, y / weight];
            let limited = [0, 1]
                .map(|axis| (inside(original[axis] / turned[axis] + 0.5) - 0.5) * turned[axis]);
            if limited == original {
                self.center
            } else {
                let center = tilt.corrected(limited);
                [0, 1].map(|axis| (center[axis] / turned[axis] + 0.5) as f32)
            }
        };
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
        let mut part = 1.0_f64;
        for (from, to) in self.room(photo).into_iter().zip(target.room(photo)) {
            if to < -TOLERANCE {
                part = part.min((from / (from - to)).max(0.0));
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

    /// The largest crop with the ratio of the photo and this angle and perspective, anywhere
    /// inside it.
    #[must_use]
    pub fn largest(&self, photo: [u32; 2]) -> Self {
        /// Each step leaves two thirds of the range.
        const STEPS: usize = 32;

        // The best position along a line has no other best ones beside it.
        fn best(from: f32, to: f32, value: &dyn Fn(f32) -> f64) -> f32 {
            let (mut from, mut to) = (from, to);
            for _ in 0..STEPS {
                let third = (to - from) / 3.0;
                if value(from + third) < value(to - third) {
                    from += third;
                } else {
                    to -= third;
                }
            }
            (from + to) / 2.0
        }

        let full = Self {
            size: [1.0; 2],
            ..*self
        };
        // How much of the full size fits around a center.
        let part = |center: [f32; 2]| {
            let whole = Self { center, ..full };
            let point = Self {
                size: [0.0; 2],
                ..whole
            };
            let room = point.room(photo).into_iter().zip(whole.room(photo));
            room.filter(|(point, corner)| corner < point)
                .map(|(point, corner)| point / (point - corner))
                .fold(f64::MAX, f64::min)
        };
        let whole = self.uncropped(photo);
        let limits = [0, 1].map(|axis| {
            let reach = whole.size[0].max(whole.size[1]);
            (whole.center[axis] - reach, whole.center[axis] + reach)
        });
        let y_for = |x: f32| best(limits[1].0, limits[1].1, &|y| part([x, y]));
        let x = best(limits[0].0, limits[0].1, &|x| part([x, y_for(x)]));
        let center = [x, y_for(x)];
        Self {
            center,
            size: [part(center).max(0.0) as f32; 2],
            ..full
        }
    }

    /// How far the corners of the crop are from each side of the photo. Below 0, they are
    /// outside. The values change evenly while a corner moves.
    fn room(&self, photo: [u32; 2]) -> [f64; 16] {
        let turned = self.turned_size(photo).map(f64::from);
        let tilt = Tilt::new(&self.perspective, turned);
        let half = [0, 1].map(|axis| f64::from(self.size[axis]) * turned[axis] / 2.0);
        let corners = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]].map(|side| {
            let offset = self.unrotated([side[0] * half[0], side[1] * half[1]]);
            let position = [0, 1]
                .map(|axis| (f64::from(self.center[axis]) - 0.5) * turned[axis] + offset[axis]);
            let [x, y, change] = tilt.original(position);
            let weight = 1.0 + change;
            let [x, y] = [x / turned[0], y / turned[1]];
            [
                weight / 2.0 + x,
                weight / 2.0 - x,
                weight / 2.0 + y,
                weight / 2.0 - y,
            ]
        });
        std::array::from_fn(|i| corners[i / 4][i % 4])
    }
}

/// Maps positions in the result to positions in the photo. All are in pixels.
///
/// Positions and steps have to be divided by the weight. It is 1 everywhere if the perspective is
/// not corrected.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frame {
    /// Where the top left corner of the result is in the photo.
    pub origin: [f32; 2],
    /// Step in the photo for one pixel to the right.
    pub across: [f32; 2],
    /// Step in the photo for one pixel down.
    pub down: [f32; 2],
    /// Weight of the top left corner, and its change for one pixel to the right and down.
    pub weight: [f32; 3],
}

impl Frame {
    /// Weights must be above 0. Smaller ones are far outside the photo.
    pub const LEAST_WEIGHT: f32 = 1e-3;

    /// Must match the shaders `combine.wgsl` and `sample.wgsl`.
    pub fn to_photo(self, [x, y]: [f32; 2]) -> [f32; 2] {
        let [start, across, down] = self.weight;
        let weight = (start + x * across + y * down).max(Self::LEAST_WEIGHT);
        [0, 1]
            .map(|axis| (self.origin[axis] + x * self.across[axis] + y * self.down[axis]) / weight)
    }

    /// The opposite of [`to_photo`](Self::to_photo).
    pub fn from_photo(&self, position: [f32; 2]) -> [f32; 2] {
        let [start, across, down] = self.weight;
        let part = |axis: usize| {
            (
                self.across[axis] - position[axis] * across,
                self.down[axis] - position[axis] * down,
                position[axis] * start - self.origin[axis],
            )
        };
        let ((a, b, x), (c, d, y)) = (part(0), part(1));
        let determinant = a * d - b * c;
        [(x * d - b * y) / determinant, (a * y - x * c) / determinant]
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
                let is_inside = |value: &f64| *value >= -1e-4;
                assert!(fitted.room(PHOTO).iter().all(is_inside));
            }
            let square = geometry.with_ratio(1.0, PHOTO).output_size(PHOTO);
            assert!(square[0].abs_diff(square[1]) <= 1, "{square:?}");
        }
        assert_eq!(Geometry::default().fitted(PHOTO), Geometry::default());
    }

    #[test]
    fn test_perspective() {
        let mut geometry = Geometry {
            angle: 5.0,
            perspective: Perspective {
                vertical: 60.0,
                horizontal: -30.0,
            },
            center: [0.45, 0.5],
            size: [0.4, 0.5],
            ..Geometry::default()
        };
        // The same place of the photo stays at the same place of the crop.
        let corner = |geometry: &Geometry| geometry.frame(PHOTO).to_photo([30.0, 20.0]);
        let mut all = vec![corner(&geometry)];
        for _ in 0..3 {
            geometry.turn(true);
            all.push(corner(&geometry));
            let frame = geometry.frame(PHOTO);
            let position = [70.0, 90.0];
            assert_close(frame.from_photo(frame.to_photo(position)), position);
        }
        geometry.turn(true);
        assert_close(corner(&geometry), all[0]);
        geometry.flip();
        let [width, _] = geometry.output_size(PHOTO);
        let mirrored = [width as f32 - 30.0, 20.0];
        assert_close(geometry.frame(PHOTO).to_photo(mirrored), all[0]);
        geometry.flip();
        // One turn to the right puts the bottom left corner to the top left.
        geometry.turn(true);
        let [width, _] = geometry.output_size(PHOTO);
        let turned = [width as f32 - 20.0, 30.0];
        assert_close(geometry.frame(PHOTO).to_photo(turned), all[0]);
    }

    #[test]
    fn test_crop_with_a_corrected_perspective() {
        for (angle, vertical, horizontal) in
            [(0.0, 60.0, 0.0), (10.0, -100.0, 100.0), (-3.0, 0.0, -40.0)]
        {
            let geometry = Geometry {
                angle,
                perspective: Perspective {
                    vertical,
                    horizontal,
                },
                ..Geometry::default()
            };
            let is_inside = |geometry: &Geometry| geometry.room(PHOTO).iter().all(|v| *v > -1e-4);
            assert!(!is_inside(&geometry));
            let fitted = geometry.fitted(PHOTO);
            let largest = geometry.largest(PHOTO);
            assert!(is_inside(&fitted) && is_inside(&largest), "{largest:?}");
            assert!(largest.size[0] >= fitted.size[0] && fitted.size[0] > 0.2);
            let far = Geometry {
                center: [3.0, -2.0],
                ..geometry
            };
            assert!(is_inside(&far.fitted(PHOTO)));

            // The whole photo is inside of what is shown without a crop.
            let whole = geometry.uncropped(PHOTO);
            let size = whole.output_size(PHOTO).map(|side| side as f32);
            let frame = whole.frame(PHOTO);
            for corner in [[0.0, 0.0], [600.0, 0.0], [600.0, 400.0], [0.0, 400.0]] {
                let shown = frame.from_photo(corner);
                assert!((0..2).all(|i| (-1.0..=size[i] + 1.0).contains(&shown[i])));
            }
            let restored = largest.with_rect(largest.rect(PHOTO), PHOTO);
            assert_close(restored.center, largest.center);
            assert_close(restored.size, largest.size);
        }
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
