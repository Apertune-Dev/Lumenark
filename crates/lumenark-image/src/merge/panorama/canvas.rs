//! The picture that a panorama is drawn on: which direction of the world is where.

use super::camera::{Vector, normalized};

/// How the world around the camera becomes flat.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Projection {
    /// The best one for how much the photos show.
    #[default]
    Automatic,
    /// Straight lines stay straight, like in a photo. Only for views that are not very wide.
    Perspective,
    /// Upright lines stay straight. For wide views.
    Cylinder,
    /// Also for views from the ground to the sky.
    Sphere,
}

impl Projection {
    pub const ALL: [Self; 4] = [
        Self::Automatic,
        Self::Perspective,
        Self::Cylinder,
        Self::Sphere,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Automatic => "Automatic",
            Self::Perspective => "Perspective",
            Self::Cylinder => "Cylinder",
            Self::Sphere => "Sphere",
        }
    }

    /// Choose one for a view that reaches this far to the sides, and up or down, in radians.
    fn chosen(self, side: f64, height: f64) -> Self {
        match self {
            Self::Automatic if side < 0.62 && height < 0.62 => Self::Perspective,
            Self::Automatic if height < 0.8 => Self::Cylinder,
            Self::Automatic => Self::Sphere,
            other => other,
        }
    }

    /// Where a direction is, for a focal length of 1. `None` where the projection has no end.
    fn place(self, [x, y, z]: Vector) -> Option<[f64; 2]> {
        /// About 75° from the middle.
        const FAR: f64 = 3.7;
        let across = x.hypot(z);
        match self {
            Self::Automatic | Self::Perspective => {
                let is_near = z > 0.0 && x.abs() < FAR * z && y.abs() < FAR * z;
                is_near.then_some([x / z, y / z])
            }
            Self::Cylinder => (y.abs() < FAR * across).then(|| [x.atan2(z), y / across]),
            Self::Sphere => Some([x.atan2(z), y.atan2(across)]),
        }
    }

    fn direction(self, [u, v]: [f64; 2]) -> Vector {
        match self {
            Self::Automatic | Self::Perspective => normalized([u, v, 1.0]),
            Self::Cylinder => {
                let (sin, cos) = u.sin_cos();
                normalized([sin, v, cos])
            }
            Self::Sphere => {
                let ((sin, cos), (down, level)) = (u.sin_cos(), v.sin_cos());
                [sin * level, down, cos * level]
            }
        }
    }
}

/// Longer sides are not possible in many applications.
const LONGEST: f64 = 60_000.0;
/// More would not fit into the memory of many computers.
const MOST_PIXELS: f64 = 200e6;

#[derive(Debug, Clone)]
pub(super) struct Canvas {
    projection: Projection,
    /// Pixels for one radian in the middle.
    pub scale: f64,
    /// The place of the first pixel for a focal length of 1.
    start: [f64; 2],
    pub width: u32,
    pub height: u32,
}

impl Canvas {
    /// A canvas for everything that is in these directions. `scale` is how many pixels the photos have for one radian.
    pub fn new(projection: Projection, directions: &[Vector], scale: f64) -> Self {
        let farthest = |[x, y, z]: Vector| [x.atan2(z).abs(), y.atan2(x.hypot(z)).abs()];
        let [side, height] = directions
            .iter()
            .map(|direction| farthest(*direction))
            .fold([0.0_f64; 2], |[a, b], [x, y]| [a.max(x), b.max(y)]);
        let projection = projection.chosen(side, height);
        let mut range = [[f64::MAX; 2], [f64::MIN; 2]];
        for place in directions.iter().filter_map(|d| projection.place(*d)) {
            for k in 0..2 {
                range[0][k] = range[0][k].min(place[k]);
                range[1][k] = range[1][k].max(place[k]);
            }
        }
        let size = [0, 1].map(|k| (range[1][k] - range[0][k]).max(1e-3));
        let scale = scale
            .min(LONGEST / size[0].max(size[1]))
            .min((MOST_PIXELS / (size[0] * size[1])).sqrt());
        let [width, height] = size.map(|size| ((size * scale) as u32).max(1));
        Self {
            projection,
            scale,
            start: range[0],
            width,
            height,
        }
    }

    pub fn projection(&self) -> Projection {
        self.projection
    }

    pub fn direction(&self, [x, y]: [f64; 2]) -> Vector {
        let place = [
            self.start[0] + (x + 0.5) / self.scale,
            self.start[1] + (y + 0.5) / self.scale,
        ];
        self.projection.direction(place)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view(side: f64, height: f64) -> Vec<Vector> {
        let ends = [-1.0, 0.0, 1.0];
        let all = ends
            .iter()
            .flat_map(|x| ends.iter().map(move |y| (x * side, y * height)));
        all.map(|(x, y)| Projection::Sphere.direction([x, y]))
            .collect()
    }

    #[test]
    fn test_projections_go_both_ways() {
        for projection in Projection::ALL {
            let canvas = Canvas::new(projection, &view(0.5, 0.4), 1000.0);
            for place in [[0.0, 0.0], [321.0, 77.0], [900.0, 500.0]] {
                let found = canvas.projection.place(canvas.direction(place)).unwrap();
                let [x, y] = [0, 1].map(|k| (found[k] - canvas.start[k]) * canvas.scale - 0.5);
                assert!((x - place[0]).abs() < 1e-6 && (y - place[1]).abs() < 1e-6);
            }
        }
    }

    #[test]
    fn test_automatic_projection() {
        let chosen = |side, height| {
            Canvas::new(Projection::Automatic, &view(side, height), 1000.0).projection()
        };
        assert_eq!(chosen(0.5, 0.3), Projection::Perspective);
        assert_eq!(chosen(1.5, 0.4), Projection::Cylinder);
        assert_eq!(chosen(1.5, 1.2), Projection::Sphere);
    }

    #[test]
    fn test_size_is_limited() {
        let canvas = Canvas::new(Projection::Sphere, &view(3.1, 1.5), 20_000.0);
        assert!(f64::from(canvas.width) <= LONGEST);
        assert!(f64::from(canvas.width) * f64::from(canvas.height) <= MOST_PIXELS);
        assert!(canvas.width > canvas.height);
    }
}
