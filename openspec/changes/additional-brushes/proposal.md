# Proposal: Additional Brushes

## Summary

Two new brush types for masks, next to the round brush: a brush whose painted
region stops at edges in the photo, and a brush that selects pixels by how similar
their color is to what is under the stroke. The first one, the edge-aware brush, is
[finished](../archive/2027-01-01-edge-aware-brush/proposal.md). This change is about the
similarity brush that is left.

## Why

- The color range mask selects similar colors in the whole photo. There is no way to
  select by color only where the user paints, so a color that appears in two places
  cannot be selected in one of them alone.
- It works on the user's machine, without a network connection, a
  download, or a provider to configure, like the masks of the sky, of people, and
  subject by color.

## What changes

1. **Similarity brush:** the brush samples the colors under the stroke and selects the
   pixels within the painted area that are similar to them. Tolerance, smoothness, and
   the sampled colors stay adjustable after painting.
2. **Everywhere masks live:** it paints components of the mask of any layer,
   with add and erase, pen pressure, and the mask overlay, like the brush of today.
   One mask can mix all brush types.
3. **Stored edits:** a new mask shape in the edit graph, with the next format version
   and a decision record of their own.

## Out of scope

- Regions that grow beyond the painted area on their own, like a wand that follows the
  brush. Subject by color and the edge-aware brush cover selection along boundaries.
- Brush tips of other shapes than round, and brushes that change with the tilt of a pen.
- Strokes that build up on normal brush masks. The dodging and burning tool covers
  painting that adds up (ADR-061).
