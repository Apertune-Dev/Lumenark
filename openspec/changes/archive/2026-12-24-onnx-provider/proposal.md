# Proposal: ONNX Provider (tract)

> **Superseded follow-up plan:** The CPU-first and PNG-only inference plan is
> replaced by `openspec/changes/ai-denoise-super-resolution/`, which requires
> GPU-first `tract-wgpu` and a linear/HDR color contract. The provider trait and
> configuration code remain as foundation; later honest-AI-settings work removed
> the historical app registration until real inference works.

## Why

The Denoise and SuperResolution capabilities need true AI inference. ONNX is
the standard format for pre-trained vision models (Real-ESRGAN, SCUNet, etc.).

`tract` is a pure Rust ONNX inference engine (MIT/Apache-2.0, by Sonos). It
was chosen over `ort` (ONNX Runtime bindings) because:
- **Pure Rust** — no C dependencies, no binary downloads, no external runtime
- **Stable** — 0.23.x is mature; `ort` 2.x is still a release candidate
- **License-compatible** — MIT/Apache-2.0
- Aligns with the project's pure-Rust-first policy

Users download ONNX models (e.g. Real-ESRGAN from HuggingFace) and configure
the model path in settings. Inference runs fully offline.

## What Changes

- **`OnnxProvider`** in `lumenark-services` — loads ONNX models via `tract`
- Supports `Denoise` and `SuperResolution` capabilities
- User configures model path per capability in settings
- Input: PNG image → decode → normalize → ONNX inference → denormalize → PNG
- `tract-onnx` added as workspace dependency

## Decisions

- Uses `tract-onnx` (pure Rust) instead of `ort` (C bindings)
- Provider lives in `lumenark-services` (needs `lumenark-image` for decode/encode)
- Model path is user-configured; no auto-download
- Input/output tensor format: NCHW f32, normalized to 0-1
- `is_remote()` returns `false` — fully local

## Not in this change

- Model zoo / auto-download — user manages model files
- GPU acceleration — tract supports it but CPU is the default
- Automatic input/output shape detection — model must match expected format
- Subject masking / sky masking — needs segmentation models (future)
