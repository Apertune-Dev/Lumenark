# Design: ONNX Provider (tract)

## Parts

| Part | File |
|---|---|
| Provider implementation | `crates/lumenark-services/src/onnx_provider.rs` |
| Register in app startup | `crates/lumenark-app/src/app.rs` |
| Add tract-onnx dep | `Cargo.toml` (workspace), `crates/lumenark-services/Cargo.toml` |

## Provider Implementation

```rust
pub struct OnnxProvider {
    model_path: Option<PathBuf>,
    // Cached model session, loaded lazily on first use.
    session: Mutex<Option<TractSession>>,
}
```

### Supported Capabilities

- `Denoise` — image-to-image ONNX models (e.g. SCUNet, Real-ESRGAN denoise variants)
- `SuperResolution` — upscaling ONNX models (e.g. Real-ESRGAN x4plus)

### Request/Response Flow

1. User configures model path in settings (per provider instance)
2. `AiRequest.image.png_bytes` contains a PNG image
3. Decode PNG → `DynamicImage` → f32 tensor (NCHW, 0-1 normalized)
4. Run ONNX inference via tract
5. Output tensor → denormalize → `DynamicImage` → PNG bytes
6. Return `AiResult::Image(png_bytes)`

### Configuration

```rust
ProviderConfig {
    model: Some("~/.local/share/lumenark/models/RealESRGAN_x4plus.onnx"),
    // extra parameters for model-specific settings
    extra: { "scale": 4, "input_name": "input", "output_name": "output" }
}
```

### Tensor Format

- Input: NCHW f32, batch=1, normalized to [0, 1]
- Output: NCHW f32, denormalized from [0, 1]
- Color images: 3 channels (RGB), alpha preserved separately

### Error Handling

- Model file not found → clear error with the configured path
- Model load failure → error with tract's diagnostic message
- Input shape mismatch → error explaining expected vs actual dimensions
- Inference failure → error with tract's diagnostic message
