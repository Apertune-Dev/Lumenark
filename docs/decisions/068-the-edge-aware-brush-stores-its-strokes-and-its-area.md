# ADR-068: The Edge-Aware Brush Stores Its Strokes and Its Area

**Status:** Accepted
**Date:** 2027-01

## Context
The edge-aware brush selects what the round brush would, but stops at edges of the photo. Whether a pixel belongs to
it depends on everything between the pixel and the start of the stroke, so renderers cannot decide it for each
pixel, as they do for gradients, ranges, and round strokes.

## Decision
1. **A mask component `EdgeBrush` stores both:** the strokes with their two settings, and the area that was found, as a
   `MaskImage`. Renderers only read the area, like the masks of the sky and of subjects. The edit graph gets version 24
2. **The area is always found in the unedited photo,** with the lens correction and the repairs, in a copy of at most
   2048 pixels. It is the same while painting, when the stroke ends, and when it is found again
3. **The start of a stroke decides on which side of an edge it stays.** The area grows from there through what the
   stroke covers
4. **Strokes change at once, and the area follows from another thread.** Steps of the history and copies get it as soon as it
   is found, so neither undo nor the next stroke waits for it. Saved edits always have an area that fits to its strokes
5. **The area is found again** when the settings change, and when a layer template is used in another photo. A new version of
   Lumenark never changes an area that is saved
6. **Large areas are compressed in saved edits** (`flate2` and Base64 in `lumenark-core`). Simple ones stay lists of runs,
   as before

## Rationale
- CPU, GPU, preview, and export agree without the photo or the algorithm
- Improving the algorithm later does not change photos that are edited already
- One quality means that the mask does not jump when the user lets go
- Runs of a soft brush need several times more space than the same picture compressed. The history of a photo has a limit of
  10 MB, and would lose steps after a few strokes

## Alternatives Considered
- **Finding the area while rendering:** Every renderer would need the same search with the same result, on CPU and GPU
- **Storing only the area:** The settings could not be changed later, and templates could not find it in other photos
- **The side that the stroke covers most:** A stroke along a roof would change its side while the user paints

## Consequences
- Edges are as exact as the copy of 2048 pixels. In larger photos, the edge of the mask is slightly soft
- Each step of the history in memory has its own area, of up to 3 MB
- Older versions of Lumenark cannot open edits with this brush, as after every change of the format
