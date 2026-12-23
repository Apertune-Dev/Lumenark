# Design: Text Watermark on Export

## Decisions

### Font: bundled Roboto Regular

- **What:** `assets/fonts/Roboto-Regular.ttf` (Apache-2.0, (c) Google),
  embedded with `include_bytes!` in `lumenark-image`.
- **Why:** identical rendering on Linux/macOS/Windows and in CI; no runtime
  font discovery; no missing-font failures. Roboto is Apache-2.0, matching
  the project license. ~515 KB is negligible next to RAW files.
- **Alternatives considered:** system fonts via `fontdb` (rendering differs
  per platform, CI images may have no fonts); variable-font Roboto from
  google/fonts (OFL, adds variable-instance complexity).

### Rasterization: ab_glyph

- `ab_glyph` 0.2 (Apache-2.0, pure Rust) scales and rasterizes glyphs into
  an alpha (coverage) mask. No GPU needed; watermarks are applied once on
  export on the CPU, after resize and output sharpening, before encoding.

### Configuration: WatermarkConfig in lumenark-core

```rust
pub struct WatermarkConfig {
    pub text: String,
    pub position: WatermarkPosition,  // 9-grid enum
    pub scale: f32,                   // text height as fraction of image width, e.g. 0.03
    pub opacity: f32,                 // 0.0..=1.0
    pub color: WatermarkColor,        // White | Black
}
```

Serializes to JSON (serde). Stored in the existing `project_settings.watermark`
TEXT column. Empty/missing = no watermark.

### Rendering pipeline position

`ExportJob::run`: render_full -> resize -> output sharpening -> **watermark**
-> encode. The watermark is applied in linear light on the `LinearImage`
(`[f16; 4]` pixels), so it survives color-space conversion on encode.

Alpha blend per covered pixel: `out = src * (1 - a) + color * a` where
`a = coverage * opacity`. White watermark color is `[1,1,1]` in linear light;
black is `[0,0,0]`.

### Application context

The app resolves the current project (via `current_project_settings()`,
from Projects Phase 3) and parses its watermark JSON into a
`WatermarkConfig`, passed into `ExportJob` / `export_photos`. Exports
outside a project context have no watermark (global watermark is deferred).

## Crate placement

- `WatermarkConfig`, `WatermarkPosition`, `WatermarkColor`: `lumenark-core`
  (domain types without I/O)
- Rasterization + blending: `lumenark-image` (`watermark.rs`)
- Export plumbing: `lumenark-services` (`export.rs`)
- UI + project-context resolution: `lumenark-app`
