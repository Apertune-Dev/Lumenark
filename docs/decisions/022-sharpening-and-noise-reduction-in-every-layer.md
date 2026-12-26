# ADR-022: Sharpening and Noise Reduction in Every Layer

**Status:** Accepted
**Date:** 2026-12

## Context
All steps so far changed each pixel on its own. Sharpening and noise reduction need the pixels
around it. Other apps apply them once to the whole photo, or in layers.

## Decision
1. **Both are adjustments of the background and of every layer**, like all others (ADR-020).
2. **Order in a layer:** noise reduction, then all other adjustments, then sharpening. This
   extends ADR-014.
3. **Both work on encoded values**, where noise is about equally strong in all tones.
4. **Lengths are measured in photo pixels.** Reduced views show what a reduced export would.
   Enlarged views show the result at 100%, enlarged.
5. **New photos start without both**, RAW photos too.

## Rationale
- **Masks:** Sharpening eyes or smoothing a sky needs no special tools
- **Honest previews:** An effect that is only visible at 100% does not appear stronger elsewhere

## Alternatives Considered
- **Once, before all edits:** Could be kept for all later renders, but masks could not limit it,
  and it would need twice the graphics memory for a photo
- **Non-local means, BM3D:** Better for repeated patterns, but many times slower
- **Changing the photo for previews to look sharper:** Would not match exports

## Consequences
- The edit graph has version 6. Older versions of the app cannot read it
- Each layer with noise reduction costs about 17 passes on the GPU
- The histogram leaves both out, because it reads single pixels
