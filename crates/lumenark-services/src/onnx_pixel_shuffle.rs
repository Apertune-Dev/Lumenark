//! ONNX PixelShuffle support through its DepthToSpace-CRD-equivalent axes.
//!
//! This uses tract's public parser and expansion APIs. The user's ONNX bytes
//! are never rewritten or reserialized.

use tract_onnx::model::{Onnx, ParsingContext};
use tract_onnx::pb::NodeProto;
use tract_onnx::tract_hir::internal::*;

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
struct PixelShuffle {
    blocksize: usize,
    blockarea: usize,
}

impl PixelShuffle {
    fn compute_shape(&self, shape: &[TDim]) -> TVec<TDim> {
        let blockarea = self.blockarea;
        tvec!(
            shape[0].clone(),
            shape[1].clone() / blockarea,
            shape[2].clone() * self.blocksize,
            shape[3].clone() * self.blocksize,
        )
    }

    fn axis_ops(&self, shape: &[TDim]) -> TVec<AxisOp> {
        let blockarea = self.blockarea;
        let input_shape = tvec!(shape[1].clone());
        // CRD order: output channels, then block row, then block column.
        let input_axes = tvec!(
            shape[1].clone() / blockarea,
            self.blocksize.into(),
            self.blocksize.into(),
        );
        let output_shape = tvec!(
            shape[2].clone(),
            self.blocksize.into(),
            shape[3].clone(),
            self.blocksize.into(),
        );
        let output_axes = tvec!(
            shape[2].clone() * self.blocksize,
            shape[3].clone() * self.blocksize,
        );
        tvec!(
            AxisOp::Reshape(1, input_shape, input_axes),
            AxisOp::Move(3, 5),
            AxisOp::Move(2, 3),
            AxisOp::Reshape(2, output_shape, output_axes),
        )
    }
}

impl Expansion for PixelShuffle {
    fn name(&self) -> StaticName {
        "PixelShuffle".into()
    }

    fn rules<'r, 'p: 'r, 's: 'r>(
        &'s self,
        solver: &mut Solver<'r>,
        inputs: &'p [TensorProxy],
        outputs: &'p [TensorProxy],
    ) -> InferenceResult {
        check_input_arity(inputs, 1)?;
        check_output_arity(outputs, 1)?;
        solver.equals(&inputs[0].rank, 4)?;
        solver.equals(&outputs[0].rank, 4)?;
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
        let input_shape = model.outlet_fact(inputs[0])?.shape.to_tvec();
        let input_channels = input_shape[1].to_usize()?;
        let blockarea = self.blockarea;
        if input_channels % blockarea != 0 {
            bail!("PixelShuffle input channels must be divisible by blocksize squared");
        }
        let mut wire = tvec!(inputs[0]);
        for (index, op) in self.axis_ops(&input_shape).into_iter().enumerate() {
            wire = model.wire_node(format!("{prefix}.{index}"), op, &wire)?;
        }
        Ok(wire)
    }
}

fn parse_pixel_shuffle(
    _context: &ParsingContext,
    node: &NodeProto,
) -> TractResult<(Box<dyn InferenceOp>, Vec<String>)> {
    let blocksize: usize = node.get_attr("blocksize")?;
    if blocksize == 0 {
        bail!("PixelShuffle blocksize must be non-zero");
    }
    let Some(blockarea) = blocksize.checked_mul(blocksize) else {
        bail!("PixelShuffle blocksize is too large");
    };
    Ok((
        expand(PixelShuffle {
            blocksize,
            blockarea,
        }),
        vec![],
    ))
}

pub(crate) fn framework() -> Onnx {
    let mut framework = tract_onnx::onnx();
    framework
        .op_register
        .insert("PixelShuffle", parse_pixel_shuffle);
    framework
}

#[cfg(test)]
#[path = "onnx_pixel_shuffle_tests.rs"]
mod tests;
