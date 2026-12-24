//! Whole-image and halo-aware tiled ONNX execution.

use std::path::Path;
use std::sync::Mutex;

use lumenark_ai::{AiCapability, AiError, InferenceRuntime, LinearImageTile, ModelAdapter};
use tokio_util::sync::CancellationToken;
use tract_onnx::prelude::*;

use crate::onnx_cache::{ModelCache, prepare_cached};
use crate::onnx_image::{decode_output, encode_tile};
use crate::onnx_runtime::RuntimeChoice;

#[derive(Clone, Copy, Debug)]
struct Bounds {
    x0: u32,
    y0: u32,
    x1: u32,
    y1: u32,
}

impl Bounds {
    fn width(self) -> u32 {
        self.x1 - self.x0
    }

    fn height(self) -> u32 {
        self.y1 - self.y0
    }

    fn validate(self, width: u32, height: u32) -> Result<(), AiError> {
        if self.x0 >= self.x1 || self.y0 >= self.y1 || self.x1 > width || self.y1 > height {
            return Err(AiError::Provider(format!(
                "invalid tile bounds {self:?} for {width}x{height}"
            )));
        }
        Ok(())
    }

    fn scaled(self, scale: u32) -> Result<Self, AiError> {
        Ok(Self {
            x0: self.x0.checked_mul(scale).ok_or_else(|| {
                AiError::Provider("scaled tile x coordinate overflows u32".to_string())
            })?,
            y0: self.y0.checked_mul(scale).ok_or_else(|| {
                AiError::Provider("scaled tile y coordinate overflows u32".to_string())
            })?,
            x1: self.x1.checked_mul(scale).ok_or_else(|| {
                AiError::Provider("scaled tile x coordinate overflows u32".to_string())
            })?,
            y1: self.y1.checked_mul(scale).ok_or_else(|| {
                AiError::Provider("scaled tile y coordinate overflows u32".to_string())
            })?,
        })
    }
}

fn pixel_index(x: u32, y: u32, width: u32) -> usize {
    y as usize * width as usize + x as usize
}

fn crop_tile(tile: &LinearImageTile, bounds: Bounds) -> Result<LinearImageTile, AiError> {
    bounds.validate(tile.width(), tile.height())?;
    let capacity = (bounds.width() as usize)
        .checked_mul(bounds.height() as usize)
        .ok_or_else(|| {
            AiError::Provider("tile dimensions overflow addressable memory".to_string())
        })?;
    let mut samples = Vec::with_capacity(capacity);
    let mut alpha = tile.alpha().map(|_| Vec::with_capacity(capacity));
    for y in bounds.y0..bounds.y1 {
        for x in bounds.x0..bounds.x1 {
            let index = pixel_index(x, y, tile.width());
            samples.push(tile.samples()[index]);
            if let (Some(destination), Some(source)) = (&mut alpha, tile.alpha()) {
                destination.push(source[index]);
            }
        }
    }
    LinearImageTile::new(bounds.width(), bounds.height(), samples, alpha)
}

struct OutputCanvas {
    width: u32,
    height: u32,
    samples: Vec<[f32; 3]>,
    alpha: Option<Vec<f32>>,
}

impl OutputCanvas {
    fn new(input: &LinearImageTile, scale: u32) -> Result<Self, AiError> {
        let width = input
            .width()
            .checked_mul(scale)
            .ok_or_else(|| AiError::Provider("output width overflows u32".to_string()))?;
        let height = input
            .height()
            .checked_mul(scale)
            .ok_or_else(|| AiError::Provider("output height overflows u32".to_string()))?;
        let pixels = (width as usize)
            .checked_mul(height as usize)
            .ok_or_else(|| {
                AiError::Provider("output dimensions overflow addressable memory".to_string())
            })?;
        Ok(Self {
            width,
            height,
            samples: vec![[0.0; 3]; pixels],
            alpha: input.alpha().map(|_| vec![0.0; pixels]),
        })
    }

    fn copy_from(
        &mut self,
        source: &LinearImageTile,
        source_bounds: Bounds,
        destination: Bounds,
    ) -> Result<(), AiError> {
        source_bounds.validate(source.width(), source.height())?;
        destination.validate(self.width, self.height)?;
        if source_bounds.width() != destination.width()
            || source_bounds.height() != destination.height()
        {
            return Err(AiError::Provider(
                "source and destination tile dimensions differ".to_string(),
            ));
        }
        if source.alpha().is_some() != self.alpha.is_some() {
            return Err(AiError::Provider(
                "source and destination alpha channels differ".to_string(),
            ));
        }
        for y in 0..source_bounds.height() {
            for x in 0..source_bounds.width() {
                let source_index =
                    pixel_index(source_bounds.x0 + x, source_bounds.y0 + y, source.width());
                let destination_index =
                    pixel_index(destination.x0 + x, destination.y0 + y, self.width);
                self.samples[destination_index] = source.samples()[source_index];
            }
        }
        if let (Some(destination_alpha), Some(source_alpha)) = (&mut self.alpha, source.alpha()) {
            for y in 0..source_bounds.height() {
                for x in 0..source_bounds.width() {
                    let source_index =
                        pixel_index(source_bounds.x0 + x, source_bounds.y0 + y, source.width());
                    let destination_index =
                        pixel_index(destination.x0 + x, destination.y0 + y, self.width);
                    destination_alpha[destination_index] = source_alpha[source_index];
                }
            }
        }
        Ok(())
    }

    fn finish(self) -> Result<LinearImageTile, AiError> {
        LinearImageTile::new(self.width, self.height, self.samples, self.alpha)
    }
}

struct ExecutionContext<'a> {
    cache: &'a Mutex<ModelCache>,
    capability: AiCapability,
    path: &'a Path,
    bytes: &'a [u8],
    adapter: &'a ModelAdapter,
    cancellation: &'a CancellationToken,
    choice: RuntimeChoice,
}

impl ExecutionContext<'_> {
    fn run_single(
        &self,
        tile: &LinearImageTile,
    ) -> Result<(LinearImageTile, InferenceRuntime), AiError> {
        if self.cancellation.is_cancelled() {
            return Err(AiError::Cancelled);
        }
        let prepared = prepare_cached(
            self.cache,
            self.capability,
            self.path,
            self.bytes,
            self.adapter,
            tile.width(),
            tile.height(),
            self.choice,
        )?;
        let input = encode_tile(tile, self.adapter)?;
        if self.cancellation.is_cancelled() {
            return Err(AiError::Cancelled);
        }
        let outputs = prepared
            .runnable
            .run(tvec!(input.into_tvalue()))
            .map_err(|error| AiError::Provider(format!("ONNX inference failed: {error}")))?;
        if self.cancellation.is_cancelled() {
            return Err(AiError::Cancelled);
        }
        if outputs.len() != 1 {
            return Err(AiError::Provider(format!(
                "model returned {} outputs, expected 1",
                outputs.len()
            )));
        }
        let output = decode_output(&outputs[0], tile, self.adapter)?;
        Ok((output, prepared.runtime))
    }

    fn run_tiled(
        &self,
        tile: &LinearImageTile,
    ) -> Result<(LinearImageTile, InferenceRuntime), AiError> {
        if self.cancellation.is_cancelled() {
            return Err(AiError::Cancelled);
        }
        let tile_size = self.adapter.tile_size.ok_or_else(|| {
            AiError::Provider("tiling requires a configured tile_size".to_string())
        })?;
        let scale = self.adapter.expected_scale;
        let mut canvas = OutputCanvas::new(tile, scale)?;
        let mut runtime: Option<InferenceRuntime> = None;
        let mut y0 = 0;
        while y0 < tile.height() {
            let y1 = y0.saturating_add(tile_size).min(tile.height());
            let mut x0 = 0;
            while x0 < tile.width() {
                if self.cancellation.is_cancelled() {
                    return Err(AiError::Cancelled);
                }
                let x1 = x0.saturating_add(tile_size).min(tile.width());
                let core = Bounds { x0, y0, x1, y1 };
                let extended = Bounds {
                    x0: core.x0.saturating_sub(self.adapter.halo),
                    y0: core.y0.saturating_sub(self.adapter.halo),
                    x1: core.x1.saturating_add(self.adapter.halo).min(tile.width()),
                    y1: core.y1.saturating_add(self.adapter.halo).min(tile.height()),
                };
                let input_tile = crop_tile(tile, extended)?;
                let (output, current_runtime) = self.run_single(&input_tile)?;
                if let Some(previous) = runtime
                    && previous != current_runtime
                {
                    return Err(AiError::Provider(format!(
                        "runtime changed during tiled inference: {} then {}",
                        previous.name(),
                        current_runtime.name()
                    )));
                }
                runtime = Some(current_runtime);
                let source_bounds = Bounds {
                    x0: core.x0 - extended.x0,
                    y0: core.y0 - extended.y0,
                    x1: core.x1 - extended.x0,
                    y1: core.y1 - extended.y0,
                }
                .scaled(scale)?;
                canvas.copy_from(&output, source_bounds, core.scaled(scale)?)?;
                x0 = x1;
            }
            y0 = y1;
        }
        let runtime = runtime.ok_or_else(|| {
            AiError::Provider("tiling completed without an inference tile".to_string())
        })?;
        Ok((canvas.finish()?, runtime))
    }
}

pub(crate) fn execute(
    cache: &Mutex<ModelCache>,
    capability: AiCapability,
    path: &Path,
    bytes: &[u8],
    adapter: &ModelAdapter,
    tile: &LinearImageTile,
    cancellation: &CancellationToken,
    choice: RuntimeChoice,
) -> Result<(LinearImageTile, InferenceRuntime), AiError> {
    adapter.validate()?;
    let context = ExecutionContext {
        cache,
        capability,
        path,
        bytes,
        adapter,
        cancellation,
        choice,
    };
    let tiled = adapter
        .tile_size
        .is_some_and(|size| tile.width() > size || tile.height() > size);
    if tiled {
        context.run_tiled(tile)
    } else {
        context.run_single(tile)
    }
}

#[cfg(test)]
#[path = "onnx_execute_tests.rs"]
mod tests;
