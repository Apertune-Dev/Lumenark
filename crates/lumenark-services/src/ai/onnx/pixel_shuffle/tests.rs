use lumenark_ai::{ColorEncoding, ModelAdapter};

use crate::ai::onnx::fixtures::{
    write_pixel_shuffle_invalid_depth, write_pixel_shuffle_with_blocksize,
    write_pixel_shuffle_zero_blocksize,
};
use crate::ai::onnx::runtime::{RuntimeChoice, prepare};

fn adapter() -> ModelAdapter {
    ModelAdapter {
        encoding: ColorEncoding::Linear,
        input_range: [-16.0, 16.0],
        output_range: [-16.0, 16.0],
        expected_scale: 2,
        ..ModelAdapter::default()
    }
}

#[test]
fn zero_blocksize_is_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("pixel-shuffle-zero.onnx");
    write_pixel_shuffle_zero_blocksize(&path).unwrap();

    let error = match prepare(&path, &adapter(), 2, 2, RuntimeChoice::Cpu) {
        Ok(_) => panic!("zero blocksize unexpectedly prepared"),
        Err(error) => error,
    };

    assert!(error.to_string().contains("non-zero"), "{error}");
}

#[test]
fn excessive_blocksize_is_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("pixel-shuffle-excessive.onnx");
    write_pixel_shuffle_with_blocksize(&path, i64::MAX).unwrap();

    let result = prepare(&path, &adapter(), 2, 2, RuntimeChoice::Cpu);

    assert!(result.is_err());
}

#[test]
fn non_divisible_input_channels_are_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("pixel-shuffle-invalid-depth.onnx");
    write_pixel_shuffle_invalid_depth(&path).unwrap();

    let error = match prepare(&path, &adapter(), 2, 2, RuntimeChoice::Cpu) {
        Ok(_) => panic!("invalid channel count unexpectedly prepared"),
        Err(error) => error,
    };

    assert!(error.to_string().contains("divisible"), "{error}");
}
