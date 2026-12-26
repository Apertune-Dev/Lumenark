# Proposal: Soft Proofing and Table-Based ICC Profiles

## Why

Soft proofing lets a photographer see how a photo will look when printed,
before sending it to a print lab. Without it, out-of-gamut colors and
unexpected shifts are only discovered after the print arrives. The spec
(`openspec/specs/develop/spec.md`) has required soft proofing since the
beginning, but it was explicitly deferred from the color-management change.

Additionally, ICC profiles that use lookup tables (LUT) instead of a simple
matrix + curves — common for printer profiles and some calibrated displays —
are currently rejected when set as a screen profile. File opening already
handles them via `moxcms` transforms, but the screen profile path does not.

## What Changes

- **Soft proofing**: A toggle in the Develop module that simulates printing
  through a chosen ICC profile. The preview shows the simulated print output.
- **Rendering intent**: Choice of perceptual or relative colorimetric intent
  for the proof transform.
- **Gamut warning**: Optional highlighting of colors that the printer profile
  cannot reproduce.
- **Table-based screen profiles**: Screen ICC profiles with LUTs are accepted,
  sampled into the existing display lookup table via `moxcms` transforms.

## Decisions

- Soft proof transform runs on the CPU between render and display conversion.
  No GPU shader changes needed for the first version.
- Table-based screen profiles are sampled into the existing `Display` lookup
  table, so the GPU display shader works unchanged.
- `moxcms` (already a dependency, ADR-019) provides all transforms.

## Not in this change

- GPU-accelerated soft proof transform (CPU is fast enough for preview sizes)
- Soft proofing in the Library loupe/compare views (Develop only)
- Absolute colorimetric or saturation rendering intents (spec names perceptual
  and relative colorimetric)
- Printer profile discovery (user picks the .icc file manually)
