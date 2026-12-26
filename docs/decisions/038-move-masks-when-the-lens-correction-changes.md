# ADR-038: Move Masks When the Lens Correction Changes

**Status:** Accepted
**Date:** 2026-12

## Context
Masks belong to the photo with a corrected lens (ADR-021). If the correction changed after a mask
was drawn, the photo moved below it, and the mask no longer covered what the user had selected.

## Decision
1. **Changing the correction moves the masks** of all layers, so that they stay on the same part
   of the photo. The positions are saved with the edits as before.
2. **Every change begins with the masks from before the first one**, as long as the user does
   nothing else in between.
3. **Shapes keep their kind.** Only their points, sizes, and rotation change.

## Rationale
- **Straight gradients:** Masks still belong to the photo that the user sees
- **No new format:** Older versions of the app can read the edits, and rendering is as fast as before
- **From the start:** A slider makes many small changes. Pictures of subjects would become blurry,
  and small errors would add up

## Alternatives Considered
- **Masks in positions of the file:** Rejected in ADR-021, because gradients would be bent
- **Save the correction that each mask was drawn with, and convert it for rendering:** Exact for
  any order of changes, but needs a new version of the edit graph and conversions in every tool

## Consequences
- An ellipse stays an ellipse, and a brush stroke has one width, so edges can differ slightly after
  strong corrections
- Long straight parts of brush strokes get more points
- Points of masks can be outside of the photo. Commands of the MCP server accept that for masks
  that exist, but not for new ones
- Masks that shifted in older versions of the app stay where they are
