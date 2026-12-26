# Design: Built-in Denoise Provider

## Parts

| Part | File |
|---|---|
| Provider implementation | `crates/lumenark-services/src/builtin_denoise.rs` |
| Register in app startup | `crates/lumenark-app/src/app.rs` |
| Add lumenark-ai dep | `crates/lumenark-services/Cargo.toml` |

## Provider Implementation

```rust
pub struct BuiltinDenoiseProvider;

#[async_trait]
impl AiProvider for BuiltinDenoiseProvider {
    fn id(&self) -> &str { "builtin-denoise" }
    fn display_name(&self) -> &str { "Built-in Denoise" }
    fn capabilities(&self) -> &[AiCapability] { &[AiCapability::Denoise] }
    fn is_remote(&self) -> bool { false }
    // ...
}
```

### Request/Response Flow

1. `AiRequest.image.png_bytes` contains a PNG-encoded image
2. Decode PNG → `LinearImage` (via `lumenark_image::decode_image` or similar)
3. Parse `AiRequest.parameters` for `luminance`, `color`, `detail` (0-100)
4. Build `NoiseReduction` settings from parameters
5. Apply `Denoise` filter via `cpu::filter::apply`
6. Encode `LinearImage` → PNG bytes
7. Return `AiResult::Image(png_bytes)`

### Parameters

```json
{
  "luminance": 50,
  "color": 30,
  "detail": 50
}
```

Defaults match the Detail tab defaults. All values 0-100.

### Cancellation

The existing filter is synchronous and fast (multi-scale, not iterative).
Cancellation is checked before starting; the filter itself runs to completion.
For very large images, this could be improved with chunked processing.
