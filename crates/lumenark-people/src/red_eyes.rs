//! Finds eyes that are red from a flash (ADR-052).

use lumenark_image::{LinearImage, encode_srgb, red_eye_share};

use crate::{Circle, People};

/// Compared with the iris that was found, because its place is not exact.
const MARGIN: f32 = 1.5;

impl People {
    /// Find red pupils. `image` is the same photo, and can be larger than the one that was
    /// searched for people.
    pub fn red_eyes(&self, image: &LinearImage) -> Vec<Circle> {
        let [width, height] = [image.width() as f32, image.height() as f32];
        // From pixels in which the face was found to those of the image.
        let scale = width / self.size[0] as f32;
        let eyes = self.faces.iter().flat_map(|face| face.iris_circles());
        let circles = eyes.map(|(center, radius)| (center.map(|at| at * scale), radius * scale));
        circles
            .filter(|(center, radius)| is_red(image, *center, *radius))
            .map(|([x, y], radius)| Circle {
                center: [x / width, y / height],
                radius: MARGIN * radius / width,
            })
            .collect()
    }
}

/// Whether the middle of an iris is red, and much more than the skin around it. The limits were
/// chosen with 2440 eyes in photos with a free license.
fn is_red(image: &LinearImage, [x, y]: [f32; 2], radius: f32) -> bool {
    /// Where pupils are. Farther out, there are corners of eyes, which are often red.
    const PUPIL: f32 = 0.7;
    /// Where the skin around the eye is.
    const AROUND: [f32; 2] = [1.6, 3.0];
    /// How much stronger red is than green and blue, in encoded values.
    const LEAST_RED: f32 = 0.25;
    /// How much stronger it is than in the skin.
    const LEAST_DIFFERENCE: f32 = 0.1;
    /// How much of the middle has to be red. Pupils are small in bright light.
    const LEAST_SHARE: f32 = 0.08;
    /// Of the skin. If there is more red, the light or makeup is red.
    const MOST_AROUND: f32 = 0.1;

    let range = |center: f32, end: u32| {
        let first = (center - AROUND[1] * radius).floor().max(0.0) as u32;
        first..((center + AROUND[1] * radius).ceil().max(0.0) as u32).min(end)
    };
    // How red each place is, and whether it has the color of a red pupil.
    let mut pupil = Vec::new();
    let mut around = Vec::new();
    for row in range(y, image.height()) {
        for column in range(x, image.width()) {
            let distance = (column as f32 + 0.5 - x).hypot(row as f32 + 0.5 - y) / radius;
            let places = if distance <= PUPIL {
                &mut pupil
            } else if (AROUND[0]..AROUND[1]).contains(&distance) {
                &mut around
            } else {
                continue;
            };
            let [red, green, blue, _] = image.get(column, row).map(|value| value.max(0.0));
            let strength = encode_srgb(red) - encode_srgb(green.max(blue));
            places.push((strength, red_eye_share([red, green, blue]) > 0.5));
        }
    }
    around.sort_by(|(a, _), (b, _)| a.total_cmp(b));
    let Some((skin, _)) = around.get(around.len() / 2) else {
        return false;
    };
    let least = LEAST_RED.max(skin + LEAST_DIFFERENCE);
    let share = |places: &[(f32, bool)]| {
        let red = places
            .iter()
            .filter(|(red, is_eye)| *is_eye && *red > least);
        red.count() as f32 / places.len().max(1) as f32
    };
    share(&pupil) > LEAST_SHARE && share(&around) < MOST_AROUND
}

#[cfg(test)]
mod tests {
    use image::{Rgba, RgbaImage};

    use super::*;

    const RED: [u8; 3] = [200, 50, 55];
    const BROWN: [u8; 3] = [110, 70, 45];
    const SKIN: [u8; 3] = [225, 175, 150];

    /// An eye with a brown iris and something in its middle.
    fn eye(pupil: [u8; 3], pupil_radius: f32, skin: [u8; 3]) -> LinearImage {
        let image = RgbaImage::from_fn(120, 120, |x, y| {
            let distance = (x as f32 - 60.0).hypot(y as f32 - 60.0);
            let [red, green, blue] = if distance < pupil_radius {
                pupil
            } else if distance < 16.0 {
                BROWN
            } else {
                skin
            };
            Rgba([red, green, blue, 255])
        });
        image.into()
    }

    #[test]
    fn test_only_red_pupils_are_found() {
        let is_found = |image: &LinearImage| is_red(image, [60.0, 60.0], 16.0);
        assert!(is_found(&eye(RED, 8.0, SKIN)));
        assert!(is_found(&eye(RED, 5.0, SKIN)));
        assert!(!is_found(&eye([20, 18, 18], 8.0, SKIN)));
        assert!(!is_found(&eye(BROWN, 8.0, SKIN)));
        // Red light, and an eye at the border of the photo without skin around it.
        assert!(!is_found(&eye(RED, 8.0, RED)));
        assert!(!is_red(&eye(RED, 8.0, SKIN), [-90.0, 60.0], 16.0));
    }
}
