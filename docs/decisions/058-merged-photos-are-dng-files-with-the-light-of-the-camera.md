# ADR-058: Merged Photos Are DNG Files with the Light of the Camera

**Status:** Accepted
**Date:** 2026-12

## Context
HDR and panorama photos are made from several RAW photos. The result must be stored, because calculating it again takes long and
needs all originals. It should be as good to edit as a RAW photo: with light above white, a white balance that can
change, and the profiles of the camera.

## Decision
1. **The result is a new DNG file** with interpolated pixels (LinearRaw), 16-bit floating point numbers, and lossless compression. It is
   next to the originals and is a normal photo of the library
2. **Pixels have the colors of the sensor**, before the white balance, with the color matrices, white balance, and exposure of the
   camera in the usual tags. The app reads the file with the decoder that reads all RAW files
3. **The app merges in the colors of the sensor as well**, because a sensor reaches its limit separately for each color
4. **Merging runs on the processor.** It happens once for each result, and needs all originals in full size, which do not fit in the
   memory of many graphics cards
5. **Only RAW photos can be merged to HDR.** Finished pictures have a curve that is different for each camera, so their
   light cannot be compared exactly

## Rationale
DNG is documented, and other applications read it, so users do not depend on Lumenark. Floating point numbers have the same
precision in dark and bright parts. With the colors of the sensor, nothing in the app has to know that a photo was
merged.

## Alternatives Considered
- **Keep only a recipe in the catalog:** Nothing is stored twice, but opening takes a minute, and the photo is lost if one of the originals is
- **OpenEXR:** Made for a high dynamic range, but has no place for the data of the camera, and few photo applications read it
- **TIFF with finished colors:** Loses camera profiles and an exact white balance
- **DNG with integers:** Smaller range, and steps in dark parts of photos with much contrast

## Consequences
- A result needs about as much space as its originals together
- Interpolation of the sensor happens before merging, so better interpolation later does not improve old results
- Exposure and white balance are stored in the file, so the decoder must keep reading these tags in the same way
