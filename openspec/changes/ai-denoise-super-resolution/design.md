# Design: AI Denoise and Super-Resolution Inference Foundation

## 1. Scope and specification relationships

This change implements the inference foundation only. It supersedes the
CPU-first and PNG-only follow-up plan in `openspec/changes/archive/2026-12-24-onnx-provider/`;
the existing provider trait, capability enum, and configuration tests remain
valid.

It does not change the requirement that user-facing AI image operations become
non-destructive layers. That integration needs a separate design, especially for
dimension-changing super-resolution. No provider is exposed as working in the
app until its model and runtime health checks pass.

## 2. Capability-scoped configuration

`OnnxProvider` keeps the single provider ID `onnx-local`, but selects model
configuration by `AiCapability`:

- `ProviderConfig::model` is an optional shared fallback.
- `ProviderConfig::extra["denoise_model"]` configures Denoise.
- `ProviderConfig::extra["super_resolution_model"]` configures SuperResolution.
- Capability-specific adapter metadata describes tensor layout, channel order,
  color encoding/primaries, declared sample range, and expected output scale.

A capability-specific path takes precedence over the shared fallback. Health
checks cover every configured model, load each model, validate its input and
output signature and selected runtime, and execute a representative inference.
The input is the midpoint of the declared model range, converted back to
canonical linear sRGB and then through the normal adapter path. Missing files,
invalid ONNX, unsupported layouts, uncovered GPU operators, execution failures,
and output-range violations report unavailable with a useful message.

## 3. Canonical linear image contract

The existing PNG `ImagePayload` remains for providers such as Ollama. Image
inference introduces a separate provider-neutral tile contract rather than
extending PNG with implicit color assumptions.

Canonical tile properties:

- linear light with **sRGB primaries**, matching ADR-019;
- `f32` samples at the provider boundary, converted without clamping from the
  renderer's linear representation;
- negative and greater-than-one color values preserved;
- alpha represented separately as coverage in 0–1;
- explicit width, height, and channel order;
- optional core tile size and halo metadata for local models that can be tiled;
- explicit model input/output color encoding, primaries, and declared range.

Typical ONNX image models expect encoded sRGB RGB in NCHW `f32` layout. The
adapter converts canonical linear sRGB to the declared model representation and
back. Conversion functions reuse the project's color matrices and transfer
functions rather than introducing a second color science implementation.

A model declares its accepted range and gamut. If a tile cannot be represented
without clipping or quantization, the provider returns a clear error. Silent
clamping is forbidden. Gamut mapping and exposure normalization require explicit
model metadata and separate validation before they can be enabled.

## 4. Runtime selection

The runtime spike uses `tract-onnx` and `tract-wgpu` 0.23.12:

1. Load the user-selected ONNX file and concretize the input signature for the
   supplied tile.
2. Detect a usable wgpu adapter through the registered runtime's `check()`.
3. When available, select the `wgpu` runtime. Its preparation applies
   `WgpuTransform` and requires full operator coverage. Unsupported operators
   return an error; they do not silently split the model between GPU and CPU.
4. When no compatible adapter exists, select the default CPU tract runtime as
   the approved fallback.
5. Validate output rank, channels, dimensions, and declared scale. Denoise
   adapters must declare scale 1; super-resolution adapters must declare scale
   2–8. A capability/scale mismatch is a configuration error.

The alpha backend is an evaluation candidate, not a compatibility promise.
Identity and fixed-×2 generated ONNX models are the first coverage gate.
Generated representative fixtures provide the second gate; no real weights are
downloaded.

Lumenark registers public parser expansions for direct PixelShuffle and Pad.
PixelShuffle uses the CRD-equivalent axis order, checked block-area arithmetic,
and channel divisibility validation. Pad supports opset-11 attributes and
opset-13 initializers in constant, reflection, and edge modes. Uniquely used
opset-13 int64 pads initializers (`int64_data` or little-endian `raw_data`) are
converted to attributes in tract's public in-memory `ModelProto`; source bytes
are never edited or reserialized. Constant inputs are consumed explicitly by
the expansion. Negative/cropping pads, axes inputs, malformed initializers,
and shared pads initializers are rejected before inference.

| Generated fixture | CPU tract | wgpu on RTX 5070 | Result |
|---|---|---|---|
| Conv, LeakyReLU, Add, Concat+Conv, Transpose, MatMul, Softmax, LayerNormalization | Pass | Pass | Eight exact-output matches |
| Conv+DepthToSpace, DCR, opset 11 | Pass | Pass | Exact-output DCR ordering |
| Conv+DepthToSpace, CRD, opset 11 | Pass | Pass | Exact-output PixelShuffle-equivalent ordering |
| Conv+PixelShuffle | Pass | Pass | Lumenark public CRD axis expansion |
| Pad: reflection (opset 13 `int64_data` and `raw_data`), constant (opset 13 initializer and opset 11 attribute), edge (opset 11) | Pass | Pass | Five exact-output matches |

**Decision:** all 16 generated fixtures now have exact-output coverage on CPU
and wgpu: direct PixelShuffle, both DepthToSpace modes, and five Pad forms.
Unsupported Pad forms fail explicitly rather than disappearing from the
coverage report. The runtime is still an experimental foundation whose real
models must pass executable health checks; do not expose it as a general
working option in the UI. These fixtures do not replace validation with real models.

### Real-model check — ONNX Model Zoo ×3 (2026-12-24)

The authorized 240,078-byte `onnxmodelzoo/super-resolution-10.onnx` artifact
(SHA-256 `85f36ff8…35e`) has Apache-2.0 model-card and repository evidence. Its
actual signature is `[batch, 1, 224, 224] → [batch, 1, 672, 672]`: only batch
is dynamic, despite the card's general dynamic-input wording. The graph contains
four Conv layers, three ReLUs, and Constant/Reshape/Transpose/Reshape rearrangement;
it has no direct PixelShuffle or DepthToSpace node.

CPU and RTX 5070 wgpu executed all 451,584 outputs with maximum difference `0`.
An independent direct calculation from the raw convolution weights checked 27
sub-pixel outputs with maximum absolute difference `2.98e-7`. Output values range
from `-0.37884733` to `1.4532462`, confirming that execution does not silently
clamp canonical samples.

**Decision:** the runtime executes this real graph correctly, but the model is
not production-ready. One-channel YCbCr/chroma resizing and fixed-224 spatial
tiling need approved spec changes. Its decomposed rearrangement leaves real
direct PixelShuffle/DepthToSpace validation deferred. No weights are bundled.

## 5. Execution and cancellation

Model loading and inference run outside the async UI worker. Cancellation is
checked before loading, before inference, and before returning output. Initial
coverage does not claim interruption of an already-dispatched GPU kernel.

### Tiled execution

Adapters for local dynamic-size models may declare a core `tile_size` and a
`halo` in input pixels. Zero tile sizes, halo without a tile size, and tiling
combined with fixed input dimensions are configuration errors. Tiling is only
valid when the model's receptive field fits the declared halo; global models
must use whole-image inference.

When either image dimension exceeds the core tile size, the provider partitions
the input into core tiles. Each inference tile extends the core by the halo,
clipped only at the real image boundaries. The result is cropped at
`(core origin - extended origin) * expected_scale` and copied to
`core origin * expected_scale` in the output canvas. Samples and separate alpha
are assembled without clamping. Edge tiles and odd core sizes are covered by
whole-versus-tiled tests at scales 1 and 2.

The existing model-side limit applies to each extended inference tile, not to
the assembled canvas. Cancellation before or between tiles discards the partial
canvas. A runtime change during one operation is an error rather than being
hidden in the response metadata.

Models are loaded lazily. A four-entry least-recently-used cache reuses prepared
CPU/GPU pipelines. Keys include capability, model path, BLAKE3 content hash,
full adapter metadata, input dimensions, resolved runtime choice, and wgpu
adapter identity. Runtime selection and adapter identity are refreshed before
every lookup, so availability changes do not reuse an inappropriate pipeline.
The provider reads and hashes the exact bytes used for preparation, avoiding a
file-change race between cache lookup and model loading. Reconfiguration clears
the cache.
Preparation is serialized by a mutex; inference runs after the lock is released.
Health checks bypass the cache, load the current files, and execute them.
Real-model tiling validation and performance tuning remain follow-up work.

## 6. Test strategy

- Generate small ONNX identity, fixed-×2, and representative operator models in
  tests; download no weights.
- Verify real ONNX loading and inference, not only configuration structs.
- Keep direct PixelShuffle, CRD, and every supported Pad form checked against
  independent expected values. Test negative pads, axes inputs, and shared
  initializer rejection explicitly; never hide a failure behind a fallback or
  a passing configuration-only test.
- Exercise CPU fallback deterministically and detect/report actual wgpu execution
  separately on GPU-equipped machines.
- Test invalid ONNX, missing images, unsupported capabilities, output-shape
  mismatches, and pre-cancelled requests.
- Test executable health checks with encoded/Rec.2020 midpoint samples and
  runtime output-range failures.
- Compare whole and tiled inference at scales 1 and 2, including odd edges,
  alpha, and a missing-halo case that must produce a different result.
- Test linear samples below zero and above one, alpha, explicit color transforms,
  and rejection of values outside a model's declared range.
- Keep the app registry and `FEATURES` unchanged until an end-to-end operation is
  implemented and validated.

## 7. License review

`tract-onnx` and `tract-wgpu` are MIT OR Apache-2.0. Record their authoritative
sources, software distribution terms, and lack of restrictions on commercial
user output in `docs/dependencies.md` when added.

No model weights are included. Any future bundled or downloaded model requires
a separate commercial-output review under the platform policy. Explicit curated
user-initiated downloads are specified separately in `ai-model-downloads`.
