# Design: Merge Photos to HDR and Panoramas

## Steps for HDR
1. **Check** the photos without decoding them: two to nine RAW files, the same camera and size, and a different exposure
   (time × ISO ÷ aperture²). The photo with the middle exposure is the reference
2. **Read** each photo in the colors of the sensor, before the white balance. 1 is the most that the sensor can measure
3. **Align** it to the reference (`merge/align.rs`): corners of the logarithm of the light, which look the same with every exposure, are
   compared at three sizes. The movement that explains most of them (RANSAC) is made exact with small parts of the
   photos in full size (Lucas and Kanade). It includes turning and perspective
4. **Measure the exposure**, because cameras round what they state
5. **Find movement** in squares of 8 × 8 pixels. What counts as normal comes from the photo itself, for each brightness, so
   noise and edges are not taken for movement. Only pixels that both photos could measure are compared
6. **Combine** what is still. Longer exposures count more, because they have less noise, and pixels near the limit of the sensor count
   less until they do not count at all
7. **Write** the DNG file (ADR-058), and add it to the library like an import

Only two photos are in memory at the same time, and the sum of all.

## Choices
- **The result looks like the middle photo.** Its light goes further, but nothing is compressed. A merged photo that looks
  finished would have to decide for the user, and could not be undone
- **Photos that cannot be aligned are used as they are**, for example of fog on a tripod, and the user is told. If they show
  something else than the reference, merging stops, because the result would be a mixture
- **No preview.** Merging three photos with 12 megapixels takes about 9 seconds on four cores, and the result can be deleted

## Measured
- A made scene with 8 stops between the photos, moved by up to 14 pixels and turned, with an object in three places: the
  error in bright parts falls from 79% to 15%. The object appears once
- Three handheld series of a phone with 12 megapixels ([HDR+ dataset](https://hdrplusdata.org)), whose exposure is always the
  same: fine branches and small print stay sharp, and noise is weaker. Without alignment they are doubled

## Not part of this
- Merging finished pictures, such as JPEG, whose curve is not known
- Merging in the MCP server
