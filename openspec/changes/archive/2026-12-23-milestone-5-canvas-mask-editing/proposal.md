# Proposal: Milestone 5 — Canvas Mask Editing & Shortcuts

**Status: implemented, needs checking by hand (see [tasks](tasks.md))**

The delta specs for this milestone are part of
[fix-review-findings](../2026-12-22-fix-review-findings/), which repaired what did not work.

## Why

M4 delivered the layer stack UI and mask property panels, but masks can only
be adjusted via sliders and dropdowns — there is no direct manipulation on
the image itself. Users expect to drag gradient handles and paint brush
strokes directly on the canvas, as in Capture One, Lightroom, and Photoshop.

## What Changes

- **Gradient mask editing on canvas**: when a layer with a linear or radial
  gradient mask is selected, draggable handles appear on the image. Drag to
  reposition start/end points (linear) or center/radius/rotation (radial).
- **Brush mask painting on canvas**: when a brush mask component is selected,
  click-drag on the image paints strokes. `[`/`]` adjust brush size, `Alt`
  held erases. Brush cursor preview follows the pointer.
- **Keyboard shortcuts**: `Ctrl+G` group, `Ctrl+Shift+G` ungroup, `Delete`
  remove layer, `Ctrl+J` duplicate layer, `Ctrl+Shift+N` new exposure layer.
- **Canvas coordinate conversion**: screen↔normalized image coordinates
  exposed from `ImageCanvas` for overlay tools.

## Scope

| Feature | In M5? |
|---|---|
| Linear gradient drag handles on canvas | ✅ |
| Radial gradient drag handles on canvas | ✅ |
| Brush painting on canvas | ✅ |
| Brush size via `[` / `]` | ✅ |
| Alt-to-erase brush mode | ✅ |
| Brush cursor preview | ✅ |
| Keyboard shortcuts (group, delete, duplicate, new) | ✅ |
| Mask overlay visualization (hold `\`) | ❌ M6 (needs mask→texture rendering) |
| Drag-and-drop layer reordering | ❌ M6 |
| Multi-select layers | ❌ M6 |
| Luminance/color range mask pickers | ❌ M6 |
| Additional adjustment types (curves, etc.) | ❌ Future |

## Non-Goals

- Mask overlay rendering (requires GPU mask buffer → texture pipeline)
- New adjustment layer types
- Node graph view
