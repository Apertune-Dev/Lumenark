# Design: Mass Export with Presets

## Architecture

```
┌─────────────────────────────────────────────────┐
│                   lumenark-app                  │
│  Library context menu → "Export…"               │
│  Mass export dialog (preset picker + folder)    │
│  Single export dialog (add WebP/DNG filters)    │
├─────────────────────────────────────────────────┤
│                lumenark-services                │
│  ExportPreset { name, format, quality, … }      │
│  builtin_presets() -> Vec<ExportPreset>         │
│  ExportJob (existing, extended with resize)     │
│  export_batch(jobs, renderer) -> Vec<Outcome>   │
├─────────────────────────────────────────────────┤
│                 lumenark-image                  │
│  encode_image() — add WebP encode path          │
│  resize_image() — Lanczos3 resize               │
│  copy_as_dng() — copy original RAW as .dng      │
├─────────────────────────────────────────────────┤
│                 lumenark-core                   │
│  ImageFormat::is_exportable() — add Webp, Dng   │
│  ResizeTarget enum (LongEdge, Width, Percent)   │
└─────────────────────────────────────────────────┘
```

## ExportPreset

```rust
pub struct ExportPreset {
    pub name: &'static str,
    pub description: &'static str,
    pub format: ImageFormat,
    pub jpeg_quality: u8,
    pub webp_quality: u8,       // 0 = lossless, 1-100 = lossy
    pub bit_depth: BitDepth,
    pub color_space: ColorSpace,
    pub resize: Option<ResizeTarget>,
}

pub enum ResizeTarget {
    LongEdge(u32),       // e.g. 2048px long edge
    Width(u32),          // exact width
    Percent(u8),         // e.g. 50%
}
```

### Built-in Presets

| Name | Format | Quality | Resize | Color Space | Use Case |
|------|--------|---------|--------|-------------|----------|
| Original | source format | — | none | source | Archival copy |
| Instagram | JPEG | 80 | 1080px long edge | sRGB | Social media |
| Web | JPEG | 85 | 2048px long edge | sRGB | Web galleries |
| Web (WebP) | WebP | 80 | 2048px long edge | sRGB | Modern web |
| Print | TIFF | — | none | Adobe RGB | Print labs |
| Print (JPEG) | JPEG | 95 | none | Adobe RGB | Home printing |
| Email | JPEG | 75 | 1024px long edge | sRGB | Sharing |

## WebP Encoding

The `image` crate (0.25.x) supports WebP encoding via the `webp` feature flag.
The encoder is `image::codecs::webp::WebPEncoder`. It supports:
- Lossless mode (quality = 100 or lossless flag)
- Lossy mode (quality 1-100)
- ICC profile embedding
- EXIF metadata

## DNG Export

DNG (Digital Negative) is a RAW container format. Encoding processed pixels
to a true DNG with sensor data is not feasible without the original RAW data.
The pragmatic approach:

1. If the source file is already DNG → copy it to the destination
2. If the source is another RAW format → copy it with a `.dng` extension
   (the file content is unchanged; this is an archival copy, not a conversion)
3. If the source is JPEG/PNG/TIFF → error (cannot create DNG from processed)

This matches the spec: "the original RAW format (copy)".

## Resize

Uses `image::imageops::resize` with `FilterType::Lanczos3`. Applied to the
`LinearImage` after rendering but before encoding. The resize happens in
linear light (before color space conversion) to avoid artifacts.

## Mass Export Flow

1. User selects photos in Library grid
2. Right-click → "Export…" → dialog opens
3. Dialog shows: preset picker, destination folder picker, overwrite policy
4. On confirm: create one `ExportJob` per photo, dispatch via `TaskManager`
5. Each job renders + resizes + encodes on a background thread
6. Status bar shows progress ("Exporting 3/10…")

## Files Changed

| File | Change |
|------|--------|
| `crates/lumenark-core/src/image_ref.rs` | Add Webp, Dng to `is_exportable()` |
| `crates/lumenark-core/src/lib.rs` | Add `ResizeTarget` enum |
| `Cargo.toml` | Add `"webp"` to image crate features |
| `crates/lumenark-image/src/encode.rs` | Add WebP encode path |
| `crates/lumenark-image/src/resize.rs` | New: resize function |
| `crates/lumenark-image/src/lib.rs` | Export resize module |
| `crates/lumenark-services/src/export_preset.rs` | New: presets |
| `crates/lumenark-services/src/export.rs` | Add resize to ExportJob, batch helper |
| `crates/lumenark-services/src/lib.rs` | Export export_preset module |
| `crates/lumenark-app/src/app.rs` | Add WebP/DNG to single export dialog |
| `crates/lumenark-app/src/library_view.rs` | Add `PhotoAction::Export`, mass export dialog |
| `docs/dependencies.md` | Update image crate features |
