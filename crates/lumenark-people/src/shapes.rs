//! Draws the parts of a face from its points.

use crate::crop::Crop;
use crate::faces::Face;

/// Points around each part, by their numbers in the network.
const EYES: [&[usize]; 2] = [
    &[
        33, 7, 163, 144, 145, 153, 154, 155, 133, 173, 157, 158, 159, 160, 161, 246,
    ],
    &[
        263, 249, 390, 373, 374, 380, 381, 382, 362, 398, 384, 385, 386, 387, 388, 466,
    ],
];
/// Around both eyes with their eyelids.
pub const EYE_SURROUNDINGS: [&[usize]; 2] = [
    &[
        130, 25, 110, 24, 23, 22, 26, 112, 243, 190, 56, 28, 27, 29, 30, 247,
    ],
    &[
        359, 255, 339, 254, 253, 252, 256, 341, 463, 414, 286, 258, 257, 259, 260, 467,
    ],
];
/// Both corners of each eye, and points of the lower and the upper eyelid that are above each other.
pub const EYELIDS: [([usize; 2], [[usize; 2]; 3]); 2] = [
    ([33, 133], [[144, 160], [145, 159], [153, 158]]),
    ([362, 263], [[380, 385], [374, 386], [373, 387]]),
];
/// The center, and four points around it.
const IRISES: [[usize; 5]; 2] = [[468, 469, 470, 471, 472], [473, 474, 475, 476, 477]];
const EYEBROWS: [&[usize]; 2] = [
    &[70, 63, 105, 66, 107, 55, 65, 52, 53, 46],
    &[300, 293, 334, 296, 336, 285, 295, 282, 283, 276],
];
const MOUTH: &[usize] = &[
    61, 146, 91, 181, 84, 17, 314, 405, 321, 375, 291, 409, 270, 269, 267, 0, 37, 39, 40, 185,
];
const INSIDE_MOUTH: &[usize] = &[
    78, 95, 88, 178, 87, 14, 317, 402, 318, 324, 308, 415, 310, 311, 312, 13, 82, 81, 80, 191,
];
/// Points around both nostrils.
const NOSTRILS: [&[usize]; 2] = [&[79, 166, 59, 238, 20], &[309, 392, 289, 458, 250]];
/// Something that shapes are drawn on, from 0.0 to 1.0.
pub struct Canvas {
    size: [usize; 2],
    pub values: Vec<f32>,
}

impl Canvas {
    pub fn new(size: [usize; 2]) -> Self {
        Self {
            size,
            values: vec![0.0; size[0] * size[1]],
        }
    }

    /// Change the pixels around `points`. `change` gets the old value and how much of the
    /// pixel is inside the shape.
    fn draw(
        &mut self,
        points: &[[f32; 2]],
        is_inside: impl Fn([f32; 2]) -> bool,
        change: impl Fn(f32, f32) -> f32,
    ) {
        /// Places in each pixel, in both directions.
        const STEPS: usize = 4;

        let limit = |axis: usize, start: f32, choose: fn(f32, f32) -> f32| {
            let values = points.iter().map(|point| point[axis]);
            values
                .fold(start, choose)
                .clamp(0.0, self.size[axis] as f32)
        };
        let from = [0, 1].map(|axis| limit(axis, f32::MAX, f32::min).floor() as usize);
        let to = [0, 1].map(|axis| limit(axis, f32::MIN, f32::max).ceil() as usize);
        for y in from[1]..to[1] {
            for x in from[0]..to[0] {
                let step = |start: usize, i: usize| start as f32 + (i as f32 + 0.5) / STEPS as f32;
                let places = (0..STEPS * STEPS).map(|i| [step(x, i % STEPS), step(y, i / STEPS)]);
                let inside = places.filter(|place| is_inside(*place)).count();
                let value = &mut self.values[y * self.size[0] + x];
                *value = change(*value, inside as f32 / (STEPS * STEPS) as f32);
            }
        }
    }

    pub fn add(&mut self, outline: &[[f32; 2]]) {
        self.draw(outline, |place| contains(outline, place), f32::max);
    }

    fn remove(&mut self, outline: &[[f32; 2]]) {
        let without = |old: f32, inside: f32| old.min(1.0 - inside);
        self.draw(outline, |place| contains(outline, place), without);
    }
}

/// Whether a line to the right crosses the outline an odd number of times.
fn contains(outline: &[[f32; 2]], [x, y]: [f32; 2]) -> bool {
    let next = outline.iter().cycle().skip(1);
    let crossings = outline.iter().zip(next).filter(|(a, b)| {
        (a[1] > y) != (b[1] > y) && x < a[0] + (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1])
    });
    crossings.count() % 2 == 1
}

impl Face {
    fn outline(&self, numbers: &[usize]) -> Vec<[f32; 2]> {
        numbers.iter().map(|number| self.points[*number]).collect()
    }

    pub fn eyes(&self, canvas: &mut Canvas) {
        for eye in EYES {
            canvas.add(&self.outline(eye));
        }
    }

    /// The center and the radius of both irises, also below the eyelids.
    pub fn iris_circles(&self) -> [([f32; 2], f32); 2] {
        IRISES.map(|[center, around @ ..]| {
            let [x, y] = self.points[center];
            let distances = around.map(|number| {
                let [a, b] = self.points[number];
                (a - x).hypot(b - y)
            });
            // Eyelids can move some of the points closer.
            ([x, y], distances.into_iter().fold(0.0, f32::max))
        })
    }

    /// Only what the eyelids do not cover.
    pub fn irises(&self, canvas: &mut Canvas) {
        for (eye, ([x, y], radius)) in EYES.into_iter().zip(self.iris_circles()) {
            let eye = self.outline(eye);
            let is_inside = |place: [f32; 2]| {
                (place[0] - x).hypot(place[1] - y) <= radius && contains(&eye, place)
            };
            canvas.draw(&eye, is_inside, f32::max);
        }
    }

    pub fn eyebrows(&self, canvas: &mut Canvas) {
        for eyebrow in EYEBROWS {
            canvas.add(&self.outline(eyebrow));
        }
    }

    pub fn lips(&self, canvas: &mut Canvas) {
        canvas.add(&self.outline(MOUTH));
        canvas.remove(&self.outline(INSIDE_MOUTH));
    }

    pub fn teeth(&self, canvas: &mut Canvas) {
        canvas.add(&self.outline(INSIDE_MOUTH));
    }

    /// Both nostrils with some space around them, and the shadow below the nose.
    pub fn nostrils(&self, canvas: &mut Canvas) {
        /// Compared with the face.
        const RADIUS: f32 = 0.045;

        for nostril in NOSTRILS {
            let points = self.outline(nostril);
            let sum = |axis: usize| points.iter().map(|point| point[axis]).sum::<f32>();
            let [x, y] = [0, 1].map(|axis| sum(axis) / points.len() as f32);
            let radius = RADIUS * self.size;
            let box_around = [[x - radius, y - radius], [x + radius, y + radius]];
            let is_inside = |place: [f32; 2]| (place[0] - x).hypot(place[1] - y) <= radius;
            canvas.draw(&box_around, is_inside, f32::max);
        }
    }

    /// Everything that is not skin.
    pub fn features(&self, canvas: &mut Canvas) {
        self.eyes(canvas);
        self.eyebrows(canvas);
        canvas.add(&self.outline(MOUTH));
    }

    /// Where hats are.
    pub fn area_above_eyes(&self, canvas: &mut Canvas) {
        const BETWEEN_EYES: usize = 168;

        self.area_above(canvas, BETWEEN_EYES);
    }

    /// Where glasses, face masks, and earrings are.
    pub fn area_above_chin(&self, canvas: &mut Canvas) {
        const CHIN: usize = 152;

        self.area_above(canvas, CHIN);
    }

    fn area_above(&self, canvas: &mut Canvas, point: usize) {
        /// Sizes of the face.
        const WIDTH: f32 = 1.6;
        const HEIGHT: f32 = 1.5;

        let crop = Crop {
            center: self.center,
            side: self.size,
            angle: self.angle,
        };
        let [_, bottom] = crop.to_crop(self.points[point]);
        let [left, right] = [0.5 - WIDTH / 2.0, 0.5 + WIDTH / 2.0];
        let top = 0.5 - HEIGHT;
        let corners = [[left, top], [right, top], [right, bottom], [left, bottom]];
        canvas.add(&corners.map(|corner| crop.to_photo(corner)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_drawing_an_outline() {
        let square = [[1.0, 1.0], [3.5, 1.0], [3.5, 3.0], [1.0, 3.0]];
        let mut canvas = Canvas::new([4, 4]);
        canvas.add(&square);
        assert_eq!(canvas.values[..4], [0.0; 4]);
        assert_eq!(canvas.values[4..8], [0.0, 1.0, 1.0, 0.5]);
        canvas.remove(&[[2.0, 0.0], [9.0, 0.0], [9.0, 9.0], [2.0, 9.0]]);
        assert_eq!(canvas.values[4..8], [0.0, 1.0, 0.0, 0.0]);
    }
}
