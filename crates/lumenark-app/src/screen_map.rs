//! Where a photo lies on the screen, which can be turned, rotated, and mirrored.

use eframe::egui::{Pos2, Rect, Vec2, pos2, vec2};
use lumenark_core::Geometry;

/// Maps positions on a photo, as fractions of its size, to the screen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScreenMap {
    /// The top left corner of the photo before turning.
    origin: Pos2,
    /// From there to the top right corner.
    across: Vec2,
    /// From there to the bottom left corner.
    down: Vec2,
}

impl ScreenMap {
    /// `shown` is where the result of `geometry` is drawn.
    pub fn new(shown: Rect, geometry: &Geometry, photo: [u32; 2]) -> Self {
        let frame = geometry.frame(photo);
        let output = geometry.output_size(photo);
        let scale = vec2(
            shown.width() / output[0] as f32,
            shown.height() / output[1] as f32,
        );
        let to_screen = |position| shown.min + Vec2::from(frame.from_photo(position)) * scale;
        let [width, height] = photo.map(|side| side as f32);
        let origin = to_screen([0.0, 0.0]);
        Self {
            origin,
            across: to_screen([width, 0.0]) - origin,
            down: to_screen([0.0, height]) - origin,
        }
    }

    pub fn to_screen(self, [x, y]: [f32; 2]) -> Pos2 {
        self.origin + self.across * x + self.down * y
    }

    /// Outside the photo, the values are below 0 or above 1, which is valid for masks.
    pub fn to_photo(self, position: Pos2) -> [f32; 2] {
        let offset = position - self.origin;
        // Both sides are at a right angle.
        [self.across, self.down].map(|side| {
            let length_sq = side.length_sq();
            if length_sq < 1e-10 {
                // Degenerate side (zero-size screen rect); return 0 to avoid NaN.
                0.0
            } else {
                offset.dot(side) / length_sq
            }
        })
    }

    /// Width and height of the photo in points.
    pub fn size(&self) -> Vec2 {
        vec2(self.across.length(), self.down.length())
    }

    /// Directions to the right and down on the photo.
    pub fn directions(&self) -> [Vec2; 2] {
        [self.across.normalized(), self.down.normalized()]
    }

    /// The corners of the photo, in order around it.
    pub fn corners(&self) -> [Pos2; 4] {
        [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]].map(|corner| self.to_screen(corner))
    }
}

/// The rectangle between two positions, given as fractions of `whole`.
pub fn rect_within(whole: Rect, [from, to]: [[f32; 2]; 2]) -> Rect {
    let place = |[x, y]: [f32; 2]| {
        pos2(
            whole.min.x + x * whole.width(),
            whole.min.y + y * whole.height(),
        )
    };
    Rect::from_min_max(place(from), place(to))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_turned_photo() {
        let shown = Rect::from_min_size(pos2(100.0, 50.0), vec2(200.0, 400.0));
        let mut geometry = Geometry::default();
        geometry.turn(true);
        let map = ScreenMap::new(shown, &geometry, [800, 400]);
        // Clockwise, the top left corner moves to the right.
        assert_eq!(map.to_screen([0.0, 0.0]), shown.right_top());
        assert_eq!(map.to_screen([1.0, 0.0]), shown.right_bottom());
        assert_eq!(map.to_photo(shown.center()), [0.5, 0.5]);
        assert_eq!(map.size(), vec2(400.0, 200.0));
        assert_eq!(map.directions(), [vec2(0.0, 1.0), vec2(-1.0, 0.0)]);

        geometry.angle = 9.0;
        let map = ScreenMap::new(shown, &geometry, [800, 400]);
        let [x, y] = map.to_photo(map.to_screen([0.2, 0.7]));
        assert!((x - 0.2).abs() < 1e-3 && (y - 0.7).abs() < 1e-3);
    }
}
