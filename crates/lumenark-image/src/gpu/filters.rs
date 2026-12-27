//! Steps that need the pixels around each pixel, and what they need before and after.

use bytemuck::{Pod, Zeroable};

use super::Frame;
use super::params::{LensParams, SampleParams};
use super::pipelines::Pipelines;
use crate::detail::{Defringe, Filter, Level, MAX_BLUR, Sharpen};

/// `Params` in `defringe.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct DefringeParams {
    purple: f32,
    green: f32,
    falloff: f32,
    reach: i32,
    pass_kind: u32,
    padding: [u32; 3],
}

/// `Params` in `denoise.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct DenoiseParams {
    noise: [f32; 3],
    pass_kind: u32,
    spacing: [i32; 2],
    padding: [u32; 2],
}

/// `Params` in `sharpen.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct SharpenParams {
    weights: [f32; 12],
    strength: f32,
    threshold: f32,
    reach: i32,
    pass_kind: u32,
}

const _: () = assert!(MAX_BLUR < 12, "too many weights for the shader");

impl Frame<'_> {
    /// Apply a filter. `None` if it changes nothing in this view.
    pub fn filter(&mut self, input: &wgpu::Texture, filter: &Filter) -> Option<wgpu::Texture> {
        let [x, y] = self.view.pixel_step();
        let step = x.min(y);
        match filter {
            Filter::Defringe(filter) => self.defringe(input, filter, step),
            Filter::Denoise(filter) => self.weaken(input, &filter.levels(step)),
            Filter::Skin(filter) => self.weaken(input, &filter.levels(step)),
            Filter::Sharpen(filter) => self.sharpen(input, filter, step),
        }
    }

    fn defringe(
        &mut self,
        input: &wgpu::Texture,
        filter: &Defringe,
        step: f32,
    ) -> Option<wgpu::Texture> {
        let reach = filter.reach(step);
        if reach == 0 {
            return None;
        }
        let mut params = DefringeParams {
            purple: filter.purple,
            green: filter.green,
            falloff: Defringe::falloff(step),
            reach: reach as i32,
            pass_kind: 0,
            padding: [0; 3],
        };
        let values = self.two_input_pass(|p| &p.defringe, params, [input, input]);
        params.pass_kind = 1;
        let result = self.two_input_pass(|p| &p.defringe, params, [input, &values]);
        self.pool.textures.push(values);
        Some(result)
    }

    /// Reduce noise or unevenness.
    fn weaken(&mut self, input: &wgpu::Texture, levels: &[Level]) -> Option<wgpu::Texture> {
        if levels.is_empty() {
            return None;
        }
        let start = DenoiseParams::zeroed();
        let mut fine = self.denoise_pass(start, [input; 3]);
        let mut kept: Option<wgpu::Texture> = None;
        for level in levels {
            let spacing = level.spacing as i32;
            let blur = |spacing| DenoiseParams {
                pass_kind: 1,
                spacing,
                ..start
            };
            let across = self.denoise_pass(blur([spacing, 0]), [&fine; 3]);
            let smooth = self.denoise_pass(blur([0, spacing]), [&across; 3]);
            let [brightness, color] = level.noise;
            let params = DenoiseParams {
                noise: [brightness, color, color],
                pass_kind: if kept.is_some() { 3 } else { 2 },
                spacing: [spacing; 2],
                ..start
            };
            let before = kept.as_ref().unwrap_or(&fine);
            let result = self.denoise_pass(params, [&fine, &smooth, before]);
            self.pool.textures.extend(kept.replace(result));
            self.pool.textures.extend([fine, across]);
            fine = smooth;
        }
        let kept = kept?;
        let finish = DenoiseParams {
            pass_kind: 4,
            ..start
        };
        let result = self.denoise_pass(finish, [&fine, &fine, &kept]);
        self.pool.textures.extend([fine, kept]);
        Some(result)
    }

    fn denoise_pass(
        &mut self,
        params: DenoiseParams,
        inputs: [&wgpu::Texture; 3],
    ) -> wgpu::Texture {
        let params = self.buffer(&[params], wgpu::BufferUsages::UNIFORM);
        let output = self.working_texture();
        let [fine, smooth, kept] = inputs.map(|t| t.create_view(&Default::default()));
        self.dispatch(
            |pipelines| &pipelines.denoise,
            &[
                params.as_entire_binding(),
                wgpu::BindingResource::TextureView(&fine),
                wgpu::BindingResource::TextureView(&smooth),
                wgpu::BindingResource::TextureView(&kept),
                wgpu::BindingResource::TextureView(&output.create_view(&Default::default())),
            ],
        );
        output
    }

    fn sharpen(
        &mut self,
        input: &wgpu::Texture,
        filter: &Sharpen,
        step: f32,
    ) -> Option<wgpu::Texture> {
        let used = filter.weights(step)?;
        let mut weights = [0.0; 12];
        for (weight, used) in weights.iter_mut().zip(&used) {
            *weight = *used;
        }
        let mut params = SharpenParams {
            weights,
            strength: filter.strength,
            threshold: filter.threshold,
            reach: used.len() as i32 - 1,
            pass_kind: 0,
        };
        let values = self.two_input_pass(|p| &p.sharpen, params, [input, input]);
        params.pass_kind = 1;
        let result = self.two_input_pass(|p| &p.sharpen, params, [input, &values]);
        self.pool.textures.push(values);
        Some(result)
    }

    /// Run a shader that reads the photo and the result of the pass before.
    fn two_input_pass(
        &mut self,
        pipeline: impl Fn(&Pipelines) -> &wgpu::ComputePipeline,
        params: impl Pod,
        inputs: [&wgpu::Texture; 2],
    ) -> wgpu::Texture {
        let params = self.buffer(&[params], wgpu::BufferUsages::UNIFORM);
        let output = self.working_texture();
        let [photo, values] = inputs.map(|t| t.create_view(&Default::default()));
        self.dispatch(
            pipeline,
            &[
                params.as_entire_binding(),
                wgpu::BindingResource::TextureView(&photo),
                wgpu::BindingResource::TextureView(&values),
                wgpu::BindingResource::TextureView(&output.create_view(&Default::default())),
            ],
        );
        output
    }

    /// Cut out the part of `rendered` that starts at `start`, reading a pixel every `step`.
    pub fn cut_out(
        &mut self,
        rendered: &wgpu::Texture,
        start: [f32; 2],
        step: [f32; 2],
    ) -> wgpu::Texture {
        let size = [rendered.width(), rendered.height()];
        let params = SampleParams {
            origin: start,
            across: [step[0], 0.0],
            down: [0.0, step[1]],
            level_scale: [1.0; 2],
            level_size: size,
            tile_size: size,
            level: 0,
            columns: 1,
            is_sharp: 0,
            lens: LensParams::new(None),
            weight: [1.0, 0.0, 0.0],
            padding: 0,
        };
        self.sample_texture(params, rendered)
    }
}
