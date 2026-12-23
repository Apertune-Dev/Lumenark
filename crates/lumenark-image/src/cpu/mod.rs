//! CPU renderer: the fallback without a GPU and the reference for GPU tests.
//!
//! Colors are linear light while rendering (ADR-012).

mod blend;
mod mask;

use half::f16;

use crate::color::Rgb;
use crate::linear_image::{LinearImage, Pixel};
use crate::plan::{Combine, Operation, Plan, Step};
use crate::source::Source;
use crate::view::{Sampling, View};
use mask::MaskInput;

/// Render everything the crop contains at full resolution.
pub fn render_full(source: &Source, plan: &Plan) -> LinearImage {
    let image = source.image();
    if let Some(gain) = plan.uniform_gain() {
        let mut result = image.clone();
        if gain != 1.0 {
            apply_gain(&mut result, gain);
        }
        return result;
    }

    if plan.is_resampled() {
        let size = plan.geometry.output_size(image.dimensions().into());
        return render_plan(source, plan, View::full(size));
    }

    let image_size = [image.width() as f32, image.height() as f32];
    let mut result = LinearImage::new(image.width(), image.height());
    result.for_each_row(|y, row, backdrops| {
        for (x, pixel) in (0..).zip(row) {
            let [r, g, b, alpha] = image.get(x, y);
            let input = MaskInput {
                position: [x as f32 + 0.5, y as f32 + 0.5],
                image_size,
                original: [r, g, b],
            };
            *pixel = to_pixel(run(plan, input, backdrops), alpha);
        }
    });
    result
}

/// Render part of a photo at a given size.
///
/// Areas outside the photo repeat its edge pixels.
pub fn render_plan(source: &Source, plan: &Plan, view: View) -> LinearImage {
    let image = source.image();
    let image_size = [image.width() as f32, image.height() as f32];

    let sampling = view.sampling(plan, image.dimensions().into());
    let level = source.level_for(view);
    let level_scale = [
        level.width() as f32 / image_size[0],
        level.height() as f32 / image_size[1],
    ];

    let mut output = LinearImage::new(view.output[0], view.output[1]);
    output.for_each_row(|y, row, backdrops| {
        for (x, pixel) in (0..).zip(row) {
            let position = sampling.position(x, y);
            let [r, g, b, alpha] = corrected(level, level_scale, &sampling, position);
            let input = MaskInput {
                position,
                image_size,
                original: [r, g, b],
            };
            *pixel = to_pixel(run(plan, input, backdrops), alpha);
        }
    });
    output
}

fn to_pixel(color: Rgb, alpha: f32) -> Pixel {
    /// Avoids infinity, and NaN after it.
    const HIGHEST: f32 = 65504.0;

    let [r, g, b] = color.map(|light| f16::from_f32(light.min(HIGHEST)));
    [r, g, b, f16::from_f32(alpha)]
}

/// Run a plan for one pixel. `backdrops` is empty scratch space.
fn run(plan: &Plan, input: MaskInput, backdrops: &mut Vec<Rgb>) -> Rgb {
    let mut color = input.original;
    for step in &plan.steps {
        match step {
            Step::Apply(operation, how) => {
                let adjusted = match operation {
                    Operation::Gain(gain) => color.map(|c| c * gain),
                    Operation::Adjust(adjust) => adjust.apply(color),
                    Operation::Look(look) => look.apply(color),
                    Operation::Tint(tint) => {
                        std::array::from_fn(|i| color[i].min(1.0) * 0.5 + tint[i] * 0.5)
                    }
                };
                color = combine(how, input, color, adjusted);
            }
            Step::BeginGroup => backdrops.push(color),
            Step::EndGroup(how) => {
                if let Some(below) = backdrops.pop() {
                    color = combine(how, input, below, color);
                }
            }
        }
    }
    color
}

fn combine(how: &Combine, input: MaskInput, below: Rgb, adjusted: Rgb) -> Rgb {
    let mask = how
        .mask
        .as_ref()
        .map_or(1.0, |m| mask::strength(m, &how.prepared, input));
    let amount = how.opacity * mask;
    if amount <= 0.0 {
        return below;
    }
    let blended = blend::blend(how.blend_mode, below, adjusted);
    std::array::from_fn(|i| below[i] + (blended[i] - below[i]) * amount)
}

/// Read the color of a position after correcting the lens.
fn corrected(level: &LinearImage, scale: [f32; 2], sampling: &Sampling, at: [f32; 2]) -> [f32; 4] {
    let scaled = |[x, y]: [f32; 2]| [x * scale[0], y * scale[1]];
    let read = |position| {
        let [x, y] = scaled(position);
        if sampling.is_sharp {
            sample_sharp(level, x, y, |pixel| pixel.map(f16::to_f32))
        } else {
            sample(level, x, y)
        }
    };
    let read_channel = |position, channel: usize| {
        let [x, y] = scaled(position);
        if sampling.is_sharp {
            sample_sharp(level, x, y, |pixel| [pixel[channel].to_f32()])[0]
        } else {
            sample(level, x, y)[channel]
        }
    };

    let (mut color, gain) = match &sampling.warp {
        None => (read(at), 1.0),
        Some(warp) => {
            let ([red, green, blue], gain) = warp.source(at);
            let mut color = read(green);
            if warp.has_fringes() {
                color[0] = read_channel(red, 0);
                color[2] = read_channel(blue, 2);
            }
            (color, gain)
        }
    };
    // Sharp sampling can exceed the range.
    color[3] = color[3].min(1.0);
    let [r, g, b, alpha] = color;
    [r * gain, g * gain, b * gain, alpha]
}

/// Like `sample`, but keeps details (Catmull-Rom). `values` selects channels.
fn sample_sharp<const N: usize>(
    image: &LinearImage,
    x: f32,
    y: f32,
    values: impl Fn(&Pixel) -> [f32; N],
) -> [f32; N] {
    let (x, y) = (x - 0.5, y - 0.5);
    let (left, top) = (x.floor(), y.floor());
    let weights = |t: f32| {
        [
            t * (-0.5 + t * (1.0 - 0.5 * t)),
            1.0 + t * t * (-2.5 + 1.5 * t),
            t * (0.5 + t * (2.0 - 1.5 * t)),
            t * t * (-0.5 + 0.5 * t),
        ]
    };
    // Casting to usize turns negative values into 0.
    let positions = |first: f32, side: u32| {
        [-1.0, 0.0, 1.0, 2.0].map(|step| ((first + step) as usize).min(side as usize - 1))
    };
    let column_weights = weights(x - left);
    let columns = positions(left, image.width());
    let width = image.width() as usize;
    let mut total = [0.0; N];
    for (row, row_weight) in positions(top, image.height())
        .into_iter()
        .zip(weights(y - top))
    {
        let row = &image.pixels()[row * width..][..width];
        let mut sum = [0.0; N];
        for (column, weight) in columns.into_iter().zip(column_weights) {
            for (sum, value) in sum.iter_mut().zip(values(&row[column])) {
                *sum += value * weight;
            }
        }
        for (total, sum) in total.iter_mut().zip(sum) {
            *total += sum * row_weight;
        }
    }
    // The weights at the sides are negative.
    total.map(|value| value.max(0.0))
}

/// Sample linear color and alpha between pixels (bilinear).
fn sample(image: &LinearImage, x: f32, y: f32) -> [f32; 4] {
    let (x, y) = (x - 0.5, y - 0.5);
    let (left, top) = (x.floor(), y.floor());
    let (right_weight, bottom_weight) = (x - left, y - top);

    let mut total = [0.0; 4];
    for (row, row_weight) in [(top, 1.0 - bottom_weight), (top + 1.0, bottom_weight)] {
        for (column, column_weight) in [(left, 1.0 - right_weight), (left + 1.0, right_weight)] {
            // Casting to u32 turns negative values into 0.
            let values = image.get(
                (column as u32).min(image.width() - 1),
                (row as u32).min(image.height() - 1),
            );
            for (sum, value) in total.iter_mut().zip(values) {
                *sum += value * row_weight * column_weight;
            }
        }
    }
    total
}

/// Multiply the light of every pixel by `gain`.
fn apply_gain(image: &mut LinearImage, gain: f32) {
    image.for_each_row(|_, row, _: &mut ()| {
        for pixel in row {
            let [r, g, b, alpha] = pixel.map(f16::to_f32);
            *pixel = to_pixel([r * gain, g * gain, b * gain], alpha);
        }
    });
}

#[cfg(test)]
mod tests;
