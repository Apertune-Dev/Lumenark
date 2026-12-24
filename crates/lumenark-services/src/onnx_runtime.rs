//! ONNX model preparation and runtime selection.

use std::path::Path;

use lumenark_ai::{AiError, InferenceRuntime, ModelAdapter, TensorLayout};
use tract_onnx::prelude::*;
use tract_onnx::tract_core::dims;
use tract_onnx::tract_hir::infer::GenericFactoid;

pub(crate) const HEALTH_CHECK_DIMENSIONS: [u32; 2] = [64, 64];
const MAX_SIDE: u32 = 16_384;

pub(crate) struct PreparedModel {
    pub runnable: Box<dyn Runnable>,
    pub runtime: InferenceRuntime,
    pub adapter_name: Option<String>,
}

impl PreparedModel {
    pub fn description(&self) -> String {
        match &self.adapter_name {
            Some(adapter) => format!("{} — {adapter}", self.runtime.name()),
            None => self.runtime.name().to_string(),
        }
    }
}

// Explicit choices are exercised by runtime tests; production uses `Auto`.
#[cfg_attr(not(test), allow(dead_code))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RuntimeChoice {
    Auto,
    Cpu,
    Wgpu,
}

pub(crate) fn prepare(
    path: &Path,
    adapter: &ModelAdapter,
    width: u32,
    height: u32,
    choice: RuntimeChoice,
) -> Result<PreparedModel, AiError> {
    adapter.validate()?;
    let (output_width, output_height) = output_dimensions(adapter, width, height)?;
    let (runtime, runtime_kind, adapter_name) = select_runtime(choice)?;

    let model = tract_onnx::onnx()
        .model_for_path(path)
        .map_err(|error| model_error(path, "load", error))?;
    validate_input_signature(&model)?;

    let input_shape = match adapter.layout {
        TensorLayout::Nchw => dims!(1, 3, height as usize, width as usize),
        TensorLayout::Nhwc => dims!(1, height as usize, width as usize, 3),
    };
    let model = model
        .with_input_fact(0, f32::fact(input_shape).into())
        .map_err(|error| model_error(path, "set input signature for", error))?
        .into_optimized()
        .map_err(|error| model_error(path, "optimize", error))?;
    validate_output_signature(&model, adapter, output_width, output_height)?;

    let runnable = runtime
        .prepare(model)
        .map_err(|error| model_error(path, "prepare for runtime", error))?;
    Ok(PreparedModel {
        runnable,
        runtime: runtime_kind,
        adapter_name,
    })
}

fn output_dimensions(
    adapter: &ModelAdapter,
    width: u32,
    height: u32,
) -> Result<(u32, u32), AiError> {
    if width == 0 || height == 0 || width > MAX_SIDE || height > MAX_SIDE {
        return Err(AiError::Provider(format!(
            "image dimensions {width}x{height} are outside 1–{MAX_SIDE}"
        )));
    }
    if let Some(expected) = adapter.input_dimensions
        && expected != [height, width]
    {
        return Err(AiError::Provider(format!(
            "model expects input {}x{}, got {height}x{width}",
            expected[0], expected[1]
        )));
    }
    let output_width = width
        .checked_mul(adapter.expected_scale)
        .ok_or_else(|| AiError::Provider("output width overflows u32".to_string()))?;
    let output_height = height
        .checked_mul(adapter.expected_scale)
        .ok_or_else(|| AiError::Provider("output height overflows u32".to_string()))?;
    if output_width > MAX_SIDE || output_height > MAX_SIDE {
        return Err(AiError::Provider(format!(
            "output dimensions {output_width}x{output_height} exceed {MAX_SIDE}"
        )));
    }
    Ok((output_width, output_height))
}

fn validate_input_signature(model: &InferenceModel) -> Result<(), AiError> {
    let input = model
        .input_fact(0)
        .map_err(|error| AiError::Provider(format!("model has no input 0: {error}")))?;
    if input.datum_type != f32::datum_type().into() {
        return Err(AiError::Provider(format!(
            "model input must be f32, got {:?}",
            input.datum_type
        )));
    }
    let rank = input.shape.rank();
    if rank != GenericFactoid::Only(4) {
        return Err(AiError::Provider(format!(
            "model input must have rank 4, got {rank:?}"
        )));
    }
    Ok(())
}

fn validate_output_signature(
    model: &TypedModel,
    adapter: &ModelAdapter,
    width: u32,
    height: u32,
) -> Result<(), AiError> {
    let output = model
        .output_fact(0)
        .map_err(|error| AiError::Provider(format!("model has no output 0: {error}")))?;
    if output.datum_type != f32::datum_type() {
        return Err(AiError::Provider(format!(
            "model output must be f32, got {:?}",
            output.datum_type
        )));
    }
    let shape = output.shape.as_concrete().ok_or_else(|| {
        AiError::Provider("model output shape is not concrete after optimization".to_string())
    })?;
    let dimensions: TVec<usize> = shape.iter().copied().collect();
    validate_shape(&dimensions, adapter, width, height, "output")
}

fn validate_shape(
    dimensions: &[usize],
    adapter: &ModelAdapter,
    width: u32,
    height: u32,
    name: &str,
) -> Result<(), AiError> {
    if dimensions.len() != 4 {
        return Err(AiError::Provider(format!(
            "model {name} must have rank 4, got {dimensions:?}"
        )));
    }
    let (batch, channels, actual_height, actual_width) = match adapter.layout {
        TensorLayout::Nchw => (dimensions[0], dimensions[1], dimensions[2], dimensions[3]),
        TensorLayout::Nhwc => (dimensions[0], dimensions[3], dimensions[1], dimensions[2]),
    };
    if batch != 1 || channels != 3 {
        return Err(AiError::Provider(format!(
            "model {name} must have batch 1 and 3 channels, got {dimensions:?}"
        )));
    }
    if actual_height != height as usize || actual_width != width as usize {
        return Err(AiError::Provider(format!(
            "model {name} dimensions are {actual_height}x{actual_width}, expected {height}x{width}"
        )));
    }
    Ok(())
}

fn select_runtime(
    choice: RuntimeChoice,
) -> Result<(&'static dyn Runtime, InferenceRuntime, Option<String>), AiError> {
    match choice {
        RuntimeChoice::Cpu => Ok((runtime_named("default")?, InferenceRuntime::Cpu, None)),
        RuntimeChoice::Wgpu => {
            let (runtime, adapter) = wgpu_runtime()?;
            Ok((runtime, InferenceRuntime::Wgpu, Some(adapter)))
        }
        RuntimeChoice::Auto => match wgpu_runtime() {
            Ok((runtime, adapter)) => Ok((runtime, InferenceRuntime::Wgpu, Some(adapter))),
            Err(error) => {
                tracing::warn!(%error, "wgpu unavailable; using CPU tract fallback");
                Ok((runtime_named("default")?, InferenceRuntime::Cpu, None))
            }
        },
    }
}

fn wgpu_runtime() -> Result<(&'static dyn Runtime, String), AiError> {
    let runtime = runtime_named("wgpu")?;
    runtime
        .check()
        .map_err(|error| AiError::Provider(format!("wgpu runtime is unavailable: {error}")))?;
    let adapter = tract_wgpu::wgpu_context().device().adapter_info().name;
    Ok((runtime, adapter))
}

fn runtime_named(name: &str) -> Result<&'static dyn Runtime, AiError> {
    runtime_for_name(name)
        .map_err(|error| AiError::Provider(format!("cannot find runtime {name}: {error}")))?
        .ok_or_else(|| AiError::Provider(format!("runtime is not registered: {name}")))
}

fn model_error(path: &Path, action: &str, error: impl std::fmt::Display) -> AiError {
    AiError::Provider(format!(
        "cannot {action} ONNX model {}: {error}",
        path.display()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::onnx_fixtures::{expected_values, input_values, write_identity, write_resize_x2};
    use lumenark_ai::ColorEncoding;
    use tract_onnx::prelude::IntoTValue;

    fn adapter(scale: u32) -> ModelAdapter {
        ModelAdapter {
            encoding: ColorEncoding::Linear,
            input_range: [-16.0, 16.0],
            output_range: [-16.0, 16.0],
            expected_scale: scale,
            ..ModelAdapter::default()
        }
    }

    fn run_model(
        path: &Path,
        scale: u32,
        choice: RuntimeChoice,
    ) -> Result<(Vec<f32>, InferenceRuntime), Box<dyn std::error::Error>> {
        let adapter = adapter(scale);
        let prepared = prepare(path, &adapter, 2, 2, choice)?;
        let input = Tensor::from_shape(&[1, 3, 2, 2], &input_values())?;
        let outputs = prepared.runnable.run(tvec!(input.into_tvalue()))?;
        let values = outputs[0]
            .to_plain_array_view::<f32>()?
            .iter()
            .copied()
            .collect();
        Ok((values, prepared.runtime))
    }

    fn assert_values(actual: &[f32], expected: &[f32]) {
        assert_eq!(actual.len(), expected.len());
        for (index, (actual, expected)) in actual.iter().zip(expected).enumerate() {
            assert!(
                (actual - expected).abs() < 1e-5,
                "value {index}: {actual} != {expected}"
            );
        }
    }

    #[test]
    fn cpu_executes_identity_and_super_resolution() -> Result<(), Box<dyn std::error::Error>> {
        let dir = tempfile::tempdir()?;
        let identity = dir.path().join("identity.onnx");
        let resize = dir.path().join("resize-x2.onnx");
        write_identity(&identity)?;
        write_resize_x2(&resize)?;
        for (path, scale) in [(&identity, 1), (&resize, 2)] {
            let (values, runtime) = run_model(path, scale, RuntimeChoice::Cpu)?;
            assert_eq!(runtime, InferenceRuntime::Cpu);
            assert_values(&values, &expected_values(scale as usize));
        }
        Ok(())
    }

    #[test]
    fn wgpu_executes_identity_and_super_resolution_when_available()
    -> Result<(), Box<dyn std::error::Error>> {
        let dir = tempfile::tempdir()?;
        let identity = dir.path().join("identity.onnx");
        let resize = dir.path().join("resize-x2.onnx");
        write_identity(&identity)?;
        write_resize_x2(&resize)?;
        for (path, scale) in [(&identity, 1), (&resize, 2)] {
            match run_model(path, scale, RuntimeChoice::Wgpu) {
                Ok((values, runtime)) => {
                    assert_eq!(runtime, InferenceRuntime::Wgpu);
                    assert_values(&values, &expected_values(scale as usize));
                    println!("wgpu runtime passed for {}", path.display());
                }
                Err(error)
                    if error.to_string().contains("wgpu runtime is unavailable")
                        || error.to_string().contains("runtime is not registered") =>
                {
                    eprintln!("skipping wgpu test: {error}");
                    return Ok(());
                }
                Err(error) => return Err(error),
            }
        }
        Ok(())
    }
}
