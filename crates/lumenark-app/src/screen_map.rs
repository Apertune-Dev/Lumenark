//! Where a photo lies on the screen, which can be turned, rotated, and mirrored.

use eframe::egui::{Pos2, Rect, Vec2, pos2, vec2};
use lumenark_core::{Frame, Geometry};

/// Maps positions on a photo, as fractions of its size, to the screen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScreenMap {
    frame: Frame,
    /// Where the top left corner of the result is.
    origin: Pos2,
    /// Points for a pixel of the result.
    scale: Vec2,
    /// Width and height of the photo in pixels.
    photo: Vec2,
}

impl ScreenMap {
    /// `shown` is where the result of `geometry` is drawn.
    pub fn new(shown: Rect, geometry: &Geometry, photo: [u32; 2]) -> Self {
        let output = geometry.output_size(photo);
        Self {
            frame: geometry.frame(photo),
            origin: shown.min,
            // Never 0, even if the window is tiny.
            scale: vec2(
                (shown.width() / output[0] as f32).max(1e-6),
                (shown.height() / output[1] as f32).max(1e-6),
            ),
            photo: photo.map(|side| side as f32).into(),
        }
    }

    pub fn to_screen(self, [x, y]: [f32; 2]) -> Pos2 {
        let pixel = [x * self.photo.x, y * self.photo.y];
        self.origin + Vec2::from(self.frame.from_photo(pixel)) * self.scale
    }

    /// Outside the photo, the values are below 0 or above 1, which is valid for masks.
    pub fn to_photo(self, position: Pos2) -> [f32; 2] {
        let pixel = (position - self.origin) / self.scale;
        (Vec2::from(self.frame.to_photo(pixel.into())) / self.photo).into()
    }

    /// The step between two positions on the photo, in its pixels.
    pub fn step_between(&self, from: [f32; 2], to: [f32; 2]) -> Vec2 {
        (Vec2::from(to) - Vec2::from(from)) * self.photo
    }

    /// The radius of a circle with this center and a point on it, as fractions of width and
    /// height.
    pub fn radius_between(&self, center: [f32; 2], edge: [f32; 2]) -> [f32; 2] {
        (Vec2::splat(self.step_between(center, edge).length()) / self.photo).into()
    }

    /// Add a step in pixels of the photo to a position.
    pub fn moved(&self, position: [f32; 2], step: Vec2) -> [f32; 2] {
        (Vec2::from(position) + step / self.photo).into()
    }

    /// The outline of an ellipse on the photo. The radii are fractions of width and height, and
    /// it is rotated clockwise.
    pub fn ellipse(&self, center: [f32; 2], radius: [f32; 2], degrees: f32) -> Vec<Pos2> {
        const PARTS: u8 = 64;

        let [across, down] = ellipse_axes(degrees);
        let radius = Vec2::from(radius) * self.photo;
        let point = |part: u8| {
            let angle = f32::from(part) / f32::from(PARTS) * std::f32::consts::TAU;
            let step = across * radius.x * angle.cos() + down * radius.y * angle.sin();
            self.to_screen(self.moved(center, step))
        };
        (0..PARTS).map(point).collect()
    }

    /// The radius on the screen of a small circle on the photo. It is a fraction of the width.
    pub fn radius_at(&self, center: [f32; 2], radius: f32) -> f32 {
        /// In pixels of the photo.
        const STEP: f32 = 1.0;

        let step = |step| self.to_screen(self.moved(center, step)) - self.to_screen(center);
        let (across, down) = (step(vec2(STEP, 0.0)), step(vec2(0.0, STEP)));
        let area = across.x * down.y - across.y * down.x;
        area.abs().sqrt() / STEP * radius * self.photo.x
    }

    /// The corners of the photo, in order around it.
    pub fn corners(&self) -> [Pos2; 4] {
        [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]].map(|corner| self.to_screen(corner))
    }
}

/// Directions of the two axes of an ellipse on the photo, for a clockwise rotation.
pub fn ellipse_axes(degrees: f32) -> [Vec2; 2] {
    let (sin, cos) = degrees.to_radians().sin_cos();
    [vec2(cos, sin), vec2(-sin, cos)]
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
        assert!((map.radius_at([0.3, 0.4], 0.5) - 200.0).abs() < 0.1);

        geometry.angle = 9.0;
        geometry.perspective.vertical = 50.0;
        let map = ScreenMap::new(shown, &geometry, [800, 400]);
        let [x, y] = map.to_photo(map.to_screen([0.2, 0.7]));
        assert!((x - 0.2).abs() < 1e-3 && (y - 0.7).abs() < 1e-3);
        // The top is wider. It is at the left of the original photo.
        assert!(map.radius_at([0.1, 0.5], 0.1) > 1.2 * map.radius_at([0.9, 0.5], 0.1));
    }
}
