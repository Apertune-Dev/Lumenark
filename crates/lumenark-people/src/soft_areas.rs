//! Parts of a face without an edge of their own: the skin below the eyes, and what stands out
//! or lies back. They are drawn from the points of the face and fade out (ADR-071).

use lumenark_core::PersonPart;

use crate::People;
use crate::faces::Face;
use crate::plane::Plane;
use crate::shapes::{Canvas, EYE_SURROUNDINGS};

/// Areas that fade out at their borders.
pub struct SoftArea {
    /// Points around each area, by their numbers in the network.
    outlines: &'static [&'static [usize]],
    /// How quickly they fade out, compared with the face.
    softness: f32,
}

/// From just below the lower eyelids to the upper end of the cheeks.
pub const UNDER_EYES: SoftArea = SoftArea {
    outlines: &[
        &[
            25, 110, 24, 23, 22, 26, 112, 243, 245, 128, 121, 120, 119, 118, 117, 111,
        ],
        &[
            255, 339, 254, 253, 252, 256, 341, 463, 465, 357, 350, 349, 348, 347, 346, 340,
        ],
    ],
    softness: 0.012,
};

/// The middle of the forehead, the bridge of the nose, both cheekbones, and the chin.
pub const HIGHLIGHTS: SoftArea = SoftArea {
    outlines: &[
        &[109, 10, 338, 337, 336, 9, 107, 108],
        &[122, 196, 3, 51, 5, 281, 248, 419, 351, 168],
        &[116, 117, 118, 119, 100, 36, 50, 123],
        &[345, 346, 347, 348, 329, 266, 280, 352],
        &[201, 200, 421, 428, 396, 175, 171, 208],
    ],
    softness: 0.03,
};

/// The sides of the forehead, the hollows of the cheeks, the sides of the nose, and the jaw.
pub const SHADOWS: SoftArea = SoftArea {
    outlines: &[
        &[54, 103, 104, 63, 70, 156, 139, 21],
        &[284, 332, 333, 293, 300, 383, 368, 251],
        &[93, 137, 147, 187, 207, 216, 214, 192, 213, 215, 177],
        &[323, 366, 376, 411, 427, 436, 434, 416, 433, 435, 401],
        &[193, 245, 188, 174, 236, 134, 220, 45, 51, 3],
        &[417, 465, 412, 399, 456, 363, 440, 275, 281, 248],
        &[58, 172, 136, 150, 149, 170, 169, 135, 138],
        &[288, 397, 365, 379, 378, 395, 394, 364, 367],
    ],
    softness: 0.03,
};

impl People {
    /// Draw areas on the skin of the chosen faces.
    pub(crate) fn soft_area(&self, chosen: &[usize], area: &SoftArea) -> Vec<f32> {
        let skin = self.part(PersonPart::FaceSkin, chosen);
        let mut result = vec![0.0; skin.len()];
        for number in chosen {
            draw(&self.faces[*number], area, self.size, &mut result);
        }
        for (value, skin) in result.iter_mut().zip(skin) {
            *value *= skin;
        }
        result
    }
}

fn draw(face: &Face, area: &SoftArea, size: [usize; 2], result: &mut [f32]) {
    /// Of the face, with space to fade out.
    const REACH: f32 = 0.65;

    let from = [0, 1].map(|axis| (face.center[axis] - REACH * face.size).max(0.0) as usize);
    let to = [0, 1].map(|axis| {
        let end = (face.center[axis] + REACH * face.size).ceil().max(0.0) as usize;
        end.min(size[axis])
    });
    let [width, height] = [0, 1].map(|axis| to[axis].saturating_sub(from[axis]));
    if width == 0 || height == 0 {
        return;
    }
    let drawn = |outlines: &[&[usize]]| {
        let mut canvas = Canvas::new([width, height]);
        for numbers in outlines {
            let points = numbers
                .iter()
                .map(|number| [0, 1].map(|axis| face.points[*number][axis] - from[axis] as f32));
            canvas.add(&points.collect::<Vec<_>>());
        }
        Plane {
            width,
            height,
            values: canvas.values,
        }
    };
    let soft = drawn(area.outlines).blurred((area.softness * face.size).max(0.5));
    // Eyelids stay, although the area fades into them.
    let eyes = drawn(&EYE_SURROUNDINGS);
    let values = soft.with(&eyes, |value, eye| value * (1.0 - eye));
    for y in 0..height {
        for x in 0..width {
            let value = &mut result[(from[1] + y) * size[0] + from[0] + x];
            *value = value.max(values.at(x, y));
        }
    }
}
