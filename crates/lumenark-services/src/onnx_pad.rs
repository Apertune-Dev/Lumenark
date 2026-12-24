//! ONNX Pad support through tract's public typed padding operation.
//!
//! Both opset-11 attribute pads and opset-13 initializer pads are accepted.
//! Opset-13 initializers are normalized in memory by `onnx_compat`; the user's
//! ONNX bytes are never rewritten or reserialized. Negative pads, axes inputs,
//! and shared pad initializers are rejected explicitly.

use std::sync::Arc;

use tract_onnx::model::{Onnx, ParsingContext};
use tract_onnx::pb::NodeProto;
use tract_onnx::tract_core::ops::array::{Pad, PadMode};
use tract_onnx::tract_hir::internal::*;

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
struct OnnxPad {
    pads: Vec<(usize, usize)>,
    mode: PadMode,
    constant_input: bool,
}

impl OnnxPad {
    fn compute_shape(&self, shape: &[TDim]) -> TVec<TDim> {
        shape
            .iter()
            .zip(&self.pads)
            .map(|(dimension, (before, after))| dimension.clone() + *before + *after)
            .collect()
    }
}

impl Expansion for OnnxPad {
    fn name(&self) -> StaticName {
        "Pad".into()
    }

    fn rules<'r, 'p: 'r, 's: 'r>(
        &'s self,
        solver: &mut Solver<'r>,
        inputs: &'p [TensorProxy],
        outputs: &'p [TensorProxy],
    ) -> InferenceResult {
        check_input_arity(inputs, if self.constant_input { 2 } else { 1 })?;
        check_output_arity(outputs, 1)?;
        solver.equals(&inputs[0].rank, self.pads.len() as i64)?;
        solver.equals(&outputs[0].rank, self.pads.len() as i64)?;
        solver.equals(&outputs[0].datum_type, &inputs[0].datum_type)?;
        solver.given(&inputs[0].shape, move |solver, shape| {
            let output_shape = self.compute_shape(&shape);
            solver.equals(&outputs[0].shape, ShapeFactoid::from(output_shape))
        })
    }

    fn wire(
        &self,
        prefix: &str,
        model: &mut TypedModel,
        inputs: &[OutletId],
    ) -> TractResult<TVec<OutletId>> {
        let Some((input, _)) = inputs.split_first() else {
            bail!("Pad requires an image input");
        };
        model.wire_node(
            prefix,
            Pad::new(self.pads.clone(), self.mode.clone()),
            std::slice::from_ref(input),
        )
    }
}

fn load_initializer(context: &ParsingContext, name: &str) -> TractResult<Tensor> {
    let Some(graph) = context.model.graph.as_ref() else {
        bail!("Pad model has no graph");
    };
    let Some(proto) = graph.initializer.iter().find(|tensor| tensor.name == name) else {
        bail!("Pad initializer '{name}' was not found");
    };
    context.load_tensor(proto)
}

fn pad_values(context: &ParsingContext, node: &NodeProto) -> TractResult<Vec<i64>> {
    if let Some(attribute) = node
        .attribute
        .iter()
        .find(|attribute| attribute.name == "pads")
    {
        if attribute.ints.is_empty() {
            bail!("Pad pads attribute must not be empty");
        }
        return Ok(attribute.ints.clone());
    }
    let Some(name) = node.input.get(1).filter(|name| !name.is_empty()) else {
        bail!("Pad requires a pads attribute or initializer input");
    };
    let tensor = load_initializer(context, name)?;
    let value = tensor.into_tvalue();
    let view = value.to_plain_array_view::<i64>()?;
    Ok(view.iter().copied().collect())
}

fn pad_pairs(values: &[i64]) -> TractResult<Vec<(usize, usize)>> {
    if !values.len().is_multiple_of(2) {
        bail!("Pad requires two values per axis");
    }
    let rank = values.len() / 2;
    let mut pads = Vec::with_capacity(rank);
    for axis in 0..rank {
        let Ok(before) = usize::try_from(values[axis]) else {
            bail!("Pad values must be non-negative and fit the platform usize");
        };
        let Ok(after) = usize::try_from(values[axis + rank]) else {
            bail!("Pad values must be non-negative and fit the platform usize");
        };
        pads.push((before, after));
    }
    Ok(pads)
}

fn pad_mode(context: &ParsingContext, node: &NodeProto) -> TractResult<(PadMode, bool)> {
    let mode = node.get_attr_opt("mode")?.unwrap_or("constant");
    let constant_name = node.input.get(2).filter(|name| !name.is_empty());
    let constant_input = constant_name.is_some();
    let attribute_value = node.get_attr_opt::<f32>("value")?;
    if constant_input && mode != "constant" {
        bail!("Pad mode '{mode}' does not accept a constant value input");
    }
    if constant_input && attribute_value.is_some() {
        bail!("Pad constant value cannot be both an input and an attribute");
    }
    match mode {
        "reflect" => Ok((PadMode::Reflect, false)),
        "edge" => Ok((PadMode::Edge, false)),
        "constant" => {
            let value = if let Some(name) = constant_name {
                load_initializer(context, name)?
            } else if let Some(value) = attribute_value {
                Tensor::from_shape(&[], &[value])?
            } else {
                Tensor::zero_scalar::<f32>()?
            };
            Ok((PadMode::Constant(Arc::new(value)), constant_input))
        }
        _ => bail!("unsupported Pad mode '{mode}'"),
    }
}

fn parse_pad(
    context: &ParsingContext,
    node: &NodeProto,
) -> TractResult<(Box<dyn InferenceOp>, Vec<String>)> {
    if node.input.get(3).is_some_and(|name| !name.is_empty()) {
        bail!("Pad axes input is not supported");
    }
    let values = pad_values(context, node)?;
    let pads = pad_pairs(&values)?;
    let (mode, constant_input) = pad_mode(context, node)?;
    Ok((
        expand(OnnxPad {
            pads,
            mode,
            constant_input,
        }),
        vec![],
    ))
}

pub(crate) fn register(framework: &mut Onnx) {
    framework.op_register.insert("Pad", parse_pad);
}
