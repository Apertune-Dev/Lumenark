# Proposal: Color Mixer and Color Grading

## Why

- The develop spec requires both, and the app had neither
- Only all colors together could be changed

## What Changes

- **Color mixer:** hue, saturation, and luminance of 8 colors, which can be picked in the photo
- **Color grading:** a color wheel and a luminance for shadows, midtones, and highlights, with
  blending and balance
- Both are in the Color tab, for the whole photo or in a layer
- Presets and copied adjustments include both. Older presets still work

## Not Included

- A fourth wheel for all tones. A layer or the white balance can do that
- Dragging on the photo to change the color below the pointer
- Own ranges of hues
- A black and white mode. With a saturation of -100, the luminance of the mixer already decides
  how bright each color becomes

## Impact

- Edit graph version 7. Older edits are upgraded and look the same. Older versions of the app
  cannot read them afterwards
- No new dependencies
