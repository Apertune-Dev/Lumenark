# ADR-019: Color Management and Light above White

**Status:** Accepted, amended by ADR-034
**Date:** 2026-12

## Context
All colors were treated as sRGB. Photos in Adobe RGB or Display P3 looked too pale, and
the most saturated colors of RAW photos were lost. Curves and most blend modes
cut off light above white, which ADR-018 keeps everywhere else.

## Decision
1. **Photos are stored in linear light with the primaries of sRGB, but without limits.**
   More saturated colors have negative values.
2. **Tone, white balance, and blend modes are calculated with the primaries of Rec. 2020.**
   Almost all real colors are positive there, so changing single channels does
   not cut them off.
3. **Profiles are applied when opening, exporting, and displaying.** Every export contains
   the profile of its color space: sRGB (default), Display P3, Adobe RGB, Rec. 2020, or
   ProPhoto RGB. The user can also choose an ICC file. Its tables are looked up directly,
   because the conversion of `moxcms` is not exact enough and has no black point
   compensation. This also works for CMYK.
   The user chooses the color space of the screen or its ICC profile.
4. **Curves continue above white in their direction at white.** A curve that is flat there
   still cuts off light, because the user asked for it.
5. **Blend modes keep light above white.** Their results up to white do not change. Where a
   formula would get darker again (Screen and what is based on it), the brighter
   value wins.
6. **`moxcms` reads and writes ICC profiles, and `tiff` writes TIFF files.** Both are pure Rust.

## Rationale
- **Exact:** Photos in sRGB are stored without any loss. Storing Rec. 2020 with 16 bits
  changed dark channels of saturated colors by up to 2 of 255
- **Safe default:** sRGB exports look right in every app

## Alternatives Considered
- **`lcms2`:** Rejected, a C library
- **ProPhoto RGB for calculations:** Rejected. Two of its primaries are not real colors, which
  changes hues more when single channels are edited
- **Keep the profile of the original for exports:** Rejected. Surprising for photos on
  the web, and RAW files have none

## Consequences
- White balance, curves, saturation, and blend modes look slightly different for
  saturated colors than before. Grey is the same
- The two renderers can differ by up to 3 of 255 in nearly black channels of bright,
  saturated colors, because the GPU stores results between steps with 16 bits
- The histogram and its clipping warnings show sRGB, whatever the export uses
- Profiles of screens need a matrix. Those with tables only are refused
- The rest of the user interface is not color managed
