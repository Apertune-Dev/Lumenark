# Design: Milestone 7 — Adjustments

## Layers with several adjustments

The spec allowed one operation per layer. A warmer and darker sky would then need
two layers with the same mask, and every correction of the mask twice.

`LayerAdjustments` has an optional value for each kind of adjustment. So a layer has
each kind at most once, and the order in which they are applied is always the same:
white balance, light, curves, color. To apply them in another order, use two
layers. The background uses a type of its own, `Adjustments`, which has all of them.

## Rendering

- Only the exposure changed: one multiplication, as before. Layers like this are
  still combined into one step
- Everything else is one step per layer, no matter how many adjustments it has
  (`adjust.rs`, `combine.wgsl`)
- Light and curves become one table of 1025 values per channel. The CPU and GPU use
  the same table, so their results match
- The table reaches 4.5 stops above white, so that highlights can bring back light
  that a higher exposure pushed above white

See ADR-014 for the values that each adjustment works on.

## White balance

Temperature 100 is a shift of 200 mired. Red and blue change in proportion to it on a
logarithmic scale (Wien's law), so temperature and tint for a picked color can
be calculated directly. The picker averages 5×5 pixels of the unedited photo.

## Curves

Monotone cubic interpolation: the curve never goes beyond its points, so moving one
point cannot reverse tones elsewhere.
