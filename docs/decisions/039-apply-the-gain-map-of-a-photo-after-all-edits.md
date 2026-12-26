# ADR-039: Apply the Gain Map of a Photo after All Edits

**Status:** Accepted
**Date:** 2026-12

## Context
HDR photos of phones are ordinary JPEG photos with a gain map: a second, smaller image that tells how
much brighter each part is on an HDR screen. The app shows and exports highlights brighter than white
since ADR-037, but only RAW photos had them.

## Decision
1. **The ordinary photo stays what is edited.** The gain map is kept next to it, and multiplies the
   result after all edits, only for HDR screens and HDR files.
2. **It is read at the same positions as the photo,** so it follows the crop and the lens. Repairs are
   applied to it as well.
3. **Edits that give a photo other colors** (black and white, creative looks) get one factor for all
   channels.
4. **The reader is our own code** (`gain_map.rs`). It knows Ultra HDR, ISO 21496-1, and the format of
   iPhones.
5. **The histogram continues above white** while HDR is on. Its highlight warning is about what the
   screen cannot show.

## Rationale
- Edits made before this change, and everything without HDR, give exactly the same result
- The format is made for this: editors that only know the ordinary photo keep a map that fits

## Alternatives Considered
- **Multiply before the edits,** as if it were a RAW photo: Curves, looks, and noise reduction are made
  for the ordinary photo, and would change what it looks like without HDR
- **libultrahdr:** A C++ library, and it does not know the format of iPhones

## Consequences
- Making a photo darker also makes its brighter highlights darker, but does not bring back details
  that the ordinary photo lost
- HEIC and AVIF photos cannot be opened at all, so iPhone photos need the setting "Most Compatible"
