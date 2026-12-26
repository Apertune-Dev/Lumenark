# ADR-025: Perspective as a Turn of the Camera

**Status:** Accepted
**Date:** 2026-12

## Context
Lines of buildings converge if the camera was not level. Correcting them moves every pixel, like
the crop and the angle do. Masks, repairs, and the tools on the photo must follow.

## Decision
1. **Perspective is part of the geometry of the edit graph**, with a vertical and a horizontal
   value. Together with the angle they can describe every way to turn a camera.
2. **It is calculated as a turn of the camera**, not as separate stretching of width and height.
3. **The focal length is assumed** to be 28 mm for all photos (in terms of 35 mm film).
4. **One solver makes lines straight**, for lines that the user drew and for those that are found.

## Rationale
- **One mapping:** The frame of the geometry already mapped the result to the photo. Now it also
  divides by a weight, so that everything which uses it follows
- **A turn:** The result looks as if the camera had been held level, with natural proportions
- **Assumed focal length:** Many photos do not have it, and edits can be copied between photos.
  Lines become straight with any value. Only proportions change slightly

## Alternatives Considered
- **Four free corners:** Can also correct photos of paper, but proportions are easily wrong, and
  three sliders for the same thing are not possible
- **A layer or filter:** The photo would be resampled twice, and masks would not follow

## Consequences
- The edit graph has version 9. Older versions of the app cannot read it
- The photo is no longer a rectangle. The crop is limited to the shape that is left
- Sharpness is chosen once for a whole view, so strongly compressed parts can look slightly rough
