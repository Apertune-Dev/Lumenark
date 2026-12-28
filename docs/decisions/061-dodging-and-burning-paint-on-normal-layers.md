# ADR-061: Dodging and Burning Paint on Normal Layers

**Status:** Accepted
**Date:** 2026-12

## Context
The project owner asked for dodging and burning: making parts of a photo lighter or darker with many weak strokes. Layers with
a brush mask can already change the exposure of a part. But they needed several steps for each direction, and strokes did not add
up: where they crossed, the strongest one counted.

## Decision
1. **It is a tool for normal layers.** The first stroke creates a layer that changes the exposure by 1.5 stops, with a brush mask. Users can
   change its opacity, exposure, and mask like those of any other layer
2. **One layer for each direction and range of tones:** all tones, shadows, midtones, or highlights. So another choice never changes
   what was painted before. The ranges are normal brightness ranges that the mask intersects with
3. **A layer is recognized by its name and brush.** A layer with another name is a normal layer, and the tool creates a new one
4. **Strokes can build up.** Each stroke stores whether it adds to earlier paint. One stroke stays even, also where
   it crosses itself, and the sum never exceeds full strength. Only this tool uses it. Other strokes work as before
5. **The tool has its own brush settings,** soft and weak at the start

## Alternatives Considered
- **A gray layer with the blend mode Soft Light:** Common in other applications, but it also changes the contrast and saturation of what
  is below, and it has no ranges of tones
- **A kind of layer of its own:** Would need its own renderer, panel, and rules for templates, assistants, and shared projects
- **Letting all strokes build up:** Would change photos that are already edited
- **A mark in the layer instead of its name:** Survives renaming, but is one more field that every part of the app has to keep

## Consequences
- The edit graph has version 23. Older versions of the app cannot read it
- Brightness ranges use the photo before all edits, as in all masks. So after a strong change of the exposure, "Shadows" are the
  parts that were dark in the original
- Many strokes make the edits larger and slower to show without a graphics card, like in all brush masks
