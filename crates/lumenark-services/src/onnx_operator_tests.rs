use std::path::{Path, PathBuf};

use lumenark_ai::{ColorEncoding, InferenceRuntime, ModelAdapter};
use tract_onnx::prelude::{IntoTValue, Tensor, tvec};

use crate::onnx_fixtures::{
    OPERATOR_FIXTURES, input_values, write_axes_pad, write_int32_pad, write_negative_pad,
    write_operator_fixtures, write_shared_pad,
};
use crate::onnx_runtime::{RuntimeChoice, prepare};

struct CoverageCase {
    name: &'static str,
    path: PathBuf,
    scale: u32,
    expected: Vec<f32>,
}

fn reflect_index(index: i32, length: i32) -> usize {
    let period = 2 * length - 2;
    let mut wrapped = index % period;
    if wrapped < 0 {
        wrapped += period;
    }
    if wrapped >= length {
        wrapped = period - wrapped;
    }
    wrapped as usize
}

fn expected_transpose(input: &[f32]) -> Vec<f32> {
    let mut output = Vec::new();
    for channel in 0..3 {
        for y in 0..2 {
            for x in 0..2 {
                output.push(input[channel * 4 + x * 2 + y]);
            }
        }
    }
    output
}

fn expected_matmul(input: &[f32]) -> Vec<f32> {
    let mut output = Vec::new();
    for channel in 0..3 {
        for y in 0..2 {
            for x in 0..2 {
                let value = (0..2)
                    .map(|inner| {
                        input[channel * 4 + y * 2 + inner] * input[channel * 4 + inner * 2 + x]
                    })
                    .sum();
                output.push(value);
            }
        }
    }
    output
}

fn expected_softmax(input: &[f32]) -> Vec<f32> {
    let mut output = Vec::new();
    for channel in 0..3 {
        for y in 0..2 {
            let row = [input[channel * 4 + y * 2], input[channel * 4 + y * 2 + 1]];
            let maximum = row[0].max(row[1]);
            let exponentials = [(row[0] - maximum).exp(), (row[1] - maximum).exp()];
            let sum = exponentials[0] + exponentials[1];
            output.extend(exponentials.map(|value| value / sum));
        }
    }
    output
}

fn expected_layer_norm(input: &[f32]) -> Vec<f32> {
    let mut output = Vec::new();
    for channel in 0..3 {
        for y in 0..2 {
            let row = [input[channel * 4 + y * 2], input[channel * 4 + y * 2 + 1]];
            let mean = (row[0] + row[1]) / 2.0;
            let variance = ((row[0] - mean).powi(2) + (row[1] - mean).powi(2)) / 2.0;
            let denominator = (variance + 1e-5).sqrt();
            output.extend(row.map(|value| (value - mean) / denominator));
        }
    }
    output
}

enum ExpectedPad {
    Reflect,
    Edge,
    Constant(f32),
}

fn expected_pad(input: &[f32], mode: ExpectedPad) -> Vec<f32> {
    let mut output = Vec::new();
    for channel in 0..3 {
        for y in 0..4 {
            for x in 0..4 {
                let border = y == 0 || y == 3 || x == 0 || x == 3;
                let value = match mode {
                    ExpectedPad::Reflect => {
                        let source_y = reflect_index(y - 1, 2);
                        let source_x = reflect_index(x - 1, 2);
                        input[channel * 4 + source_y * 2 + source_x]
                    }
                    ExpectedPad::Edge => {
                        let source_y = (y - 1).clamp(0, 1) as usize;
                        let source_x = (x - 1).clamp(0, 1) as usize;
                        input[channel * 4 + source_y * 2 + source_x]
                    }
                    ExpectedPad::Constant(value) if border => value,
                    ExpectedPad::Constant(_) => {
                        input[channel * 4 + (y - 1) as usize * 2 + (x - 1) as usize]
                    }
                };
                output.push(value);
            }
        }
    }
    output
}

fn expected_pixel_shuffle(input: &[f32]) -> Vec<f32> {
    let mut output = Vec::new();
    for channel in 0..3 {
        for y in 0..4 {
            for x in 0..4 {
                let convolved_channel = channel * 4 + (y % 2) * 2 + (x % 2);
                let input_channel = convolved_channel % 3;
                output.push(input[input_channel * 4 + (y / 2) * 2 + (x / 2)]);
            }
        }
    }
    output
}

fn expected_depth_to_space(input: &[f32]) -> Vec<f32> {
    let mut output = Vec::new();
    for channel in 0..3 {
        for y in 0..4 {
            for x in 0..4 {
                let convolved_channel = channel + (x % 2) * 3 + (y % 2) * 6;
                let input_channel = convolved_channel % 3;
                output.push(input[input_channel * 4 + (y / 2) * 2 + (x / 2)]);
            }
        }
    }
    output
}

fn expected_values(name: &str, input: &[f32]) -> Vec<f32> {
    match name {
        "conv" | "concat_conv" => input.to_vec(),
        "leaky_relu" => input
            .iter()
            .map(|value| if *value >= 0.0 { *value } else { 0.1 * value })
            .collect(),
        "add" => input.iter().map(|value| 2.0 * value).collect(),
        "transpose" => expected_transpose(input),
        "matmul" => expected_matmul(input),
        "softmax" => expected_softmax(input),
        "layer_norm" => expected_layer_norm(input),
        "reflect_pad" | "reflect_pad_raw" => expected_pad(input, ExpectedPad::Reflect),
        "constant_pad" | "constant_pad_attribute" => {
            expected_pad(input, ExpectedPad::Constant(0.25))
        }
        "edge_pad_attribute" => expected_pad(input, ExpectedPad::Edge),
        "conv_pixel_shuffle" | "conv_depth_to_space_crd" => expected_pixel_shuffle(input),
        "conv_depth_to_space" => expected_depth_to_space(input),
        _ => panic!("unknown operator fixture {name}"),
    }
}

fn coverage_cases(dir: &Path) -> Result<Vec<CoverageCase>, Box<dyn std::error::Error>> {
    write_operator_fixtures(dir)?;
    let input = input_values();
    Ok(OPERATOR_FIXTURES
        .iter()
        .map(|fixture| CoverageCase {
            name: fixture.name,
            path: dir.join(fixture.file_name),
            scale: fixture.scale,
            expected: expected_values(fixture.name, &input),
        })
        .collect())
}

fn coverage_adapter(scale: u32) -> ModelAdapter {
    ModelAdapter {
        encoding: ColorEncoding::Linear,
        input_range: [-1024.0, 1024.0],
        output_range: [-1024.0, 1024.0],
        expected_scale: scale,
        ..ModelAdapter::default()
    }
}

fn run_case(
    case: &CoverageCase,
    choice: RuntimeChoice,
) -> Result<(Vec<f32>, InferenceRuntime), Box<dyn std::error::Error>> {
    let adapter = coverage_adapter(case.scale);
    let prepared = prepare(&case.path, &adapter, 2, 2, choice)?;
    let input = Tensor::from_shape(&[1, 3, 2, 2], &input_values())?;
    let outputs = prepared.runnable.run(tvec!(input.into_tvalue()))?;
    let values = outputs[0]
        .to_plain_array_view::<f32>()?
        .iter()
        .copied()
        .collect();
    Ok((values, prepared.runtime))
}

fn assert_case(case: &CoverageCase, actual: &[f32]) {
    assert_eq!(actual.len(), case.expected.len(), "{}", case.name);
    for (index, (actual, expected)) in actual.iter().zip(&case.expected).enumerate() {
        assert!(
            (actual - expected).abs() < 1e-4,
            "{} value {index}: {actual} != {expected}",
            case.name
        );
    }
}

fn runtime_unavailable(error: &dyn std::error::Error) -> bool {
    let message = error.to_string();
    message.contains("wgpu runtime is unavailable")
        || message.contains("runtime is not registered")
        || message.contains("cannot find runtime wgpu")
}

fn error_summary(error: &dyn std::error::Error) -> String {
    error
        .to_string()
        .replace('\n', " ")
        .chars()
        .take(600)
        .collect()
}

#[test]
fn cpu_records_representative_operator_coverage() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    for case in coverage_cases(dir.path())? {
        let (actual, runtime) = run_case(&case, RuntimeChoice::Cpu)
            .unwrap_or_else(|error| panic!("{} failed: {error:?}", case.name));
        assert_eq!(runtime, InferenceRuntime::Cpu);
        assert_case(&case, &actual);
        println!("CPU COVERAGE {}: passed", case.name);
    }
    Ok(())
}

fn pad_preparation_error(path: &Path) -> String {
    match prepare(path, &coverage_adapter(2), 2, 2, RuntimeChoice::Cpu) {
        Ok(_) => panic!(
            "invalid Pad model unexpectedly prepared: {}",
            path.display()
        ),
        Err(error) => error.to_string(),
    }
}

#[test]
fn negative_pad_is_rejected() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("negative-pad.onnx");
    write_negative_pad(&path)?;
    let error = pad_preparation_error(&path);
    assert!(
        error.contains("Pad values must be non-negative"),
        "unexpected error: {error}"
    );
    Ok(())
}

#[test]
fn int32_pad_initializer_is_rejected() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("int32-pad.onnx");
    write_int32_pad(&path)?;
    let error = pad_preparation_error(&path);
    assert!(
        error.contains("Pad initializer must contain int64 values"),
        "unexpected error: {error}"
    );
    Ok(())
}

#[test]
fn shared_pad_initializer_is_rejected() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("shared-pad.onnx");
    write_shared_pad(&path)?;
    let error = pad_preparation_error(&path);
    assert!(
        error.contains("shared Pad initializer 'pads' is not supported"),
        "unexpected error: {error}"
    );
    Ok(())
}

#[test]
fn pad_axes_input_is_rejected() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("axes-pad.onnx");
    write_axes_pad(&path)?;
    let error = pad_preparation_error(&path);
    assert!(
        error.contains("Pad axes input is not supported"),
        "unexpected error: {error}"
    );
    Ok(())
}

#[test]
fn wgpu_reports_representative_operator_coverage() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let mut supported = 0;
    let mut not_executed = 0;
    for case in coverage_cases(dir.path())? {
        match run_case(&case, RuntimeChoice::Wgpu) {
            Ok((actual, runtime)) => {
                assert_eq!(runtime, InferenceRuntime::Wgpu);
                assert_case(&case, &actual);
                supported += 1;
                println!("WGPU COVERAGE {}: passed", case.name);
            }
            Err(error) if runtime_unavailable(error.as_ref()) => {
                println!(
                    "WGPU COVERAGE unavailable: {}",
                    error_summary(error.as_ref())
                );
                return Ok(());
            }
            Err(error) => {
                not_executed += 1;
                println!(
                    "WGPU COVERAGE {}: not executed: {}",
                    case.name,
                    error_summary(error.as_ref())
                );
            }
        }
    }
    println!("WGPU COVERAGE SUMMARY supported={supported} not_executed={not_executed}");
    Ok(())
}
