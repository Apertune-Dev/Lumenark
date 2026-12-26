//! Tiny generated ONNX models used by inference tests. No weights are downloaded.

use std::path::Path;

use prost::Message;
use tract_onnx::pb::{
    AttributeProto, GraphProto, ModelProto, NodeProto, OperatorSetIdProto, TensorProto,
    TensorShapeProto, TypeProto, ValueInfoProto, attribute_proto, type_proto,
};

#[derive(Clone, Copy, Debug)]
pub(crate) struct OperatorFixture {
    pub name: &'static str,
    pub file_name: &'static str,
    pub scale: u32,
}

pub(crate) const OPERATOR_FIXTURES: [OperatorFixture; 16] = [
    OperatorFixture {
        name: "conv",
        file_name: "conv.onnx",
        scale: 1,
    },
    OperatorFixture {
        name: "leaky_relu",
        file_name: "leaky-relu.onnx",
        scale: 1,
    },
    OperatorFixture {
        name: "add",
        file_name: "add.onnx",
        scale: 1,
    },
    OperatorFixture {
        name: "concat_conv",
        file_name: "concat-conv.onnx",
        scale: 1,
    },
    OperatorFixture {
        name: "transpose",
        file_name: "transpose.onnx",
        scale: 1,
    },
    OperatorFixture {
        name: "matmul",
        file_name: "matmul.onnx",
        scale: 1,
    },
    OperatorFixture {
        name: "softmax",
        file_name: "softmax.onnx",
        scale: 1,
    },
    OperatorFixture {
        name: "layer_norm",
        file_name: "layer-norm.onnx",
        scale: 1,
    },
    OperatorFixture {
        name: "reflect_pad",
        file_name: "reflect-pad.onnx",
        scale: 2,
    },
    OperatorFixture {
        name: "reflect_pad_raw",
        file_name: "reflect-pad-raw.onnx",
        scale: 2,
    },
    OperatorFixture {
        name: "constant_pad",
        file_name: "constant-pad.onnx",
        scale: 2,
    },
    OperatorFixture {
        name: "constant_pad_attribute",
        file_name: "constant-pad-attribute.onnx",
        scale: 2,
    },
    OperatorFixture {
        name: "edge_pad_attribute",
        file_name: "edge-pad-attribute.onnx",
        scale: 2,
    },
    OperatorFixture {
        name: "conv_pixel_shuffle",
        file_name: "conv-pixel-shuffle.onnx",
        scale: 2,
    },
    OperatorFixture {
        name: "conv_depth_to_space",
        file_name: "conv-depth-to-space.onnx",
        scale: 2,
    },
    OperatorFixture {
        name: "conv_depth_to_space_crd",
        file_name: "conv-depth-to-space-crd.onnx",
        scale: 2,
    },
];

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
    graph_with_opset(name, vec![node], initializer, 13)
}

fn graph_with_nodes(
    name: &str,
    nodes: Vec<NodeProto>,
    initializer: Vec<TensorProto>,
) -> ModelProto {
    graph_with_opset(name, nodes, initializer, 13)
}

fn graph_with_opset(
    name: &str,
    nodes: Vec<NodeProto>,
    initializer: Vec<TensorProto>,
    opset: i64,
) -> ModelProto {
    ModelProto {
        ir_version: 8,
        producer_name: "lumenark-tests".into(),
        graph: Some(GraphProto {
            node: nodes,
            name: name.into(),
            input: vec![value_info("input")],
            output: vec![value_info("output")],
            initializer,
            ..Default::default()
        }),
        opset_import: vec![OperatorSetIdProto {
            domain: String::new(),
            version: opset,
        }],
        ..Default::default()
    }
}

fn node(
    op_type: &str,
    inputs: &[&str],
    outputs: &[&str],
    attribute: Vec<AttributeProto>,
) -> NodeProto {
    NodeProto {
        input: inputs.iter().map(|value| (*value).into()).collect(),
        output: outputs.iter().map(|value| (*value).into()).collect(),
        name: op_type.into(),
        op_type: op_type.into(),
        attribute,
        ..Default::default()
    }
}

fn int_attribute(name: &str, value: i64) -> AttributeProto {
    AttributeProto {
        name: name.into(),
        r#type: attribute_proto::AttributeType::Int as i32,
        i: value,
        ..Default::default()
    }
}

fn ints_attribute(name: &str, values: &[i64]) -> AttributeProto {
    AttributeProto {
        name: name.into(),
        r#type: attribute_proto::AttributeType::Ints as i32,
        ints: values.to_vec(),
        ..Default::default()
    }
}

fn float_attribute(name: &str, value: f32) -> AttributeProto {
    AttributeProto {
        name: name.into(),
        r#type: attribute_proto::AttributeType::Float as i32,
        f: value,
        ..Default::default()
    }
}

fn string_attribute(name: &str, value: &str) -> AttributeProto {
    AttributeProto {
        name: name.into(),
        r#type: attribute_proto::AttributeType::String as i32,
        s: value.as_bytes().to_vec(),
        ..Default::default()
    }
}

fn float_tensor(name: &str, dims: Vec<i64>, values: Vec<f32>) -> TensorProto {
    TensorProto {
        dims,
        data_type: 1,
        float_data: values,
        name: name.into(),
        ..Default::default()
    }
}

fn int64_tensor(name: &str, values: &[i64]) -> TensorProto {
    TensorProto {
        dims: vec![values.len() as i64],
        data_type: crate::ai::onnx::compat::ONNX_INT64,
        int64_data: values.to_vec(),
        name: name.into(),
        ..Default::default()
    }
}

fn int64_raw_tensor(name: &str, values: &[i64]) -> TensorProto {
    TensorProto {
        dims: vec![values.len() as i64],
        data_type: crate::ai::onnx::compat::ONNX_INT64,
        raw_data: values
            .iter()
            .flat_map(|value| value.to_le_bytes())
            .collect(),
        name: name.into(),
        ..Default::default()
    }
}

fn identity_model() -> ModelProto {
    graph(
        "identity",
        node("Identity", &["input"], &["output"], vec![]),
        vec![],
    )
}

fn resize_x2_model() -> ModelProto {
    graph(
        "resize_x2",
        node("Resize", &["input", "", "scales"], &["output"], vec![]),
        vec![float_tensor("scales", vec![4], vec![1.0, 1.0, 2.0, 2.0])],
    )
}

fn conv_model() -> ModelProto {
    let mut weights = vec![0.0; 9];
    for channel in 0..3 {
        weights[channel * 3 + channel] = 1.0;
    }
    graph(
        "conv",
        node("Conv", &["input", "weight"], &["output"], vec![]),
        vec![float_tensor("weight", vec![3, 3, 1, 1], weights)],
    )
}

fn leaky_relu_model() -> ModelProto {
    graph(
        "leaky_relu",
        node(
            "LeakyRelu",
            &["input"],
            &["output"],
            vec![float_attribute("alpha", 0.1)],
        ),
        vec![],
    )
}

fn add_model() -> ModelProto {
    graph(
        "add",
        node("Add", &["input", "input"], &["output"], vec![]),
        vec![],
    )
}

fn concat_conv_model() -> ModelProto {
    let mut weights = vec![0.0; 18];
    for channel in 0..3 {
        weights[channel * 6 + channel] = 1.0;
    }
    graph_with_nodes(
        "concat_conv",
        vec![
            node(
                "Concat",
                &["input", "input"],
                &["concatenated"],
                vec![int_attribute("axis", 1)],
            ),
            node("Conv", &["concatenated", "weight"], &["output"], vec![]),
        ],
        vec![float_tensor("weight", vec![3, 6, 1, 1], weights)],
    )
}

fn transpose_model() -> ModelProto {
    graph(
        "transpose",
        node(
            "Transpose",
            &["input"],
            &["output"],
            vec![ints_attribute("perm", &[0, 1, 3, 2])],
        ),
        vec![],
    )
}

fn matmul_model() -> ModelProto {
    graph(
        "matmul",
        node("MatMul", &["input", "input"], &["output"], vec![]),
        vec![],
    )
}

fn softmax_model() -> ModelProto {
    graph(
        "softmax",
        node(
            "Softmax",
            &["input"],
            &["output"],
            vec![int_attribute("axis", 3)],
        ),
        vec![],
    )
}

fn layer_norm_model() -> ModelProto {
    graph_with_opset(
        "layer_norm",
        vec![node(
            "LayerNormalization",
            &["input", "scale", "bias"],
            &["output"],
            vec![int_attribute("axis", -1), float_attribute("epsilon", 1e-5)],
        )],
        vec![
            float_tensor("scale", vec![1], vec![1.0]),
            float_tensor("bias", vec![1], vec![0.0]),
        ],
        17,
    )
}

fn pad_values() -> [i64; 8] {
    [0, 0, 1, 1, 0, 0, 1, 1]
}

fn reflect_pad_model_with_tensor(pads: TensorProto) -> ModelProto {
    graph(
        "reflect_pad",
        node(
            "Pad",
            &["input", "pads"],
            &["output"],
            vec![string_attribute("mode", "reflect")],
        ),
        vec![pads],
    )
}

fn reflect_pad_model() -> ModelProto {
    reflect_pad_model_with_tensor(int64_tensor("pads", &pad_values()))
}

fn reflect_pad_raw_model() -> ModelProto {
    reflect_pad_model_with_tensor(int64_raw_tensor("pads", &pad_values()))
}

fn constant_pad_model() -> ModelProto {
    graph(
        "constant_pad",
        node(
            "Pad",
            &["input", "pads", "constant_value"],
            &["output"],
            vec![string_attribute("mode", "constant")],
        ),
        vec![
            int64_tensor("pads", &pad_values()),
            float_tensor("constant_value", vec![], vec![0.25]),
        ],
    )
}

fn constant_pad_attribute_model() -> ModelProto {
    graph_with_opset(
        "constant_pad_attribute",
        vec![node(
            "Pad",
            &["input"],
            &["output"],
            vec![
                ints_attribute("pads", &pad_values()),
                string_attribute("mode", "constant"),
                float_attribute("value", 0.25),
            ],
        )],
        vec![],
        11,
    )
}

fn edge_pad_attribute_model() -> ModelProto {
    graph_with_opset(
        "edge_pad_attribute",
        vec![node(
            "Pad",
            &["input"],
            &["output"],
            vec![
                ints_attribute("pads", &pad_values()),
                string_attribute("mode", "edge"),
            ],
        )],
        vec![],
        11,
    )
}

fn negative_pad_model() -> ModelProto {
    reflect_pad_model_with_tensor(int64_tensor("pads", &[0, 0, -1, 1, 0, 0, 1, 1]))
}

fn int32_pad_model() -> ModelProto {
    let mut pads = int64_tensor("pads", &pad_values());
    pads.data_type = 6; // ONNX INT32, not INT64.
    reflect_pad_model_with_tensor(pads)
}

fn shared_pad_model() -> ModelProto {
    graph_with_nodes(
        "shared_pad",
        vec![
            node(
                "Pad",
                &["input", "pads"],
                &["padded"],
                vec![string_attribute("mode", "reflect")],
            ),
            node(
                "Pad",
                &["padded", "pads"],
                &["output"],
                vec![string_attribute("mode", "reflect")],
            ),
        ],
        vec![int64_tensor("pads", &pad_values())],
    )
}

fn axes_pad_model() -> ModelProto {
    graph_with_opset(
        "axes_pad",
        vec![node(
            "Pad",
            &["input", "pads", "", "axes"],
            &["output"],
            vec![string_attribute("mode", "reflect")],
        )],
        vec![
            int64_tensor("pads", &[1, 1, 1, 1]),
            int64_tensor("axes", &[2, 3]),
        ],
        18,
    )
}

fn rearrangement_weights() -> Vec<f32> {
    let mut weights = vec![0.0; 36];
    for output_channel in 0..12 {
        for input_channel in 0..3 {
            if output_channel % 3 == input_channel {
                weights[output_channel * 3 + input_channel] = 1.0;
            }
        }
    }
    weights
}

fn pixel_shuffle_node(input: &str, blocksize: i64) -> NodeProto {
    node(
        "PixelShuffle",
        &[input],
        &["output"],
        vec![int_attribute("blocksize", blocksize)],
    )
}

fn conv_pixel_shuffle_model_with_blocksize(blocksize: i64) -> ModelProto {
    graph_with_nodes(
        "conv_pixel_shuffle",
        vec![
            node("Conv", &["input", "weight"], &["convolved"], vec![]),
            pixel_shuffle_node("convolved", blocksize),
        ],
        vec![float_tensor(
            "weight",
            vec![12, 3, 1, 1],
            rearrangement_weights(),
        )],
    )
}

fn conv_pixel_shuffle_model() -> ModelProto {
    conv_pixel_shuffle_model_with_blocksize(2)
}

fn conv_depth_to_space_model_with_mode(name: &str, mode: &str) -> ModelProto {
    graph_with_opset(
        name,
        vec![
            node("Conv", &["input", "weight"], &["convolved"], vec![]),
            node(
                "DepthToSpace",
                &["convolved"],
                &["output"],
                vec![
                    int_attribute("blocksize", 2),
                    string_attribute("mode", mode),
                ],
            ),
        ],
        vec![float_tensor(
            "weight",
            vec![12, 3, 1, 1],
            rearrangement_weights(),
        )],
        11,
    )
}

fn conv_depth_to_space_model() -> ModelProto {
    conv_depth_to_space_model_with_mode("conv_depth_to_space", "DCR")
}

fn conv_depth_to_space_crd_model() -> ModelProto {
    conv_depth_to_space_model_with_mode("conv_depth_to_space_crd", "CRD")
}

fn conv3x3_shift_model() -> ModelProto {
    let mut weights = vec![0.0; 81];
    for channel in 0..3 {
        weights[((channel * 3 + channel) * 3 + 1) * 3] = 1.0;
    }
    graph(
        "conv3x3_shift",
        node(
            "Conv",
            &["input", "weight"],
            &["output"],
            vec![ints_attribute("pads", &[1, 1, 1, 1])],
        ),
        vec![float_tensor("weight", vec![3, 3, 3, 3], weights)],
    )
}

fn conv3x3_depth_to_space_model() -> ModelProto {
    let mut weights = vec![0.0; 324];
    for output_channel in 0..12 {
        let input_channel = output_channel % 3;
        weights[((output_channel * 3 + input_channel) * 3 + 1) * 3] = 1.0;
    }
    graph_with_opset(
        "conv3x3_depth_to_space",
        vec![
            node(
                "Conv",
                &["input", "weight"],
                &["convolved"],
                vec![ints_attribute("pads", &[1, 1, 1, 1])],
            ),
            node(
                "DepthToSpace",
                &["convolved"],
                &["output"],
                vec![
                    int_attribute("blocksize", 2),
                    string_attribute("mode", "DCR"),
                ],
            ),
        ],
        vec![float_tensor("weight", vec![12, 3, 3, 3], weights)],
        11,
    )
}

pub(crate) fn write_pixel_shuffle_with_blocksize(
    path: &Path,
    blocksize: i64,
) -> std::io::Result<()> {
    std::fs::write(
        path,
        conv_pixel_shuffle_model_with_blocksize(blocksize).encode_to_vec(),
    )
}

pub(crate) fn write_pixel_shuffle_zero_blocksize(path: &Path) -> std::io::Result<()> {
    write_pixel_shuffle_with_blocksize(path, 0)
}

pub(crate) fn write_pixel_shuffle_invalid_depth(path: &Path) -> std::io::Result<()> {
    let model = graph(
        "pixel_shuffle_invalid_depth",
        pixel_shuffle_node("input", 2),
        vec![],
    );
    std::fs::write(path, model.encode_to_vec())
}

pub(crate) fn write_conv3x3_shift(path: &Path) -> std::io::Result<()> {
    std::fs::write(path, conv3x3_shift_model().encode_to_vec())
}

pub(crate) fn write_conv3x3_depth_to_space(path: &Path) -> std::io::Result<()> {
    std::fs::write(path, conv3x3_depth_to_space_model().encode_to_vec())
}

pub(crate) fn write_negative_pad(path: &Path) -> std::io::Result<()> {
    std::fs::write(path, negative_pad_model().encode_to_vec())
}

pub(crate) fn write_int32_pad(path: &Path) -> std::io::Result<()> {
    std::fs::write(path, int32_pad_model().encode_to_vec())
}

pub(crate) fn write_shared_pad(path: &Path) -> std::io::Result<()> {
    std::fs::write(path, shared_pad_model().encode_to_vec())
}

pub(crate) fn write_axes_pad(path: &Path) -> std::io::Result<()> {
    std::fs::write(path, axes_pad_model().encode_to_vec())
}

pub(crate) fn write_operator_fixtures(dir: &Path) -> std::io::Result<()> {
    for fixture in OPERATOR_FIXTURES {
        let model = match fixture.name {
            "conv" => conv_model(),
            "leaky_relu" => leaky_relu_model(),
            "add" => add_model(),
            "concat_conv" => concat_conv_model(),
            "transpose" => transpose_model(),
            "matmul" => matmul_model(),
            "softmax" => softmax_model(),
            "layer_norm" => layer_norm_model(),
            "reflect_pad" => reflect_pad_model(),
            "reflect_pad_raw" => reflect_pad_raw_model(),
            "constant_pad" => constant_pad_model(),
            "constant_pad_attribute" => constant_pad_attribute_model(),
            "edge_pad_attribute" => edge_pad_attribute_model(),
            "conv_pixel_shuffle" => conv_pixel_shuffle_model(),
            "conv_depth_to_space" => conv_depth_to_space_model(),
            "conv_depth_to_space_crd" => conv_depth_to_space_crd_model(),
            _ => {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidInput,
                    format!("unknown operator fixture {}", fixture.name),
                ));
            }
        };
        std::fs::write(dir.join(fixture.file_name), model.encode_to_vec())?;
    }
    Ok(())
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

/// Whether a test failed only because this computer has no graphics adapter for wgpu.
pub(crate) fn runtime_unavailable(error: &dyn std::error::Error) -> bool {
    let message = error.to_string();
    message.contains("wgpu runtime is unavailable")
        || message.contains("runtime is not registered")
        || message.contains("cannot find runtime wgpu")
}
