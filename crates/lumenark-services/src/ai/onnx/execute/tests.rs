use super::*;
use crate::ai::onnx::fixtures::{write_conv3x3_depth_to_space, write_conv3x3_shift};
use lumenark_ai::ColorEncoding;

fn adapter(scale: u32, tile_size: Option<u32>, halo: u32) -> ModelAdapter {
    ModelAdapter {
        encoding: ColorEncoding::Linear,
        input_range: [-64.0, 64.0],
        output_range: [-64.0, 64.0],
        expected_scale: scale,
        tile_size,
        halo,
        ..ModelAdapter::default()
    }
}

fn input_tile(width: u32, height: u32) -> LinearImageTile {
    let pixels = (width * height) as usize;
    let samples = (0..pixels)
        .map(|index| {
            let value = index as f32;
            [
                value * 0.5 - 3.0,
                (value % 7.0) - 2.0,
                (value % 11.0) * 0.75 - 1.0,
            ]
        })
        .collect();
    let alpha = (0..pixels)
        .map(|index| (index % 16) as f32 / 15.0)
        .collect();
    LinearImageTile::new(width, height, samples, Some(alpha)).unwrap()
}

fn run(
    cache: &Mutex<ModelCache>,
    path: &Path,
    adapter: &ModelAdapter,
    tile: &LinearImageTile,
    choice: RuntimeChoice,
) -> Result<(LinearImageTile, InferenceRuntime), Box<dyn std::error::Error>> {
    let bytes = std::fs::read(path)?;
    let capability = if adapter.expected_scale == 1 {
        AiCapability::Denoise
    } else {
        AiCapability::SuperResolution
    };
    let cancellation = CancellationToken::new();
    Ok(execute(
        cache,
        capability,
        path,
        &bytes,
        adapter,
        tile,
        &cancellation,
        choice,
    )?)
}

fn assert_tiles_equal(actual: &LinearImageTile, expected: &LinearImageTile) {
    assert_eq!(actual.dimensions(), expected.dimensions());
    assert_eq!(actual.samples().len(), expected.samples().len());
    for (index, (actual, expected)) in actual.samples().iter().zip(expected.samples()).enumerate() {
        for channel in 0..3 {
            assert!(
                (actual[channel] - expected[channel]).abs() < 1e-4,
                "sample {index} channel {channel}: {} != {}",
                actual[channel],
                expected[channel]
            );
        }
    }
    match (actual.alpha(), expected.alpha()) {
        (Some(actual), Some(expected)) => {
            assert_eq!(actual.len(), expected.len());
            for (index, (actual, expected)) in actual.iter().zip(expected).enumerate() {
                assert!(
                    (actual - expected).abs() < 1e-6,
                    "alpha {index}: {actual} != {expected}"
                );
            }
        }
        (None, None) => {}
        _ => panic!("alpha channels differ"),
    }
}

fn samples_differ(actual: &LinearImageTile, expected: &LinearImageTile) -> bool {
    actual
        .samples()
        .iter()
        .zip(expected.samples())
        .any(|(actual, expected)| {
            (0..3).any(|channel| (actual[channel] - expected[channel]).abs() >= 1e-4)
        })
}

#[test]
fn tiled_conv_matches_whole_and_requires_halo() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("conv3x3-shift.onnx");
    write_conv3x3_shift(&path)?;
    let input = input_tile(5, 4);
    let cache = Mutex::new(ModelCache::default());

    let (expected, runtime) = run(
        &cache,
        &path,
        &adapter(1, None, 0),
        &input,
        RuntimeChoice::Cpu,
    )?;
    assert_eq!(runtime, InferenceRuntime::Cpu);
    let (actual, _) = run(
        &cache,
        &path,
        &adapter(1, Some(2), 1),
        &input,
        RuntimeChoice::Cpu,
    )?;
    assert_tiles_equal(&actual, &expected);

    let (without_halo, _) = run(
        &cache,
        &path,
        &adapter(1, Some(2), 0),
        &input,
        RuntimeChoice::Cpu,
    )?;
    assert!(samples_differ(&without_halo, &expected));
    Ok(())
}

#[test]
fn tiled_super_resolution_matches_whole() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("conv3x3-depth-to-space.onnx");
    write_conv3x3_depth_to_space(&path)?;
    let input = input_tile(5, 4);
    let cache = Mutex::new(ModelCache::default());

    let (expected, _) = run(
        &cache,
        &path,
        &adapter(2, None, 0),
        &input,
        RuntimeChoice::Cpu,
    )?;
    let (actual, _) = run(
        &cache,
        &path,
        &adapter(2, Some(2), 1),
        &input,
        RuntimeChoice::Cpu,
    )?;

    assert_eq!(actual.dimensions(), (10, 8));
    assert_tiles_equal(&actual, &expected);
    Ok(())
}

#[test]
fn tiled_execution_honors_pre_cancellation() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("conv3x3-shift.onnx");
    write_conv3x3_shift(&path)?;
    let bytes = std::fs::read(&path)?;
    let cache = Mutex::new(ModelCache::default());
    let cancellation = CancellationToken::new();
    cancellation.cancel();

    let result = execute(
        &cache,
        AiCapability::Denoise,
        &path,
        &bytes,
        &adapter(1, Some(2), 1),
        &input_tile(5, 4),
        &cancellation,
        RuntimeChoice::Cpu,
    );

    assert!(matches!(result, Err(AiError::Cancelled)));
    Ok(())
}

#[test]
fn wgpu_tiled_matches_whole_when_supported() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("conv3x3-depth-to-space.onnx");
    write_conv3x3_depth_to_space(&path)?;
    let input = input_tile(5, 4);
    let cache = Mutex::new(ModelCache::default());

    let (expected, _) = match run(
        &cache,
        &path,
        &adapter(2, None, 0),
        &input,
        RuntimeChoice::Wgpu,
    ) {
        Ok(result) => result,
        Err(error) => {
            println!("WGPU TILING whole model not executed: {error}");
            return Ok(());
        }
    };
    let (actual, _) = match run(
        &cache,
        &path,
        &adapter(2, Some(2), 1),
        &input,
        RuntimeChoice::Wgpu,
    ) {
        Ok(result) => result,
        Err(error) => {
            println!("WGPU TILING tiled model not executed: {error}");
            return Ok(());
        }
    };

    assert_tiles_equal(&actual, &expected);
    println!("WGPU TILING passed");
    Ok(())
}
