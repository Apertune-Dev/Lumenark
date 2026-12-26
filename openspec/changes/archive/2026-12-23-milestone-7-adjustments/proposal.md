# Proposal: Milestone 7 — Adjustments

**Status: implemented, needs checking by hand (see [tasks](tasks.md))**

## Why

Exposure was the only thing the app could change. Layers and masks work, but had
little to offer.

## What Changes

- Four adjustments for the whole photo: white balance, light, curves, and color
- Layers are separate from the background and from each other. Each has only the
  adjustments that were added to it, and can combine several of them
- A picker that sets the white balance from something grey in the photo
- A curve editor for all channels together and for red, green, and blue
- Edit format version 3. Edits of earlier versions are upgraded when opened

## Not Included

| Function | Why |
|---|---|
| White balance in Kelvin, and presets | A JPEG does not store the light it was corrected for. Comes with RAW support |
| Curve regions (highlights, lights, darks, shadows) | The light sliders cover most of it |
| Color mixer, color grading, sharpening, noise reduction, lens corrections | Later milestones |
| Picker for the white balance of a layer | It would have to measure the result of the layers below |
