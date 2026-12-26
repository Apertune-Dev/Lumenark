# ADR-042: Lens Correction from the Photo Itself

**Status:** Accepted
**Date:** 2026-12

## Context
New lenses are missing in the Lensfun database (ADR-021) until volunteers have measured them. Many RAW
photos contain what the manufacturer measured, for the focal length, aperture, and distance of this
photo. `flashraw` reads it for Sony, Panasonic, Leica, Olympus, OM System, Fujifilm, Nikon Z, and DNG
files.

## Decision
1. **These values are brought into the formulas of a lens profile,** by least squares. Rendering, masks,
   amounts, and saved edits work the same for both sources
2. **Formulas that do not fit are not used:** more than 0.1% of half the diagonal for distortion, 0.012%
   for color fringes, and 2% for brightness. This includes lenses with another center
3. **Only what `flashraw` confirmed is used.** Dark corners of Sony cameras are left out. In two photos
   of an ILCE-7M5, the JPEG files of the camera had 0.02 stops where the table said 0.14
4. **The database comes first** if it or an imported profile knows the lens, because it often also has dark corners. The user
   can choose between both
5. **A setting lets new RAW photos start with a corrected lens.** It is off at first. What a photo
   started with is saved, so that this is no edit, and resetting returns to it
6. DNG files can require a correction. Decoding does it, so that these photos have no profile

## Alternatives Considered
- **Let `flashraw` correct the pixels:** Would interpolate twice, and nothing could be adjusted
- **Tables instead of formulas:** Exact, but would need another shader, and more space in every edit
- **Always use what the photo contains:** Would change the look of photos without asking

## Consequences
- The edit graph has version 15. Older versions of the app cannot read it
- Camera JPEG files are never corrected by the setting, because cameras often did it already
