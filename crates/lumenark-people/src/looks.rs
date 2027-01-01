//! Finds faces, and how far their eyes are open. This is all that similar photos are compared by, and
//! needs no masks.

use lumenark_image::LinearImage;

use crate::PeopleError;
use crate::crop::Picture;
use crate::faces::{self, Face};
use crate::shapes::EYELIDS;

/// Longer side of the picture that is searched. More than for masks, because eyes are small in photos of
/// groups.
const SIDE: u32 = 3072;
/// Eyes of smaller faces cannot be judged, as a part of the longer side of the photo.
const LEAST_SIZE: f32 = 0.04;
/// Nor those with fewer pixels.
const LEAST_PIXELS: f32 = 64.0;
/// Where the nose is between both sides of the face, if both eyes are visible.
const TOWARDS_CAMERA: std::ops::RangeInclusive<f32> = 0.25..=0.75;

/// A face that was found in a photo. It does not say who it is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FaceLook {
    /// As fractions of the photo.
    pub center: [f32; 2],
    /// Longer side of a box around the face, as a fraction of the photo's longer side.
    pub size: f32,
    /// The distance between the eyelids, compared with the width of the eye. Mostly about 0.3 for open
    /// eyes, and below 0.1 for closed ones, but it differs between people. `None` if it cannot be judged,
    /// because the face is too small or turned away.
    pub openness: Option<f32>,
}

/// Find all faces of an upright photo, from left to right. This is slow, but faster than
/// [`People::find`](crate::People::find).
pub fn find_faces(image: &LinearImage) -> Result<Vec<FaceLook>, PeopleError> {
    let picture = Picture::new(image, SIDE);
    let faces = faces::find(&picture, 0)?;
    let size = [picture.width, picture.height].map(|side| side as f32);
    let look = |face: &Face| FaceLook {
        center: [0, 1].map(|axis| face.center[axis] / size[axis]),
        size: face.size / picture.longest(),
        openness: openness(face).filter(|_| {
            face.size >= LEAST_PIXELS
                && face.size >= LEAST_SIZE * picture.longest()
                && TOWARDS_CAMERA.contains(&nose(face))
        }),
    };
    Ok(faces.iter().map(look).collect())
}

fn distance(face: &Face, [a, b]: [usize; 2]) -> f32 {
    let [a, b] = [face.points[a], face.points[b]];
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// The average of both eyes.
fn openness(face: &Face) -> Option<f32> {
    let eyes = EYELIDS.map(|(corners, pairs)| {
        let height = pairs.iter().map(|pair| distance(face, *pair)).sum::<f32>();
        height / pairs.len() as f32 / distance(face, corners)
    });
    let openness = (eyes[0] + eyes[1]) / 2.0;
    openness.is_finite().then_some(openness)
}

/// Where the tip of the nose is between both sides of the face: 0.5 if it looks at the camera.
fn nose(face: &Face) -> f32 {
    const TIP: usize = 1;
    const SIDES: [usize; 2] = [234, 454];

    let (sin, cos) = face.angle.sin_cos();
    let across = |point: usize| {
        let [x, y] = face.points[point];
        x * cos + y * sin
    };
    let [left, right] = SIDES.map(across);
    (across(TIP) - left) / (right - left)
}

/// Whether eyes seem to be closed. `most` is the largest [`openness`](FaceLook::openness) of the same
/// person in similar photos, because narrow eyes are not closed.
pub fn are_eyes_closed(openness: f32, most: f32) -> bool {
    /// Nobody was found whose eyes are open with this.
    const CERTAINLY_CLOSED: f32 = 0.08;
    /// With more, they are not called closed, even if they are more open in another photo.
    const MOST: f32 = 0.14;
    /// Compared with the same person. Open eyes rarely change by more than a third between photos of a
    /// burst.
    const SHARE: f32 = 0.55;

    openness < CERTAINLY_CLOSED || openness < MOST.min(SHARE * most)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_narrow_eyes_are_not_closed() {
        assert!(
            are_eyes_closed(0.05, 0.05),
            "without a photo with open eyes"
        );
        assert!(are_eyes_closed(0.1, 0.3));
        assert!(!are_eyes_closed(0.1, 0.1));
        assert!(!are_eyes_closed(0.1, 0.13), "narrow in both");
        assert!(!are_eyes_closed(0.2, 0.5), "surprised in the other one");
    }
}
