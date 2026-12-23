# Proposal: Built-in Denoise Provider

## Why

The AI integration foundation defines the provider trait, but the Denoise
capability has no provider. The app already has a custom multi-scale noise
reduction algorithm in `lumenark-image/src/detail.rs` (from the Detail tab).
Wrapping it as an `AiProvider` makes it available through the AI routing
system without adding new dependencies.

This is not an "AI" model — it is a classical algorithm. But it works
immediately, requires no model downloads, and gives users a local denoise
option while true AI denoisers (ONNX) are developed.

## What Changes

- **`BuiltinDenoiseProvider`** in `lumenark-services` — wraps the existing
  `Denoise` filter from `lumenark-image`
- Supports the `Denoise` capability only
- Parameters: luminance (0-100), color (0-100), detail (0-100) — same as the
  Detail tab sliders
- Decodes PNG input, applies the filter on `LinearImage`, encodes PNG output
- Registered at app startup
- `lumenark-ai` added as dependency of `lumenark-services`

## Decisions

- Provider lives in `lumenark-services` (not `lumenark-ai`) because it needs
  `lumenark-image` for decode/encode and the denoise filter
- Uses the same `NoiseReduction` settings as the Detail tab
- `is_remote()` returns `false` — fully local, no network

## Not in this change

- Sharpen capability (could be added similarly using the existing Sharpen filter)
- GPU acceleration (the existing filter is CPU-based)
