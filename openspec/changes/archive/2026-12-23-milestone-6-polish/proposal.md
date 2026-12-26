# Proposal: Milestone 6 — Polish & Mask Overlay

**Status: implemented, needs checking by hand (see [tasks](tasks.md))**

The delta specs for this milestone are part of
[fix-review-findings](../2026-12-22-fix-review-findings/), which repaired what did not work.

## Why

M4–M5 delivered the layer stack UI, canvas mask editing, and keyboard
shortcuts. This milestone polishes the interaction model and adds the mask
overlay visualization that lets users see exactly where a mask is active.

## What Changes

- **Mask overlay visualization**: hold `\` to see the selected layer's mask
  rendered as a red overlay on the canvas. Works for all mask types.
- **Drag-and-drop layer reordering**: drag layers in the Layers panel to
  reorder them (replaces ▲▼ buttons as the primary method; buttons remain
  as fallback).
- **Multi-select layers**: `Ctrl+click` to select multiple layers, `Shift+click`
  to select a range. Group/ungroup/duplicate/delete operate on all selected.
- **Luminance range picker**: eyedropper button on luminance range masks —
  click on the canvas to sample the luminance at that point and set the range.

## Scope

| Feature | In M6? |
|---|---|
| Mask overlay (hold `\`) | ✅ |
| Drag-and-drop layer reordering | ✅ |
| Multi-select (Ctrl/Shift+click) | ✅ |
| Group/ungroup multi-selected layers | ✅ |
| Luminance range eyedropper | ✅ |
| Color range eyedropper | ❌ M7 |
| Color tag multi-select picker | ❌ M7 |
| Layer thumbnails | ❌ M7 |
| Undo/redo | ❌ M7 (done in fix-review-findings) |
| Additional adjustment types | ❌ Future |

## Non-Goals

- New adjustment layer types
- Node graph view
- Layer presets/templates
