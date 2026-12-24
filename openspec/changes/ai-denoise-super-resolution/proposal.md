# Proposal: AI Denoise and Super-Resolution Inference Foundation

## Summary

Build the local inference foundation for **Denoise** and **SuperResolution**
before exposing either operation in the UI. Use user-selected ONNX models with
`tract` and `tract-wgpu`, and define a linear floating-point color contract that
preserves Lumenark's HDR and wide-gamut samples.

This change supersedes the CPU-first and PNG-only parts of the active
`onnx-provider` change. It does not bundle or automatically download models.

## Why

The existing `OnnxProvider` declares both capabilities but always returns
"not implemented" from `run()`. Its health check reports any existing file as
available, and the app does not register or expose the provider.

The old follow-up plan also has three conflicts:

- CPU-first inference does not satisfy the requirement to use GPU compute when
  available.
- A single model path cannot configure different denoise and super-resolution
  models independently.
- PNG/0–1 NCHW conversion can clip or quantize the linear, unbounded, wide-gamut
  samples required by ADR-018 and ADR-019.

Super-resolution also changes image dimensions. Current edit-graph layers cannot
represent that, so no Develop-layer or export UI is included in this foundation.

## Decisions

1. **Foundation first.** Prove configuration, inference, runtime health, and the
   color/tensor contract with generated models before exposing a photo operation.
2. **`tract` + `tract-wgpu`.** Use the pure-Rust ONNX stack and its wgpu backend,
   aligned with ADR-004 and Vulkan/Metal/DX12. The wgpu backend is alpha, so
   operator coverage must be proven with identity and ×2 models before reliance.
3. **GPU when available.** CPU tract is only a fallback when no compatible GPU is
   available. An unsupported model on an available GPU is an error, not a silent
   CPU fallback.
4. **Full linear/HDR contract.** Canonical provider-boundary samples are linear
   sRGB `f32`, including negative and greater-than-one values. Model-specific
   color/range transforms are explicit; unsupported values produce an error
   instead of silent clipping.
5. **Capability-scoped models.** Denoise and SuperResolution can use different
   model files and adapter metadata through the same provider.
6. **No weights distributed.** Tests generate tiny ONNX models locally. Real
   models remain user-selected local files and require commercial-output license
   review before any future bundling or model download. Explicit curated downloads
   are proposed separately in `ai-model-downloads`.

## Out of scope

- Denoise or super-resolution buttons, settings exposure, and other UI
- Develop layers, dimension-changing edit-graph changes, and export integration
- Batch processing, hosted providers, automatic model downloads, and an uncurated model zoo
- Real-model tiling validation and performance tuning
- Negative/cropping Pad, Pad axes inputs, and shared pads initializers
- Real direct PixelShuffle and DepthToSpace export validation
- Claiming that the alpha wgpu backend supports every ONNX operator
