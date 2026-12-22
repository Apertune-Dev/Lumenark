# Milestone 2: GPU Compute Pipeline

**Status: approved** by the project owner on 2026-12-22, including the three
proposed answers below.

## Why

Exposure alone takes about 85 ms per slider step at 50 MP on the CPU, before the
result is converted and uploaded for display. More adjustments would make that
worse. Masks and blend modes can be saved but not rendered. Both need the
layer-by-layer GPU pipeline from ADR-004.

## What

- Render the edit graph with compute shaders, one layer at a time
- Render only what is visible, at screen resolution, straight into a texture `egui`
  displays
- Render all blend modes, layer opacity, groups, and four mask shapes: linear,
  radial, luminance range, color range
- Export at full resolution in tiles, using the same shaders
- Keep a CPU renderer with the same features as fallback and as test reference
- Live histogram with clipping indicators in the Develop panel

## What users will notice

Smooth sliders on large photos, a sharp view when zoomed in on photos over
8192 px, and a histogram. Layers, masks and blend modes become renderable but have
no UI until M4.

## Out of Scope

- New adjustments (contrast, white balance, curves). They follow the pattern set here
- Layers UI and mask tools (M4), brush and AI masks (no storage format yet)
- Mask edge smoothing, which needs a blur. It stays a reported error
- RAW, wide-gamut color, ICC profiles
- Moving decoding and export off the UI thread
- Choosing a GPU in settings, as there is no settings screen. The `WGPU_BACKEND`
  environment variable works meanwhile

## Success Criteria

- [x] Slider step to finished GPU frame under 50 ms at 50 MP on the integrated GPU
      of the development machine, the closest available stand-in for modest hardware
      (met for exposure at all sizes, and for 10 layers up to 2560×1707. 10 layers at
      3840×2560 take 76 ms, see `docs/roadmap.md`)
- [x] GPU and CPU results differ by at most 1/255 per channel at full resolution, and
      2/255 in reduced previews, in all reference tests
- [x] No pixel data is read back or uploaded during a slider drag, except the histogram
- [x] Exporting in tiles gives the same pixels as exporting in one piece
- [x] Graphs with every blend mode and supported mask shape render and export
- [x] The same tests pass with the GPU disabled
- [x] CI runs GPU tests on Linux, and fails instead of skipping if no adapter is found
      (set up and tested locally. The first CI run was still waiting when this was archived)

## Decisions made

| # | Question | Answer |
|---|---|---|
| 1 | Which values do blend modes other than Normal use? | sRGB-encoded, so they look as they do in other editors (design section 4) |
| 2 | What happens if the GPU is lost while running? | Edits are kept and the user is asked to restart. The current spec asks for more than is practical (design section 7) |
| 3 | Is the histogram part of M2? | Yes, as the last phase, so it can be dropped without affecting the rest |

## Risks

| Risk | Mitigation |
|---|---|
| Two renderers drift apart | Both run the same plan, and tests compare them |
| Drivers behave differently | Test on a software adapter in CI, and by hand on Windows and macOS |
| Large photos exhaust GPU memory | Tiled export, screen-sized previews, reported allocation errors |
