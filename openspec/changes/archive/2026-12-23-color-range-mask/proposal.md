# Proposal: Color Range Masks

## Why

- Color ranges could be stored, but not created
- Selecting by color is the fastest way to change a sky, skin, or a piece of clothing
- Masks by brightness or color are speckled in photos with noise or fine texture

## What Changes

- An eyedropper in the tool bar and in the "+ Area" menu. A click selects a color, and Shift+click
  adds another one to the same range
- Tolerance and smoothness for the range. Its colors are shown, and can be removed
- **Edge smoothness** for masks with brightness or color ranges. It ignores noise and fine texture

## Impact

- The edit graph gets version 11: color ranges have several colors and a smoothness
- Edge smoothness did the same as feather before, and had no control. It now does something else
- No new dependencies
