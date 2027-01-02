//! CPU renderer: the fallback without a GPU and the reference for GPU tests.
//!
//! Colors are linear light while rendering (ADR-012).

mod blend;
pub(crate) mod filter;
pub(crate) mod mask;

use std::sync::{Mutex, PoisonError};

use half::f16;

use crate::ai_sharpen::{Sharper, reveal};
use crate::color::Rgb;
use crate::detail::Filter;
use crate::effects::Place;
use crate::error::ImageError;
use crate::linear_image::{LinearImage, Pixel};
use crate::plan::{Combine, Operation, Plan, Step};
use crate::plugin::EffectPart;
use crate::source::Source;
use crate::view::{Sampling, View};
use mask::MaskInput;
pub(crate) use mask::similarity;

/// What a pixel needs besides its color.
#[derive(Clone, Copy)]
struct Input<'a> {
    mask: MaskInput,
    place: &'a Place,
    /// The pixel in the view.
    pixel: [u32; 2],
}

/// Render everything the crop contains at full resolution.
pub fn render_full(source: &Source, plan: &Plan) -> Result<LinearImage, ImageError> {
    let image = source.image();
    if let Some(gain) = plan.uniform_gain() {
        let mut result = image.clone();
        if gain != 1.0 {
            apply_gain(&mut result, gain);
        }
        return Ok(result);
    }

    let size = plan.geometry.output_size(image.dimensions().into());
    if plan.has_filters() {
        return render_tiles(source, plan, size);
    }
    if plan.is_resampled() || plan.glow.is_some() {
        return render_plan(source, plan, View::full(size));
    }

    let image_size = [image.width() as f32, image.height() as f32];
    let place = View::full(size).sampling(plan, size)?.place;
    let mut result = LinearImage::new(image.width(), image.height());
    result.for_each_row(|y, row, backdrops| {
        for (x, pixel) in (0..).zip(row) {
            let [r, g, b, alpha] = image.get(x, y);
            let input = Input {
                mask: MaskInput {
                    position: [x as f32 + 0.5, y as f32 + 0.5],
                    image_size,
                    original: [r, g, b],
                },
                place: &place,
                pixel: [x, y],
            };
            *pixel = to_pixel(run(&plan.steps, input, [r, g, b], backdrops), alpha);
        }
    });
    Ok(result)
}

/// Render in parts, because filters need memory for several copies.
fn render_tiles(
    source: &Source,
    plan: &Plan,
    [width, height]: [u32; 2],
) -> Result<LinearImage, ImageError> {
    const TILE_SIZE: u32 = 2048;

    let mut result = LinearImage::new(width, height);
    for y in (0..height).step_by(TILE_SIZE as usize) {
        for x in (0..width).step_by(TILE_SIZE as usize) {
            let view = View {
                origin: [x as f32, y as f32],
                ..View::full([(width - x).min(TILE_SIZE), (height - y).min(TILE_SIZE)])
            };
            result.copy_tile(&render_plan(source, plan, view)?, [x, y]);
        }
    }
    Ok(result)
}

/// Render part of a photo at a given size.
///
/// Areas outside the photo repeat its edge pixels.
pub fn render_plan(source: &Source, plan: &Plan, view: View) -> Result<LinearImage, ImageError> {
    let mut image = render_edits(source, plan, view)?;
    if let Some(glow) = &plan.glow {
        glow.apply(&mut image, plan, view, source.image().dimensions().into())?;
    }
    Ok(image)
}

fn render_edits(source: &Source, plan: &Plan, view: View) -> Result<LinearImage, ImageError> {
    let Some((inner, start, step)) = view.before_filters(plan) else {
        // Filters are left out if they cannot be calculated.
        return render_pixels(source, plan, view);
    };
    let rendered = render_filtered(source, plan, inner)?;
    let mut output = LinearImage::new(view.output[0], view.output[1]);
    output.for_each_row(|y, row, _: &mut ()| {
        for (x, pixel) in (0..).zip(row) {
            let position = [x, y].map(|at| at as f32 + 0.5);
            let [x, y] = [0, 1].map(|axis| start[axis] + position[axis] * step[axis]);
            let [r, g, b, alpha] = sample(&rendered, x, y);
            *pixel = to_pixel([r, g, b], alpha);
        }
    });
    Ok(output)
}

/// Run a plan with filters or effects. Every step changes the whole image before the next one
/// starts.
fn render_filtered(source: &Source, plan: &Plan, view: View) -> Result<LinearImage, ImageError> {
    let photo: [u32; 2] = source.image().dimensions().into();
    let image_size = photo.map(|side| side as f32);
    let sampling = view.sampling(plan, photo)?;
    let [x, y] = view.pixel_step();
    let pixel_step = x.min(y);
    // Filters are left out if they cannot be calculated.
    let smoothing_of = |how: &Combine| how.smoothing.filter(|_| !view.full_detail);

    let unedited = Plan {
        steps: Vec::new(),
        sharper: None,
        ..plan.clone()
    };
    let original = render_pixels(source, &unedited, view)?;
    let mut sharp: Option<LinearImage> = None;
    let mut smoothed: Vec<(Filter, LinearImage)> = Vec::new();
    let input = |guide: &LinearImage, x, y| {
        let [r, g, b, _] = guide.get(x, y);
        Input {
            mask: MaskInput {
                position: sampling.position(x, y),
                image_size,
                original: [r, g, b],
            },
            place: &sampling.place,
            pixel: [x, y],
        }
    };
    let mut current = original.clone();
    let mut backdrops = Vec::new();
    let mut steps = plan.steps.as_slice();
    while let Some(step) = steps.first() {
        let mut count = 1;
        let smoothing = match step {
            Step::Apply(_, how) | Step::EndGroup(how) => smoothing_of(how),
            Step::Filter(_) | Step::AiSharpen(_) | Step::Effect(_) | Step::BeginGroup => None,
        };
        if let Some(filter) = smoothing
            && !smoothed.iter().any(|(other, _)| *other == filter)
        {
            let mut guide = original.clone();
            filter::apply(&mut guide, &filter, pixel_step);
            smoothed.push((filter, guide));
        }
        let guide = smoothed
            .iter()
            .find(|(filter, _)| Some(*filter) == smoothing)
            .map_or(&original, |(_, guide)| guide);
        match step {
            Step::Filter(_) if view.full_detail => {}
            Step::Filter(filter) => filter::apply(&mut current, filter, pixel_step),
            Step::AiSharpen(_) if view.full_detail => {}
            Step::AiSharpen(amount) => {
                let Some(Sharper { photo, patches }) = &plan.sharper else {
                    steps = &steps[1..];
                    continue;
                };
                let sharp = match &mut sharp {
                    Some(sharp) => sharp,
                    none => {
                        let source = photo.repaired_for_patches(patches, &unedited, view);
                        none.insert(render_pixels(&source, &unedited, view)?)
                    }
                };
                current.for_each_row(|y, row, _: &mut ()| {
                    for ((pixel, soft), sharp) in
                        row.iter_mut().zip(original.row(y)).zip(sharp.row(y))
                    {
                        let [r, g, b, alpha] = pixel.map(f16::to_f32);
                        let [soft, sharp] =
                            [soft, sharp].map(|p| [p[0], p[1], p[2]].map(f16::to_f32));
                        *pixel = to_pixel(reveal([r, g, b], soft, sharp, *amount), alpha);
                    }
                });
            }
            Step::Effect(effect) => {
                let part = EffectPart {
                    width: view.output[0],
                    height: view.output[1],
                    scale: 1.0 / pixel_step,
                    origin: view.origin,
                    photo: sampling.place.crop,
                };
                effect.apply(&mut current, part)?;
            }
            Step::BeginGroup => backdrops.push(current.clone()),
            Step::EndGroup(how) => {
                if let Some(below) = backdrops.pop() {
                    current.for_each_row(|y, row, _: &mut ()| {
                        for (x, pixel) in (0..).zip(row) {
                            let [r, g, b, alpha] = pixel.map(f16::to_f32);
                            let [red, green, blue, _] = below.get(x, y);
                            let color =
                                combine(how, input(guide, x, y), [red, green, blue], [r, g, b]);
                            *pixel = to_pixel(color, alpha);
                        }
                    });
                }
            }
            Step::Apply(..) => {
                // All that follow each other at once, which is faster.
                let is_simple = |step: &&Step| matches!(step, Step::Apply(_, how) if smoothing_of(how) == smoothing);
                count = steps.iter().take_while(is_simple).count();
                let steps = &steps[..count];
                current.for_each_row(|y, row, backdrops| {
                    for (x, pixel) in (0..).zip(row) {
                        let [r, g, b, alpha] = pixel.map(f16::to_f32);
                        *pixel =
                            to_pixel(run(steps, input(guide, x, y), [r, g, b], backdrops), alpha);
                    }
                });
            }
        }
        steps = &steps[count..];
    }
    Ok(current)
}

/// Run a plan for every pixel, without filters and effects.
pub fn render_pixels(source: &Source, plan: &Plan, view: View) -> Result<LinearImage, ImageError> {
    let image = source.image();
    let image_size = [image.width() as f32, image.height() as f32];

    let sampling = view.sampling(plan, image.dimensions().into())?;
    let level = source.level_for(view);
    let level_scale = [
        level.width() as f32 / image_size[0],
        level.height() as f32 / image_size[1],
    ];

    let mut output = LinearImage::new(view.output[0], view.output[1]);
    let failure = Mutex::new(None);
    output.for_each_row(|y, row, backdrops| {
        if failure
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .is_some()
        {
            return;
        }
        for (x, pixel) in (0..).zip(row) {
            let position = sampling.position(x, y);
            let [r, g, b, alpha] = match corrected(level, level_scale, &sampling, position) {
                Ok(color) => color,
                Err(e) => {
                    *failure.lock().unwrap_or_else(PoisonError::into_inner) = Some(e);
                    return;
                }
            };
            let input = Input {
                mask: MaskInput {
                    position,
                    image_size,
                    original: [r, g, b],
                },
                place: &sampling.place,
                pixel: [x, y],
            };
            *pixel = to_pixel(run(&plan.steps, input, [r, g, b], backdrops), alpha);
        }
    });
    if let Some(e) = failure.into_inner().unwrap_or_else(PoisonError::into_inner) {
        Err(e)
    } else {
        Ok(output)
    }
}

pub(crate) fn to_pixel(color: Rgb, alpha: f32) -> Pixel {
    /// Avoids infinity, and NaN after it.
    const HIGHEST: f32 = 65504.0;

    let [r, g, b] = color.map(|light| {
        let light = if light.is_nan() {
            0.0
        } else {
            light.clamp(-HIGHEST, HIGHEST)
        };
        f16::from_f32(light)
    });
    [r, g, b, f16::from_f32(alpha)]
}

/// Change the color of one pixel. `backdrops` is empty scratch space.
fn run(steps: &[Step], input: Input, mut color: Rgb, backdrops: &mut Vec<Rgb>) -> Rgb {
    for step in steps {
        match step {
            Step::Apply(operation, how) => {
                let adjusted = match operation {
                    Operation::Gain(gain) => color.map(|c| c * gain),
                    Operation::Adjust(adjust) => adjust.apply(color),
                    Operation::Effects(effects) => {
                        let [x, y] = input.pixel;
                        let position = input.place.position(x, y);
                        effects.at(input.place).apply(color, position)
                    }
                    Operation::Look(look) => look.apply(color),
                    Operation::HueTable(table) => table.apply(color),
                    Operation::ColorTable(table) => table.apply(color),
                    Operation::BrightColorTable(table) => table.apply_bright(color),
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
            // These need whole images, see `render_filtered`.
            Step::Filter(_) | Step::AiSharpen(_) | Step::Effect(_) => {}
        }
    }
    color
}

fn combine(how: &Combine, input: Input, below: Rgb, adjusted: Rgb) -> Rgb {
    let mask = how
        .mask
        .as_ref()
        .map_or(1.0, |m| mask::strength(m, &how.prepared, input.mask));
    let amount = how.opacity * mask;
    if amount <= 0.0 {
        return below;
    }
    let blended = blend::blend(how.blend_mode, below, adjusted);
    std::array::from_fn(|i| below[i] + (blended[i] - below[i]) * amount)
}

/// Read the color of a position after correcting the lens.
pub(crate) fn corrected(
    level: &LinearImage,
    scale: [f32; 2],
    sampling: &Sampling,
    at: [f32; 2],
) -> Result<[f32; 4], ImageError> {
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
            let ([red, green, blue], gain) = warp.source(at)?;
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
    Ok([r * gain, g * gain, b * gain, alpha])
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
