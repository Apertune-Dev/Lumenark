# ADR-026: Black and White, Vignette, and Grain as Adjustments

**Status:** Accepted
**Date:** 2026-12

## Context
Black and white needs a brightness for each color. Vignette and grain depend on the crop and not
only on the color of a pixel, which all other adjustments without filters do.

## Decision
1. **All three are adjustments** of the background and of every layer (ADR-020).
2. **Black and white takes the place of the color mixer**, with its hues and its transitions.
   Color grading comes after it.
3. **Vignette and grain come last**, after sharpening. The vignette multiplies linear light, and
   grain changes encoded values.
4. **Grain is calculated from positions in the crop**, by the same whole numbers on every device.
   Its size is relative to the photo.

## Rationale
- **Adjustments:** Presets, copying, masks, and undo work without anything new
- **The mixer:** No additional step, and toning (sepia, split toning) already exists as grading
- **After sharpening:** Otherwise, grain would be sharpened
- **Relative size:** Photos of different cameras look alike in the same print. Reduced pictures
  show an average of several grains, so previews and small exports look the same

## Alternatives Considered
- **Effects of the whole photo, like the crop:** Simpler, but presets would need a second part,
  and layers could not have them
- **A picture of real grain:** More authentic, but repeats, and needs data with a license

## Consequences
- The edit graph has version 10. Older versions of the app cannot read it
- The settings of the color mixer are kept, but have no effect in black and white
- With other adjustments in the same layer, effects need a group, which costs an additional step
