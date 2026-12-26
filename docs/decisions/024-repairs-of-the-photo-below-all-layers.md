# ADR-024: Repairs of the Photo below All Layers

**Status:** Accepted
**Date:** 2026-12

## Context
The first designs had a layer type for clone and heal. A repair copies pixels from elsewhere in
the photo, while all other steps change each pixel on its own or with close ones.

## Decision
1. **Repairs belong to the photo, not to layers.** They come before the lens correction and
   everything else.
2. **Positions refer to the original photo**, so repairs stay in place when the lens correction
   changes.
3. **The CPU calculates patches**, and both renderers put them into their copy of the photo.
4. **The source is chosen once and saved.**

## Rationale
- **Below everything:** Dust is in the photo itself. Copied pixels get the same adjustments as
  their new surroundings
- **Patches:** The same result on every device, and no cost for rendering after a repair is done

## Alternatives Considered
- **A layer:** Allows opacity and blend modes. But adjustments below it would have to be rendered
  for the source as well, and masks by brightness would still see the dust
- **A step on the GPU:** Smoothing over large areas needs many passes, and every preview would
  repeat them

## Consequences
- The edit graph has version 8. Older versions of the app cannot read it
- Without a graphics card, photos with repairs need twice as much memory
- Subject selection, color pickers, and layer thumbnails read the photo with repairs. Small views
  only need a repaired copy of one smaller size, so they need little memory
- Copied repairs refer to the sensor, since dust stays there however the camera is held. Every
  photo gets its own sources
