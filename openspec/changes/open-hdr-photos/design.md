# Design: Open HDR Photos

See ADR-039 for the reasons.

## Reading

- `lumenark-image/src/gain_map.rs` walks through the images in a JPEG file and uses the first one
  that says how it changes the brightness. It does not use the positions in the file, because apps
  that change metadata often do not correct them
- ISO 21496-1 comes first, then the XMP of Ultra HDR, then that of Apple. Older iPhones only store
  the brightness in the notes of the camera (`focus.rs`)
- The result is a factor for linear light in the working color space, for each pixel of the map.
  Formats that add small numbers to light, or that have a factor for each channel, need the light of
  the photo for this once
- Damaged maps are ignored, and the photo opens without them

## Rendering

- The plan of a photo contains a `Glow` only for a screen or a file with a high dynamic range
  (`glow.rs`). It is applied after all edits
- The map is read at the positions of the photo, so crops and corrections need no code of their own.
  Dark corners and color fringes of lenses are not corrected in it
- A screen that shows less than the map contains gets a part of it, as ISO 21496-1 describes: the
  factor is raised to a power between 0 and 1
- Repairs are also applied to the map. Otherwise, a removed lamp would leave a bright spot
- After black and white, or with a creative look, all channels get the same factor

## Histogram

- 192 more values: 64 for each of three stops. The stop below white has about 67, so curves go on
  at white without a step
