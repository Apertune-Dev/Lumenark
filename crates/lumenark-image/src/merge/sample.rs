//! Reads photos between their pixels.

use half::f16;

use super::color;
use crate::linear_image::{LinearImage, Pixel};

/// A color between pixels, from 4 × 4 of them (Catmull and Rom). It stays as sharp as the photo.
pub(super) fn sharp(image: &LinearImage, [x, y]: [f64; 2]) -> Option<Pixel> {
    let (left, top) = (x.floor(), y.floor());
    // Half a pixel outside still belongs to the photo.
    if !(-1.0..f64::from(image.width())).contains(&left)
        || !(-1.0..f64::from(image.height())).contains(&top)
    {
        return None;
    }
    let weights = |t: f32| {
        [
            ((2.0 - t) * t - 1.0) * t / 2.0,
            ((3.0 * t - 5.0) * t * t + 2.0) / 2.0,
            ((4.0 - 3.0 * t) * t + 1.0) * t / 2.0,
            (t - 1.0) * t * t / 2.0,
        ]
    };
    let (across, down) = (weights((x - left) as f32), weights((y - top) as f32));
    let inside = |place: f64, k: usize, size: u32| {
        (place as i64 + k as i64 - 1).clamp(0, i64::from(size) - 1) as u32
    };
    let mut sum = [0.0; 3];
    let mut range = [[f32::MAX; 3], [f32::MIN; 3]];
    for (j, down) in down.into_iter().enumerate() {
        let row = image.row(inside(top, j, image.height()));
        for (i, across) in across.into_iter().enumerate() {
            let near = color(row[inside(left, i, image.width()) as usize]);
            let is_next = (1..3).contains(&i) && (1..3).contains(&j);
            for k in 0..3 {
                sum[k] += near[k] * across * down;
                if is_next {
                    range[0][k] = range[0][k].min(near[k]);
                    range[1][k] = range[1][k].max(near[k]);
                }
            }
        }
    }
    // Around very bright lights, the weights below zero would make dark lines.
    let [r, g, b] = std::array::from_fn(|k| {
        let room = (range[1][k] - range[0][k]) * 0.25;
        f16::from_f32(sum[k].clamp(range[0][k] - room, range[1][k] + room))
    });
    Some([r, g, b, f16::ONE])
}
