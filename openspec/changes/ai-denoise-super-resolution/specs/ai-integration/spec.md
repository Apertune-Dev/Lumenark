# AI Integration Spec Changes

## MODIFIED Requirements

### Requirement: Local Provider Support

The system SHALL support fully local AI inference using `candle`, `ort`, and/or
`tract` with `tract-wgpu`. Local providers SHALL operate entirely offline with no
network communication.

Local inference SHALL use GPU compute when a compatible GPU is available, as
required by the GPU compute spec. CPU inference SHALL only be a fallback when no
compatible GPU is available. An unsupported model or operator on an available
GPU SHALL produce an error rather than a silent CPU fallback.

Local image-to-image inference SHALL use a provider boundary that preserves
canonical linear sRGB `f32` samples, including negative and greater-than-one
values. Model-specific color encoding, primaries, and range conversions SHALL
be explicit. Silent clamping or quantization SHALL NOT occur; values outside a
model's declared representation SHALL produce a clear error. Encoded PNG
payloads used by vision-language providers are not canonical linear tiles and
SHALL be converted explicitly before entering this pipeline.

#### Scenario: Local denoise
- **WHEN** a user runs AI denoise with a local ONNX provider configured
- **THEN** the inference SHALL run on the user's hardware
- **THEN** no network connection SHALL be made
- **THEN** the result SHALL be returned as a rendered image or adjustment layer

#### Scenario: GPU-backed tract inference
- **WHEN** local ONNX inference is requested and a compatible wgpu adapter exists
- **THEN** `tract-wgpu` SHALL execute the model on the GPU
- **THEN** unsupported operators SHALL be reported instead of silently running
  part or all of the model on the CPU

#### Scenario: Linear samples cross the provider boundary
- **WHEN** image samples pass between the render pipeline and a local model
- **THEN** canonical samples SHALL remain linear sRGB `f32` without clamping
- **THEN** model-specific color and range transforms SHALL be explicit
- **THEN** unsupported values SHALL produce an error instead of silent clipping

## ADDED Requirements

### Requirement: Capability-Scoped Local Models

The system SHALL allow Denoise and SuperResolution to use different
user-selected local ONNX model files and adapter metadata through the same
provider. A capability-specific model configuration SHALL take precedence over
a shared fallback. Denoise adapters SHALL declare output scale 1; SuperResolution
adapters SHALL declare an output scale from 2 through 8. A scale that does not
match the requested capability SHALL produce a configuration error.

A provider health check SHALL load every configured model, validate its
input/output signature and selected runtime, and execute a representative
inference with adapter-valid samples before reporting the provider as available.
Missing files, invalid ONNX, unsupported tensor layouts, uncovered GPU
operators, execution failures, and output-contract violations SHALL be reported
clearly.

#### Scenario: Different models per capability
- **WHEN** Denoise and SuperResolution have different local model paths configured
- **THEN** each capability SHALL use its own configured model
- **THEN** a capability without a specific model MAY use the shared fallback

#### Scenario: Invalid local model
- **WHEN** a configured model is missing, invalid, or incompatible with the selected runtime
- **THEN** the health check SHALL report unavailable with the reason
- **THEN** the provider SHALL NOT be presented as a working option

#### Scenario: Runtime inference failure
- **WHEN** a prepared model cannot execute representative inference or its output violates the adapter contract
- **THEN** the health check SHALL report unavailable with the reason
- **THEN** the provider SHALL NOT be presented as a working option

#### Scenario: Capability and output scale mismatch
- **WHEN** a model adapter declares a scale that does not match the requested capability
- **THEN** the health check or inference request SHALL report a configuration error
- **THEN** no image result SHALL be returned

### Requirement: PixelShuffle Compatibility

The system SHALL support ONNX PixelShuffle through public axis operations
equivalent to DepthToSpace CRD without modifying or reserializing the source
model bytes. Block size SHALL be non-zero and its square SHALL be representable,
input SHALL be rank 4, and input channels SHALL be divisible by the squared
block size. Invalid models SHALL produce a clear preparation error.

#### Scenario: Direct PixelShuffle inference
- **WHEN** a valid NCHW PixelShuffle model runs on CPU or a compatible wgpu adapter
- **THEN** its output SHALL match independent PixelShuffle and DepthToSpace CRD expected values

#### Scenario: Invalid PixelShuffle model
- **WHEN** block size is zero, its square overflows, or input channels are not divisible by the squared block size
- **THEN** model preparation SHALL fail with a clear error
- **THEN** no inference SHALL run

### Requirement: Pad Compatibility

The system SHALL support ONNX Pad through Lumenark's public typed-padding
expansion for opset-11 attribute pads and opset-13 initializer pads. Constant
mode (zero by default, an opset-11 `value` attribute, or an opset-13 scalar
initializer), reflection, and edge mode SHALL be supported. Opset-13 pad
initializers SHALL accept int64 values in `int64_data` or little-endian
`raw_data`.

Source ONNX bytes SHALL NOT be edited or reserialized. Opset-13 compatibility
normalization SHALL use tract's public in-memory `ModelProto` and SHALL convert
a uniquely used pads initializer to an attribute before removing it. Negative
or cropping pads, axes inputs, malformed pad counts, non-int64 or misaligned
initializers, and shared pads initializers SHALL produce clear preparation
errors.

#### Scenario: Reflection Pad inference
- **WHEN** a valid opset-13 reflection Pad model with `int64_data` or `raw_data` pads runs on CPU or a compatible wgpu adapter
- **THEN** its output SHALL match independently calculated reflected indices

#### Scenario: Constant and edge Pad inference
- **WHEN** valid opset-11 attribute or opset-13 initializer Pad models use constant or edge mode
- **THEN** their output SHALL match independently calculated constant borders, attribute values, and clamped edge indices

#### Scenario: Unsupported Pad form
- **WHEN** a Pad model has negative pads, an axes input, a malformed initializer, or a shared pads initializer
- **THEN** model preparation SHALL fail with a clear error
- **THEN** no inference SHALL run

### Requirement: Halo-Aware Tiled Inference

The system SHALL support optional tiled inference for dynamic-size models.
Adapters SHALL declare a non-zero core `tile_size` and sufficient `halo` in
input pixels. `halo` SHALL require `tile_size`, and fixed `input_dimensions`
SHALL NOT be combined with tiling. Tiling SHALL only be enabled when the model's
receptive field fits the declared halo; other models SHALL use whole-image
inference.

For each core tile, the system SHALL include halo clipped to the real image
boundaries, execute the model, crop the result using `expected_scale`, and
assemble canonical samples and alpha without clamping. Cancellation SHALL
discard partial output. Using multiple runtimes during one tiled operation
SHALL produce an error.

#### Scenario: Halo-aware denoise tiling
- **WHEN** a dynamic model with sufficient halo processes an image larger than its core tile size
- **THEN** internal tiles SHALL include the declared context
- **THEN** the assembled output SHALL match whole-image inference within numerical tolerance

#### Scenario: Super-resolution tiling
- **WHEN** a scaled model processes core tiles with halo
- **THEN** source crops and destination coordinates SHALL be multiplied by the declared scale
- **THEN** output dimensions, samples, and alpha SHALL match whole-image inference within numerical tolerance

#### Scenario: Invalid tiling configuration
- **WHEN** tile size is zero, halo has no tile size, or tiling is combined with fixed input dimensions
- **THEN** the adapter SHALL report a configuration error
- **THEN** no inference SHALL run

#### Scenario: Cancel tiled inference
- **WHEN** cancellation arrives before or between inference tiles
- **THEN** the operation SHALL stop
- **THEN** no partial image SHALL be returned

### Requirement: Prepared Model Cache

The system SHALL use a bounded least-recently-used cache for prepared local
inference pipelines. A cached pipeline SHALL be reused only when the capability,
model path and content hash, adapter metadata, input dimensions, resolved
runtime choice, and wgpu adapter identity all match. Runtime selection and
adapter identity SHALL be refreshed before every lookup. Reconfiguration SHALL
clear the cache. Health checks SHALL load current model bytes and SHALL NOT
report availability from cached pipelines alone.

#### Scenario: Repeated identical inference
- **WHEN** the same model content, capability, adapter, input shape, and runtime choice are requested again
- **THEN** the prepared pipeline SHALL be reused without parsing, optimizing, or recompiling the model

#### Scenario: Model or preparation input changes
- **WHEN** model content, capability, adapter metadata, input dimensions, or runtime choice changes
- **THEN** a stale prepared pipeline SHALL NOT be used

#### Scenario: Cached model becomes invalid
- **WHEN** a model file becomes invalid after its pipeline was cached
- **THEN** the health check SHALL report unavailable from the current file
