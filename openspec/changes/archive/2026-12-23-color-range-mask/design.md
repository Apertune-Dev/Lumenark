# Design: Color Range Masks

## Which Colors Are Similar

Distances in RGB mix up color and brightness, so the shaded side of an object would not be
selected. Colors are compared in Oklab instead, which the color mixer already uses:

- Green-red and blue-yellow are divided by the lightness. They are then the same in light and
  in shadow
- Lightness counts for a quarter, so that black, grey, and white are still different
- Dark colors count less, because their hue is mostly noise

The nearest color of the range decides. Several colors in one range, and not several ranges,
because a range can also be subtracted from or intersected with other areas as a whole.

An eyedropper reads the average of 5 × 5 pixels of the photo without adjustments, like the masks.

## Edge Smoothness

The noise reduction (ADR-022) is applied to a copy of the photo that only the ranges read. It
keeps strong edges, which blurring the mask would not do. The photo itself does not change.

Layers with the same strength share the copy. Each other strength costs about as much as noise
reduction. Other shapes ignore it, because their edges are smooth already.
