# Design: Soft Proofing and Table-Based ICC Profiles

## Parts

| Part | File |
|---|---|
| Proof transform (linear → printer → linear) | `profile.rs` |
| Gamut detection | `profile.rs` |
| Table-based screen profile sampling | `profile.rs`, `display.rs` |
| Soft proof state and UI | `lumenark-app/src/settings.rs`, `lumenark-app/src/app.rs` |
| Renderer integration | `renderer.rs` |

## Soft Proof Transform

The proof simulates: "what would this linear-light image look like after being
printed through this ICC profile and viewed on my screen?"

```
LinearImage (linear light, sRGB primaries, unbounded)
  → encode to printer profile numbers (moxcms transform, chosen intent)
  → decode from printer profile numbers back to linear light (moxcms transform)
  → LinearImage (simulated print, still in linear light)
  → Display.convert() → screen pixels (existing path, unchanged)
```

The round-trip through the printer profile is what simulates the print.
Colors the printer cannot reproduce are clipped or compressed depending on
the rendering intent.

### Implementation: `ProofTransform`

A new struct in `profile.rs` that wraps two `moxcms` transforms:

```rust
pub struct ProofTransform {
    to_printer: moxcms::Transform<f32, ...>,    // linear sRGB → printer numbers
    from_printer: moxcms::Transform<f32, ...>,  // printer numbers → linear sRGB
}
```

Built from a printer ICC file path and a `RenderingIntent`. Applied to a
`LinearImage` by converting through `to_rgba32f()` / `from_rgba32f()`.

### Gamut Warning

After encoding to printer numbers, any channel outside 0.0–1.0 is out of
gamut. When gamut warning is enabled, those pixels are highlighted (e.g.
blended toward a warning color) in the proof output.

`moxcms::Rgb::is_out_of_gamut()` provides the check.

## Table-Based Screen Profiles

`Profile::read()` currently rejects profiles without a matrix + curves.
The fix: when a profile has tables instead, sample a `moxcms` transform
(linear sRGB → profile) at the same `STEPS` intervals the `Display` lookup
table uses, and build a `Profile` whose curves reproduce the sampled
behavior. This is an approximation, but it lets the existing `Display` /
`Encoder` / GPU shader path work unchanged.

Alternatively, `Display` could hold a `moxcms` transform directly and use it
in `convert()` for CPU rendering, falling back to the sampled table for GPU.
The simpler approach (sampled approximation) is chosen for the first version.

## Rendering Intent

`moxcms::RenderingIntent` provides `Perceptual` and `RelativeColorimetric`,
which are the two the spec names. Exposed as a settings enum.

## UI

- Develop module toolbar or side panel: "Soft Proof" toggle button
- When enabled: profile picker (`.icc`/`.icm` file dialog), intent selector
  (Perceptual / Relative Colorimetric), gamut warning checkbox
- Settings persisted in `Settings` struct (proof profile path, intent, enabled)
