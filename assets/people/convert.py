#!/usr/bin/env python3
"""Convert the TensorFlow Lite models that find people to ONNX, which `tract` can read.

    pip install numpy onnx tflite
    python3 assets/people/convert.py model.tflite model.onnx

Weights are stored with half precision. That is how most of them are published, and the
results are the same to about one part in a thousand.
"""

import sys

import numpy as np
import onnx
import tflite
from onnx import TensorProto, helper, numpy_helper

OPERATORS = {v: k for k, v in vars(tflite.BuiltinOperator).items() if isinstance(v, int)}
TYPES = {
    tflite.TensorType.FLOAT32: np.float32,
    tflite.TensorType.FLOAT16: np.float16,
    tflite.TensorType.INT32: np.int32,
}
ACTIVATIONS = {0: None, 1: "Relu"}
SAME = 0
TO_CHANNELS_FIRST = [0, 3, 1, 2]
TO_CHANNELS_LAST = [0, 2, 3, 1]


class Converter:
    def __init__(self, path):
        with open(path, "rb") as file:
            self.model = tflite.Model.GetRootAsModel(file.read(), 0)
        self.graph = self.model.Subgraphs(0)
        self.nodes, self.initializers = [], []
        self.constants = {}
        self.names = {}
        self.count = 0
        for index in range(self.graph.TensorsLength()):
            tensor = self.graph.Tensors(index)
            data = self.model.Buffers(tensor.Buffer())
            if data.DataLength():
                values = np.frombuffer(data.DataAsNumpy().tobytes(), TYPES[tensor.Type()])
                self.constants[index] = values.reshape(self.shape(index))

    def shape(self, index):
        shape = self.graph.Tensors(index).ShapeAsNumpy()
        return [] if isinstance(shape, int) else [int(side) for side in shape]

    def new_name(self):
        self.count += 1
        return f"t{self.count}"

    def constant(self, values):
        """Add constant values. Weights get half precision."""
        name = self.new_name()
        if values.dtype in (np.float32, np.float16):
            half = values.astype(np.float16)
            assert np.isfinite(half).all()
            self.initializers.append(numpy_helper.from_array(half, name))
            return self.add("Cast", [name], to=TensorProto.FLOAT)
        self.initializers.append(numpy_helper.from_array(values.astype(np.int64), name))
        return name

    def add(self, kind, inputs, **attributes):
        name = self.new_name()
        self.nodes.append(helper.make_node(kind, inputs, [name], **attributes))
        return name

    def value(self, index):
        if index not in self.names:
            self.names[index] = self.constant(self.constants[index])
        return self.names[index]

    def channels_first(self, index):
        return self.add("Transpose", [self.value(index)], perm=TO_CHANNELS_FIRST)

    def pads(self, padding, size, kernel, strides):
        """What TensorFlow adds on each side."""
        if padding != SAME:
            return [0, 0, 0, 0]
        totals = [
            max((-(-side // stride) - 1) * stride + width - side, 0)
            for side, width, stride in zip(size, kernel, strides)
        ]
        return [total // 2 for total in totals] + [total - total // 2 for total in totals]

    def window(self, operator, options, kernel):
        """Convolutions and pooling move a window over the picture."""
        strides = [options.StrideH(), options.StrideW()]
        size = self.shape(operator.Inputs(0))[1:3]
        pads = self.pads(options.Padding(), size, kernel, strides)
        return {"kernel_shape": kernel, "strides": strides, "pads": pads}

    def finish(self, operator, result, options, is_channels_first=False):
        activation = options and ACTIVATIONS[options.FusedActivationFunction()]
        if activation:
            result = self.add(activation, [result])
        if is_channels_first:
            result = self.add("Transpose", [result], perm=TO_CHANNELS_LAST)
        self.names[operator.Outputs(0)] = result

    def convolution(self, operator, options, is_depthwise):
        weights = self.constants[operator.Inputs(1)]
        weights = weights.transpose([3, 0, 1, 2] if is_depthwise else [0, 3, 1, 2])
        window = self.window(operator, options, list(weights.shape[2:]))
        inputs = [self.channels_first(operator.Inputs(0)), self.constant(weights)]
        if operator.InputsLength() > 2:
            inputs.append(self.value(operator.Inputs(2)))
        groups = weights.shape[0] if is_depthwise else 1
        self.finish(operator, self.add("Conv", inputs, group=groups, **window), options, True)

    def transposed_convolution(self, operator, options):
        weights = self.constants[operator.Inputs(1)].transpose([3, 0, 1, 2])
        strides = [options.StrideH(), options.StrideW()]
        assert list(weights.shape[2:]) == strides
        inputs = [
            self.channels_first(operator.Inputs(2)),
            self.constant(weights),
            self.value(operator.Inputs(3)),
        ]
        result = self.add("ConvTranspose", inputs, strides=strides, kernel_shape=strides)
        self.finish(operator, result, options, True)

    def resize(self, operator, options, mode):
        assert options.HalfPixelCenters() and not options.AlignCorners()
        before, after = (self.shape(i) for i in (operator.Inputs(0), operator.Outputs(0)))
        scales = [1.0, 1.0] + [after[axis] / before[axis] for axis in (1, 2)]
        name = self.new_name()
        self.initializers.append(numpy_helper.from_array(np.array(scales, np.float32), name))
        # For whole factors, both ways of finding the nearest pixel are the same.
        how = (
            {"coordinate_transformation_mode": "half_pixel"}
            if mode == "linear"
            else {"coordinate_transformation_mode": "asymmetric", "nearest_mode": "floor"}
        )
        picture = self.channels_first(operator.Inputs(0))
        result = self.add("Resize", [picture, "", name], mode=mode, **how)
        self.finish(operator, result, None, True)

    def convert(self, operator):
        code = self.model.OperatorCodes(operator.OpcodeIndex())
        kind = OPERATORS[max(code.BuiltinCode(), code.DeprecatedBuiltinCode())]
        table = operator.BuiltinOptions()

        def options(of):
            found = of()
            found.Init(table.Bytes, table.Pos)
            return found

        first = operator.Inputs(0)
        if kind == "DEQUANTIZE":
            self.constants[operator.Outputs(0)] = self.constants[first]
        elif kind == "CONV_2D":
            self.convolution(operator, options(tflite.Conv2DOptions), False)
        elif kind == "DEPTHWISE_CONV_2D":
            self.convolution(operator, options(tflite.DepthwiseConv2DOptions), True)
        elif kind == "TRANSPOSE_CONV":
            self.transposed_convolution(operator, options(tflite.TransposeConvOptions))
        elif kind == "MAX_POOL_2D":
            pool = options(tflite.Pool2DOptions)
            window = self.window(operator, pool, [pool.FilterHeight(), pool.FilterWidth()])
            result = self.add("MaxPool", [self.channels_first(first)], **window)
            self.finish(operator, result, pool, True)
        elif kind == "RESIZE_BILINEAR":
            self.resize(operator, options(tflite.ResizeBilinearOptions), "linear")
        elif kind == "RESIZE_NEAREST_NEIGHBOR":
            self.resize(operator, options(tflite.ResizeNearestNeighborOptions), "nearest")
        elif kind in ("ADD", "MUL"):
            of = tflite.AddOptions if kind == "ADD" else tflite.MulOptions
            inputs = [self.value(first), self.value(operator.Inputs(1))]
            self.finish(operator, self.add(kind.title(), inputs), options(of))
        elif kind == "RELU":
            self.finish(operator, self.add("Relu", [self.value(first)]), None)
        elif kind == "LOGISTIC":
            self.finish(operator, self.add("Sigmoid", [self.value(first)]), None)
        elif kind == "PRELU":
            slopes = self.constants[operator.Inputs(1)].transpose([2, 0, 1])
            inputs = [self.channels_first(first), self.constant(slopes)]
            self.finish(operator, self.add("PRelu", inputs), None, True)
        elif kind == "PAD":
            pads = self.constants[operator.Inputs(1)].T.flatten()
            self.finish(operator, self.add("Pad", [self.value(first), self.constant(pads)]), None)
        elif kind == "SOFTMAX":
            self.finish(operator, self.add("Softmax", [self.value(first)], axis=-1), None)
        elif kind == "SUM":
            axes = self.constants[operator.Inputs(1)].reshape(-1)
            inputs = [self.value(first), self.constant(axes)]
            self.finish(operator, self.add("ReduceSum", inputs, keepdims=1), None)
        elif kind == "TRANSPOSE":
            order = [int(axis) for axis in self.constants[operator.Inputs(1)]]
            self.finish(operator, self.add("Transpose", [self.value(first)], perm=order), None)
        elif kind == "RESHAPE":
            shape = self.constant(np.array(self.shape(operator.Outputs(0)), np.int64))
            self.finish(operator, self.add("Reshape", [self.value(first), shape]), None)
        elif kind == "CONCATENATION":
            joined = options(tflite.ConcatenationOptions)
            inputs = [self.value(index) for index in operator.InputsAsNumpy()]
            result = self.add("Concat", inputs, axis=joined.Axis())
            self.finish(operator, result, joined)
        else:
            raise ValueError(f"unsupported operator {kind}")

    def run(self):
        [picture] = self.graph.InputsAsNumpy()
        self.names[picture] = "picture"
        for index in range(self.graph.OperatorsLength()):
            self.convert(self.graph.Operators(index))
        outputs = [int(index) for index in self.graph.OutputsAsNumpy()]
        describe = helper.make_tensor_value_info
        graph = helper.make_graph(
            self.nodes,
            "people",
            [describe("picture", TensorProto.FLOAT, self.shape(picture))],
            [describe(self.names[i], TensorProto.FLOAT, self.shape(i)) for i in outputs],
            self.initializers,
        )
        model = helper.make_model(graph, opset_imports=[helper.make_opsetid("", 13)])
        model.ir_version = 8
        onnx.checker.check_model(model, full_check=True)
        return model


if __name__ == "__main__":
    source, target = sys.argv[1:]
    onnx.save(Converter(source).run(), target)
