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

## Steps for Panoramas
1. **Check** the photos: 2 to 40 RAW files with the same camera, size, and focal length. The photo in the middle, by the time
   of capture, is the reference
2. **Find how they fit** with versions of at most 3200 pixels, which are all in memory. Neighbors are compared first, and others only as long
   as a photo is not connected. The movements of all pairs give the first guess for the directions (`merge/panorama/camera.rs`)
3. **Improve** the directions, the focal length, and the distortion of the lens together, until the places that photos share are closest to
   each other (Levenberg and Marquardt). Then photos that overlap without being neighbors are compared as well, which closes
   circles and rows. The horizon is level if people held the camera level on average
4. **Choose the projection** (`canvas.rs`) and split the canvas into at most 1600 cells on its longest side
5. **Balance the brightness** of the photos and the dark corners of the lens (`exposure.rs`)
6. **Choose the seams** with the smallest cut through the differences between the photos (`seams.rs`), first in a small picture, and
   then only near the seam that was found there
7. **Spread what is left** over a wide area for large differences, and over a narrow one for details (Burt and Adelson, `blend.rs`). This also happens with cells,
   and gives how much each photo has to change
8. **Draw** the photos in full size, one after the other, and write the DNG file

## Choices
- **The result looks like the middle photo.** Its light goes further, but nothing is compressed. A merged photo that looks
  finished would have to decide for the user, and could not be undone
- **Photos that cannot be aligned are used as they are**, for example of fog on a tripod, and the user is told. If they show
  something else than the reference, merging stops, because the result would be a mixture
- **A panorama has the lens "Panorama".** Its distortion and dark corners are gone, so the lens database must not correct them
  again. It also finds the lens of cameras that have only one, so leaving out the name is not enough
- **The lens is measured from the photos** instead of using its profile, which works for lenses that nobody has measured
- **A camera that moved is refused**, because near and far things cannot both fit then. A little movement is hidden by the seams
- **No preview.** Merging three photos with 12 megapixels takes about 9 seconds on four cores, and the result can be deleted

## Measured
- A made scene with 8 stops between the photos, moved by up to 14 pixels and turned, with an object in three places: the
  error in bright parts falls from 79% to 15%. The object appears once
- Three handheld series of a phone with 12 megapixels ([HDR+ dataset](https://hdrplusdata.org)), whose exposure is always the
  same: fine branches and small print stay sharp, and noise is weaker. Without alignment they are doubled

- A made panorama of five photos with different exposures, a dark lens, and an object that moves: no step is visible, and no object is cut. In the
  automated tests, the light differs from the scene by less than 3% usually
- Six handheld photos of a river with 10 megapixels each (from the test data of OpenCV, made into RAW files): 10,700 pixels wide, sharp ropes and
  windows at all seams, in 14 seconds on four cores

## Not part of this
- The ends of a full circle are not matched to each other
- Filling empty edges, or bending the panorama so that it has none
- Merging a bracket and a panorama in one step. Merged HDR photos can be merged to a panorama
- Merging finished pictures, such as JPEG, whose curve is not known
- Merging in the MCP server
