//! Lumenark's public-API ONNX compatibility registrations and normalization.
//!
//! Uniquely used opset-13 Pad initializers become in-memory pad attributes so
//! the custom parser can consume them. Source bytes are never edited or
//! reserialized; shared initializers and axes inputs are rejected explicitly.

use std::io::Read;

use tract_onnx::model::Onnx;
use tract_onnx::pb::{AttributeProto, ModelProto, TensorProto, attribute_proto};
use tract_onnx::tract_hir::internal::*;

pub(crate) const ONNX_INT64: i32 = 7;

pub(crate) fn framework() -> Onnx {
    let mut framework = tract_onnx::onnx();
    crate::ai::onnx::pixel_shuffle::register(&mut framework);
    crate::ai::onnx::pad::register(&mut framework);
    framework
}

pub(crate) fn model_for_read(reader: &mut dyn Read) -> TractResult<InferenceModel> {
    let framework = framework();
    let mut model = framework.proto_model_for_read(reader)?;
    normalize_pad_initializers(&mut model)?;
    framework.model_for_proto_model(&model)
}

fn initializer_values(proto: &TensorProto) -> TractResult<Vec<i64>> {
    if proto.data_type != ONNX_INT64 {
        bail!("Pad initializer must contain int64 values");
    }
    if !proto.int64_data.is_empty() {
        return Ok(proto.int64_data.clone());
    }
    if proto.raw_data.is_empty() {
        bail!("Pad initializer has no int64 values");
    }
    if !proto.raw_data.len().is_multiple_of(8) {
        bail!("Pad initializer raw data is not aligned to int64 values");
    }
    Ok(proto
        .raw_data
        .as_chunks::<8>()
        .0
        .iter()
        .map(|bytes| i64::from_le_bytes(*bytes))
        .collect())
}

fn normalize_pad_initializers(model: &mut ModelProto) -> TractResult<()> {
    let Some(graph) = model.graph.as_mut() else {
        return Ok(());
    };
    for node_index in 0..graph.node.len() {
        if graph.node[node_index].op_type != "Pad" {
            continue;
        }
        if graph.node[node_index]
            .input
            .get(3)
            .is_some_and(|name| !name.is_empty())
        {
            bail!("Pad axes input is not supported");
        }
        if graph.node[node_index].input.len() < 2 || graph.node[node_index].input[1].is_empty() {
            continue;
        }
        let pads_name = graph.node[node_index].input[1].clone();
        let Some(initializer_index) = graph
            .initializer
            .iter()
            .position(|tensor| tensor.name == pads_name)
        else {
            continue;
        };
        let values = initializer_values(&graph.initializer[initializer_index])?;
        let shared = graph.node.iter().enumerate().any(|(other_index, node)| {
            other_index != node_index && node.input.iter().any(|input| input == &pads_name)
        });
        if shared {
            bail!("shared Pad initializer '{pads_name}' is not supported");
        }

        graph.node[node_index].input[1].clear();
        if !graph.node[node_index]
            .attribute
            .iter()
            .any(|attribute| attribute.name == "pads")
        {
            graph.node[node_index].attribute.push(AttributeProto {
                name: "pads".into(),
                r#type: attribute_proto::AttributeType::Ints as i32,
                ints: values,
                ..Default::default()
            });
        }
        graph.initializer.remove(initializer_index);
    }
    Ok(())
}
