//! CPU renderer: the fallback without a GPU and the reference for GPU tests.
//!
//! Colors are linear light while rendering (ADR-012).

mod blend;
mod mask;

use std::num::NonZero;

use image::RgbaImage;
use lumenark_core::EditGraph;

use crate::color::{Rgb, decode_u8, encode_u8};
use crate::error::ImageError;
use crate::plan::{Combine, Operation, Plan, Step};
use crate::source::Source;
use crate::view::View;
use mask::MaskInput;

/// Render an edit graph onto a full-size image.
///
/// Fails without changing the image if the graph contains an unsupported edit.
pub fn apply_edit_graph(image: &mut RgbaImage, graph: &EditGraph) -> Result<(), ImageError> {
    let plan = Plan::new(graph)?;

    if let Some(gain) = plan.uniform_gain() {
        if gain != 1.0 {
            apply_gain(image, gain);
        }
        return Ok(());
    }

    let image_size = [image.width() as f32, image.height() as f32];
    for_each_pixel(image, |x, y, pixel, backdrops| {
        let original = [pixel[0], pixel[1], pixel[2]].map(decode_u8);
        let input = MaskInput {
            position: [x as f32 + 0.5, y as f32 + 0.5],
            image_size,
            original,
        };
        let color = run(&plan, input, backdrops);
        pixel[..3].copy_from_slice(&color.map(encode_u8));
    });
    Ok(())
}

/// Render part of a photo at a given size.
///
/// Areas outside the photo repeat its edge pixels.
pub fn render_view(
    source: &Source,
    graph: &EditGraph,
    view: View,
) -> Result<RgbaImage, ImageError> {
    Ok(render_plan(source, &Plan::new(graph)?, view))
}

/// Like [`render_view`], for a plan that is ready.
pub fn render_plan(source: &Source, plan: &Plan, view: View) -> RgbaImage {
    let image = source.image();
    let image_size = [image.width() as f32, image.height() as f32];

    let step = view.pixel_step();
    let level = source.level_for(view);
    let level_scale = [
        level.width() as f32 / image_size[0],
        level.height() as f32 / image_size[1],
    ];

    let mut output = RgbaImage::new(view.output[0], view.output[1]);
    for_each_pixel(&mut output, |x, y, pixel, backdrops| {
        let position = [
            view.origin[0] + (x as f32 + 0.5) * step[0],
            view.origin[1] + (y as f32 + 0.5) * step[1],
        ];
        let [r, g, b, alpha] = sample(
            level,
            position[0] * level_scale[0],
            position[1] * level_scale[1],
        );
        let input = MaskInput {
            position,
            image_size,
            original: [r, g, b],
        };
        let [r, g, b] = run(plan, input, backdrops).map(encode_u8);
        *pixel = [r, g, b, (alpha * 255.0).round() as u8];
    });
    output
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
        .map_or(1.0, |m| mask::strength(m, &how.brushes, input));
    let amount = how.opacity * mask;
    if amount <= 0.0 {
        return below;
    }
    let blended = blend::blend(how.blend_mode, below, adjusted);
    std::array::from_fn(|i| below[i] + (blended[i] - below[i]) * amount)
}

/// Sample linear color and alpha between pixels (bilinear).
fn sample(image: &RgbaImage, x: f32, y: f32) -> [f32; 4] {
    let (x, y) = (x - 0.5, y - 0.5);
    let (left, top) = (x.floor(), y.floor());
    let (right_weight, bottom_weight) = (x - left, y - top);

    let mut total = [0.0; 4];
    for (row, row_weight) in [(top, 1.0 - bottom_weight), (top + 1.0, bottom_weight)] {
        for (column, column_weight) in [(left, 1.0 - right_weight), (left + 1.0, right_weight)] {
            // Casting to u32 turns negative values into 0.
            let pixel = image.get_pixel(
                (column as u32).min(image.width() - 1),
                (row as u32).min(image.height() - 1),
            );
            let [r, g, b, alpha] = pixel.0;
            let values = [
                decode_u8(r),
                decode_u8(g),
                decode_u8(b),
                f32::from(alpha) / 255.0,
            ];
            for (sum, value) in total.iter_mut().zip(values) {
                *sum += value * row_weight * column_weight;
            }
        }
    }
    total
}

/// Multiply the light of every pixel by `gain`.
fn apply_gain(image: &mut RgbaImage, gain: f32) {
    // Only 256 input values exist, so compute each result once.
    let table: [u8; 256] = std::array::from_fn(|value| encode_u8(decode_u8(value as u8) * gain));
    for_each_pixel(image, |_, _, pixel, _| {
        for channel in &mut pixel[..3] {
            *channel = table[usize::from(*channel)];
        }
    });
}

/// Call `f` with the position and value of every pixel, using all CPU cores.
///
/// The last argument of `f` is scratch space that is reused between pixels.
fn for_each_pixel(image: &mut RgbaImage, f: impl Fn(u32, u32, &mut [u8; 4], &mut Vec<Rgb>) + Sync) {
    let (width, height) = (image.width() as usize, image.height() as usize);
    if width == 0 || height == 0 {
        return;
    }
    let threads = std::thread::available_parallelism().map_or(1, NonZero::get);
    let rows_per_thread = height.div_ceil(threads);
    let (pixels, _) = image.as_chunks_mut::<4>();

    std::thread::scope(|scope| {
        for (index, rows) in pixels.chunks_mut(width * rows_per_thread).enumerate() {
            let f = &f;
            scope.spawn(move || {
                let mut scratch = Vec::new();
                for (row, pixels) in rows.chunks_mut(width).enumerate() {
                    let y = (index * rows_per_thread + row) as u32;
                    for (x, pixel) in pixels.iter_mut().enumerate() {
                        f(x as u32, y, pixel, &mut scratch);
                    }
                }
            });
        }
    });
}

#[cfg(test)]
mod tests;
