# ADR-020: Crop, Layers with All Adjustments, and Subjects without AI

**Status:** Accepted (requested by project owner)
**Date:** 2026-12

## Context
The project owner asked for tools to crop and straighten, for layers that are areas with all
adjustments instead of single adjustments, and for selecting a subject. AI providers
do not exist yet.

## Decision
1. **The crop is part of the edit graph and applies to the result.** Masks and brush
   strokes keep their positions on the uncropped photo.
2. **Straightening and cropping take one step.** Renderers look up the position in the photo
   for each pixel of the result. Pixels are never rotated twice.
3. **A layer has all adjustments.** This replaces adding and removing single kinds, which came
   with Milestone 7. Neutral ones cost no time.
4. **Subjects are selected with GrabCut**, by the colors in and around a box. The mask is
   saved as a small picture.

## Rationale
- **Local and small:** GrabCut needs no model, no download, and no new dependency
- **Repeatable:** A saved mask looks the same with every later version

## Alternatives Considered
- **A segmentation model:** Better results, but it needs a runtime, a model with a
  suitable license, and the AI provider system. It stays planned
- **OpenCV:** Rejected, a large C++ library for one function
- **Mask positions relative to the crop:** Rejected. Masks would move when the crop changes

## Consequences
- The edit graph has version 4. Older versions of the app cannot read it
- Straightened photos are interpolated between four pixels, which softens them slightly.
  (Since ADR-021, 16 pixels are used.)
  Crops and turns by 90° stay exact
- Subjects with colors similar to their surroundings are found incompletely. Users can add
  more boxes or use the brush
