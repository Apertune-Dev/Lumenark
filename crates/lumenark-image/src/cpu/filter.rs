//! Noise reduction, smoothing of skin, sharpening, and removal of fringes. Must match `denoise.wgsl`,
//! `sharpen.wgsl`, and `defringe.wgsl`.

use half::f16;

use crate::color::{Rgb, SRGB_FROM_WIDE, WIDE_FROM_SRGB, decode, encode, luminance, multiply};
use crate::detail::{Defringe, Filter, Level, Sharpen};
use crate::linear_image::LinearImage;
use crate::parallel::for_each_row;

/// Weights of a small blur (cubic B-spline). Like all weights here, these are for the middle
/// and for the pixels on one side.
const SPLINE: [f32; 3] = [0.375, 0.25, 0.0625];
/// The average of 3 pixels.
const AVERAGE_OF_3: [f32; 2] = [1.0 / 3.0; 2];
/// The average of 5 pixels.
const AVERAGE_OF_5: [f32; 3] = [0.2; 3];
/// Largest change of an encoded value by sharpening. It is approached, but not reached.
const MOST_CHANGE: f32 = 0.2;
/// Keeps nearly black pixels from getting much brighter.
const DARK: f32 = 0.001;
/// Hues of fringes: where they start, have their full strength, and end again. Between blue,
/// which is 4 and the color of the sky, and red.
const PURPLE: [f32; 4] = [3.9, 4.3, 5.4, 5.8];
/// Between yellow, which is 1, and blue. Leaves are mostly below.
const GREEN: [f32; 4] = [1.5, 1.9, 2.9, 3.3];
/// Differences in brightness that count partly and completely as an edge.
const CONTRAST: [f32; 2] = [0.15, 0.35];

/// Apply a filter to an image with `step` photo pixels per pixel.
pub fn apply(image: &mut LinearImage, filter: &Filter, step: f32) {
    match filter {
        Filter::Defringe(filter) => defringe(image, filter, step),
        Filter::Denoise(filter) => weaken(image, &filter.levels(step)),
        Filter::Skin(filter) => weaken(image, &filter.levels(step)),
        Filter::Sharpen(filter) => sharpen(image, filter, step),
    }
}

/// A few numbers for each pixel.
struct Plane<const N: usize> {
    width: usize,
    values: Vec<[f32; N]>,
}

impl<const N: usize> Plane<N> {
    /// Calculate new values from a row of an image.
    fn of(image: &LinearImage, value: impl Fn(Rgb) -> [f32; N] + Sync) -> Self {
        let width = image.width() as usize;
        let mut values = vec![[0.0; N]; image.pixels().len()];
        for_each_row(&mut values, image.width(), |y, row, _: &mut ()| {
            let pixels = &image.pixels()[y as usize * width..][..width];
            for (result, pixel) in row.iter_mut().zip(pixels) {
                let [r, g, b, _] = pixel.map(f16::to_f32);
                *result = value([r, g, b]);
            }
        });
        Self { width, values }
    }

    fn row(&self, y: usize) -> &[[f32; N]] {
        &self.values[y * self.width..][..self.width]
    }

    /// Change every value, together with the value of `other` for the same pixel.
    fn change(&mut self, other: &Self, change: impl Fn(&mut f32, f32, usize) + Sync) {
        for_each_row(&mut self.values, self.width as u32, |y, row, _: &mut ()| {
            for (values, others) in row.iter_mut().zip(other.row(y as usize)) {
                for i in 0..N {
                    change(&mut values[i], others[i], i);
                }
            }
        });
    }

    /// Average pixels at multiples of `spacing` in both directions. Pixels at the edges are
    /// repeated.
    ///
    /// Writes to `result` and uses `scratch`, because new memory for each step takes longer
    /// than the calculation.
    fn blur(&self, weights: &[f32], spacing: usize, scratch: &mut Self, result: &mut Self) {
        let border = (weights.len() - 1) * spacing;
        let width = self.width as u32;
        for_each_row(
            &mut scratch.values,
            width,
            |y, row, padded: &mut Vec<[f32; N]>| {
                let from = self.row(y as usize);
                padded.clear();
                padded.extend(std::iter::repeat_n(from[0], border));
                padded.extend_from_slice(from);
                padded.extend(std::iter::repeat_n(from[from.len() - 1], border));
                weighted_sum(row, weights, |distance| {
                    let left = &padded[border - distance * spacing..][..self.width];
                    (left, &padded[border + distance * spacing..][..self.width])
                });
            },
        );
        let last = self.values.len() / self.width - 1;
        for_each_row(&mut result.values, width, |y, row, _: &mut ()| {
            let y = y as usize;
            weighted_sum(row, weights, |distance| {
                let above = scratch.row(y.saturating_sub(distance * spacing));
                (above, scratch.row((y + distance * spacing).min(last)))
            });
        });
    }

    fn empty(width: usize, count: usize) -> Self {
        Self {
            width,
            values: vec![[0.0; N]; count],
        }
    }
}

/// Add up the pixels on both sides, which `sides` returns for a distance.
fn weighted_sum<'a, const N: usize>(
    result: &mut [[f32; N]],
    weights: &[f32],
    sides: impl Fn(usize) -> (&'a [[f32; N]], &'a [[f32; N]]),
) {
    for (distance, weight) in weights.iter().enumerate() {
        let (left, right) = sides(distance);
        for ((sum, left), right) in result.iter_mut().zip(left).zip(right) {
            for i in 0..N {
                if distance == 0 {
                    sum[i] = left[i] * weight;
                } else {
                    sum[i] += (left[i] + right[i]) * weight;
                }
            }
        }
    }
}

/// Removes the color of purple and green pixels near edges, but not their brightness.
fn defringe(image: &mut LinearImage, filter: &Defringe, step: f32) {
    let reach = filter.reach(step) as usize;
    if reach == 0 {
        return;
    }
    let falloff = Defringe::falloff(step);
    // The highest and lowest brightness, which count less the farther away they are.
    let extend = |[high, low]: &mut [f32; 2], found: [f32; 2], distance: usize| {
        let less = falloff * distance as f32;
        *high = high.max(found[0] - less);
        *low = low.min(found[1] + less);
    };
    let brightness = Plane::of(image, |light| [encode(luminance(light).max(0.0))]);
    let mut across = Plane::<2>::empty(brightness.width, brightness.values.len());
    let last = [brightness.width - 1, image.height() as usize - 1];
    for_each_row(&mut across.values, image.width(), |y, row, _: &mut ()| {
        let values = brightness.row(y as usize);
        for (x, result) in row.iter_mut().enumerate() {
            *result = [values[x][0]; 2];
            for distance in 1..=reach {
                for x in [x.saturating_sub(distance), (x + distance).min(last[0])] {
                    extend(result, [values[x][0]; 2], distance);
                }
            }
        }
    });
    image.for_each_row(|y, row, around: &mut Vec<[f32; 2]>| {
        let y = y as usize;
        around.clear();
        around.extend_from_slice(across.row(y));
        for distance in 1..=reach {
            for y in [y.saturating_sub(distance), (y + distance).min(last[1])] {
                for (result, found) in around.iter_mut().zip(across.row(y)) {
                    extend(result, *found, distance);
                }
            }
        }
        for (pixel, [high, low]) in row.iter_mut().zip(around) {
            let [r, g, b, alpha] = pixel.map(f16::to_f32);
            let color = [r, g, b];
            let wide = multiply(&WIDE_FROM_SRGB, color).map(|light| encode(light.max(0.0)));
            let hue = hue_of(wide);
            let edge = rise(CONTRAST[0], CONTRAST[1], *high - *low);
            let share =
                edge * (filter.purple * band(PURPLE, hue) + filter.green * band(GREEN, hue));
            if share > 0.0 {
                let gray = luminance(color);
                let color = color.map(|light| light + (gray - light) * share);
                *pixel = super::to_pixel(color, alpha);
            }
        }
    });
}

fn rise(start: f32, end: f32, value: f32) -> f32 {
    ((value - start) / (end - start)).clamp(0.0, 1.0)
}

fn band([start, full, less, end]: [f32; 4], hue: f32) -> f32 {
    rise(start, full, hue) * (1.0 - rise(less, end, hue))
}

/// From 0 to 6, where red is 0, green 2, and blue 4. Gray counts as red.
fn hue_of([r, g, b]: Rgb) -> f32 {
    let most = r.max(g).max(b);
    let range = most - r.min(g).min(b);
    if range <= 0.0 {
        0.0
    } else if most == g {
        2.0 + (b - r) / range
    } else if most == b {
        4.0 + (r - g) / range
    } else {
        ((g - b) / range).rem_euclid(6.0)
    }
}

/// Splits a photo into structures of different sizes, and makes those weaker that are not
/// stronger than noise (wavelet shrinkage).
fn weaken(image: &mut LinearImage, levels: &[Level]) {
    if levels.is_empty() {
        return;
    }
    let mut coarse = Plane::of(image, |light| {
        separate(multiply(&WIDE_FROM_SRGB, light).map(encode))
    });
    let empty = || Plane::<3>::empty(coarse.width, coarse.values.len());
    let [mut kept, mut smooth, mut square, mut energy, mut scratch] =
        std::array::from_fn(|_| empty());
    for level in levels {
        let spacing = level.spacing as usize;
        coarse.blur(&SPLINE, spacing, &mut scratch, &mut smooth);
        // What is left are structures of one size.
        coarse.change(&smooth, |detail, smooth, _| *detail -= smooth);
        square.change(&coarse, |square, detail, _| *square = detail * detail);
        square.blur(&AVERAGE_OF_3, spacing, &mut scratch, &mut energy);

        let [brightness, color] = level.noise;
        let noise = [brightness, color, color];
        coarse.change(&energy, |detail, energy, i| {
            *detail *= share_to_keep(energy, noise[i]);
        });
        kept.change(&coarse, |kept, detail, _| *kept += detail);
        std::mem::swap(&mut coarse, &mut smooth);
    }
    kept.change(&coarse, |kept, coarse, _| *kept += coarse);
    image.for_each_row(|y, row, _: &mut ()| {
        for (pixel, values) in row.iter_mut().zip(kept.row(y as usize)) {
            let color = multiply(&SRGB_FROM_WIDE, join(*values).map(decode));
            *pixel = super::to_pixel(color, pixel[3].to_f32());
        }
    });
}

/// How much of a structure is likely not noise (Wiener filter).
fn share_to_keep(energy: f32, noise: f32) -> f32 {
    /// Avoids a division by zero.
    const LEAST: f32 = 1e-12;

    ((energy - noise) / energy.max(LEAST)).max(0.0)
}

/// Brightness, and the difference of red and blue to it.
fn separate([r, g, b]: Rgb) -> Rgb {
    let brightness = 0.25 * r + 0.5 * g + 0.25 * b;
    [brightness, r - brightness, b - brightness]
}

fn join([brightness, red, blue]: Rgb) -> Rgb {
    [
        brightness + red,
        brightness - 0.5 * (red + blue),
        brightness + blue,
    ]
}

/// Increases the difference to a blurred copy (unsharp mask). Changes only the brightness.
fn sharpen(image: &mut LinearImage, filter: &Sharpen, step: f32) {
    let Some(weights) = filter.weights(step) else {
        return;
    };
    let brightness = Plane::of(image, |light| [encode(luminance(light).max(0.0))]);
    let count = brightness.values.len();
    let mut smooth = Plane::empty(brightness.width, count);
    let mut scratch = Plane::empty(brightness.width, count);
    brightness.blur(&weights, 1, &mut scratch, &mut smooth);
    // The average and the average square, which tell the contrast around each pixel.
    let mut around = Plane::of(image, |light| {
        let value = encode(luminance(light).max(0.0));
        [value, value * value]
    });
    if filter.threshold > 0.0 {
        let mut average = Plane::empty(around.width, count);
        let mut scratch = Plane::empty(around.width, count);
        around.blur(&AVERAGE_OF_5, 1, &mut scratch, &mut average);
        around = average;
    }
    image.for_each_row(|y, row, _: &mut ()| {
        let y = y as usize;
        let values = brightness.row(y).iter().zip(smooth.row(y));
        for ((pixel, ([before], [smooth])), [mean, square]) in
            row.iter_mut().zip(values).zip(around.row(y))
        {
            let mut change = filter.strength * (before - smooth);
            if filter.threshold > 0.0 {
                let contrast = (square - mean * mean).max(0.0).sqrt();
                change *= share_to_sharpen(contrast, filter.threshold);
            }
            change /= 1.0 + change.abs() / MOST_CHANGE;
            let after = (before + change).max(0.0);
            let factor = (decode(after) + DARK) / (decode(*before) + DARK);
            let [r, g, b, alpha] = pixel.map(f16::to_f32);
            *pixel = super::to_pixel([r, g, b].map(|light| light * factor), alpha);
        }
    });
}

/// Rises smoothly from 0 at the threshold to 1 at twice as much.
fn share_to_sharpen(contrast: f32, threshold: f32) -> f32 {
    let t = (contrast / threshold - 1.0).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
