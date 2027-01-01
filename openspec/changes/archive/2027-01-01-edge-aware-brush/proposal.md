# Proposal: Edge-Aware Brush

## Summary

A brush for masks whose painted region stops at edges in the photo, next to the round brush. It is the first of the two
brushes that were proposed in [additional-brushes](../2027-01-01-additional-brushes/proposal.md). The similarity brush follows
there.

## Why

The round brush paints the same shape everywhere. Where an object has a clear boundary, such as a roof against the sky or
a product on a table, the user must paint slowly along the edge, or repair the mask afterwards with many small strokes.

## What changes

1. The painted region stops where brightness or color changes strongly. How strong a change must be is adjustable, and so
   is how gradually the region ends there, also after painting.
2. It paints a component of the mask of any layer, with add and erase, pen pressure, and the mask overlay.
3. The edit graph gets version 24, and [ADR-068](../../../../docs/decisions/068-the-edge-aware-brush-stores-its-strokes-and-its-area.md)
   says what is stored.
