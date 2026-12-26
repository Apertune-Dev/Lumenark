# ADR-012: Tonal Adjustments in Linear Light

**Status:** Accepted, extended by ADR-018
**Date:** 2026-12

## Context
No document defined the values that adjustments work on. M1 multiplied sRGB
values directly, so +1 EV brightened by much more than one stop. M2 moves
these calculations into shaders, which need a fixed definition.

## Decision
Exposure, opacity, and Normal blending are calculated in linear light: decode sRGB,
adjust, then encode again for display or export. Layers are not clipped between
steps.

## Rationale
- **Correct units:** One stop doubles the light, as in a camera
- **RAW-ready:** RAW sensor data is already linear

## Alternatives Considered
- **Work on sRGB values:** Rejected, EV would have no real meaning
- **Choose a wide-gamut working space now:** Deferred until RAW and color
  management are implemented. Until then colors use sRGB primaries

## Consequences
- Exposure edits saved before this change look less extreme than before
- Controls that should feel perceptually even, such as contrast, need their own curve
- Other blend modes must state whether they use linear or encoded values
