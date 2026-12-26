# Proposal: Milestone 4 — Layer Stack UI

**Status: implemented, needs checking by hand (see [tasks](tasks.md))**

The delta specs for this milestone are part of
[fix-review-findings](../2026-12-22-fix-review-findings/), which repaired what did not work.

## Why

The rendering engine already supports layers, masks, blend modes, and groups
(`EditGraph`, `Layer`, `Mask` in `lumenark-core`, compiled to GPU steps in
`lumenark-image`). But the app has no UI to create or manipulate them — the
"Layers" module button is disabled and the Develop panel only exposes a single
exposure slider on the base layer.

This milestone builds the layer stack UI, delivering the core Capture One-style
editing experience that differentiates Lumenark. Without it, the app is a
single-slider exposure tool; with it, users can stack adjustments, paint masks,
and organize edits into groups.

## What Changes

- Add a **Layers panel** (new dockable tab) showing the layer stack for the
  current image
- Layer list with: visibility toggle, color tag, name (editable),
  drag-to-reorder (thumbnails: future)
- Layer properties: opacity slider, blend mode dropdown, mask section
- "Add Layer" button with a menu of adjustment types (starting with Exposure)
- Group creation: select multiple layers, group them into a collapsible folder
- Mask editing: add gradient/radial/luminance masks to a layer,
  adjust feather/density/invert, paint brush strokes on canvas
- Mask overlay visualization (hold `\` to see the active mask as a red overlay)
- Enable the "Layers" module switcher button
- Keyboard shortcuts for common layer operations

## Scope (M4 delivers)

| Feature | In M4? |
|---|---|
| Layer list (add, delete, rename, reorder) | ✅ |
| Visibility toggle per layer | ✅ |
| Opacity slider per layer | ✅ |
| Blend mode dropdown (all 13 modes) | ✅ |
| Color tag picker | ✅ |
| Exposure adjustment layer | ✅ |
| Layer groups (create, collapse, rename) | ✅ |
| Gradient / radial / luminance masks | ✅ |
| Color range masks | ❌ Future (storage format exists) |
| Brush mask painting on canvas | ✅ |
| Mask feather, density, invert controls | ✅ |
| Mask overlay visualization | ✅ |
| Mask add/subtract/intersect UI | ✅ (component list per layer) |
| Clone/heal layers | ❌ Future |
| Text layers | ❌ Future |
| Image layers (compositing) | ❌ Future |
| Node graph view | ❌ Future |
| Layer presets/templates | ❌ Future |
| AI mask generation UI | ❌ Future (storage format exists) |
| Additional adjustment types (curves, color, etc.) | ❌ Future |

## Non-Goals

- New adjustment types beyond Exposure (the engine pattern is established;
  adding more is mechanical and can follow in M5+)
- RAW file support (separate milestone)
- Library module (separate milestone)
