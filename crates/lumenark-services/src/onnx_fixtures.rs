//! Tiny generated ONNX models used by inference tests. No weights are downloaded.

use std::path::Path;

use prost::Message;
use tract_onnx::pb::{
    GraphProto, ModelProto, NodeProto, OperatorSetIdProto, TensorProto, TensorShapeProto,
    TypeProto, ValueInfoProto, type_proto,
};

fn value_info(name: &str) -> ValueInfoProto {
    ValueInfoProto {
        name: name.into(),
        r#type: Some(TypeProto {
            value: Some(type_proto::Value::TensorType(type_proto::Tensor {
                elem_type: 1,
                shape: Some(TensorShapeProto {
                    dim: vec![Default::default(); 4],
                }),
            })),
            ..Default::default()
        }),
        ..Default::default()
    }
}

fn graph(name: &str, node: NodeProto, initializer: Vec<TensorProto>) -> ModelProto {
    ModelProto {
        ir_version: 8,
        producer_name: "lumenark-tests".into(),
        graph: Some(GraphProto {
            node: vec![node],
            name: name.into(),
            input: vec![value_info("input")],
            output: vec![value_info("output")],
            initializer,
            ..Default::default()
        }),
        opset_import: vec![OperatorSetIdProto {
            domain: String::new(),
            version: 13,
        }],
        ..Default::default()
    }
}

fn identity_model() -> ModelProto {
    graph(
        "identity",
        NodeProto {
            input: vec!["input".into()],
            output: vec!["output".into()],
            name: "identity".into(),
            op_type: "Identity".into(),
            ..Default::default()
        },
        vec![],
    )
}

fn resize_x2_model() -> ModelProto {
    graph(
        "resize_x2",
        NodeProto {
            input: vec!["input".into(), String::new(), "scales".into()],
            output: vec!["output".into()],
            name: "resize_x2".into(),
            op_type: "Resize".into(),
            ..Default::default()
        },
        vec![TensorProto {
            dims: vec![4],
            data_type: 1,
            float_data: vec![1.0, 1.0, 2.0, 2.0],
            name: "scales".into(),
            ..Default::default()
        }],
    )
}

pub(crate) fn write_identity(path: &Path) -> std::io::Result<()> {
    std::fs::write(path, identity_model().encode_to_vec())
}

pub(crate) fn write_resize_x2(path: &Path) -> std::io::Result<()> {
    std::fs::write(path, resize_x2_model().encode_to_vec())
}

/// NCHW values for a 1×3×2×2 input, including negative and above-white samples.
pub(crate) fn input_values() -> Vec<f32> {
    (0..12).map(|index| index as f32 - 1.0).collect()
}

/// Expected NCHW values after nearest-neighbor scaling of [`input_values`].
pub(crate) fn expected_values(scale: usize) -> Vec<f32> {
    let input = input_values();
    let side = 2 * scale;
    let mut expected = Vec::new();
    for channel in 0..3 {
        for y in 0..side {
            for x in 0..side {
                expected.push(input[channel * 4 + (y / scale) * 2 + (x / scale)]);
            }
        }
    }
    expected
}

/// Convert planar NCHW values to the interleaved samples of a linear tile.
pub(crate) fn tile_samples(values: &[f32], side: usize) -> Vec<[f32; 3]> {
    let pixels = side * side;
    (0..pixels)
        .map(|pixel| {
            [
                values[pixel],
                values[pixels + pixel],
                values[2 * pixels + pixel],
            ]
        })
        .collect()
}
