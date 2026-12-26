# ADR-014: Order and Values of Adjustments

**Status:** Accepted, changed by ADR-019: curves do not clip above white
**Date:** 2026-12

## Context
ADR-012 defines exposure in linear light and leaves controls that should feel even
open. The layers spec allowed one operation per layer.

## Decision
A layer has any number of different adjustments, always applied in the same order:

1. White balance and exposure multiply linear light
2. Brightness, contrast, shadows, highlights, whites, blacks, and curves change the
   sRGB-encoded value of each channel
3. Vibrance and saturation change the distance from grey, also on encoded values

Encoded values can be above 1, so light above white is kept. Curves are the exception:
they are defined from black to white, and clip.

## Rationale
- **Familiar results:** Middle grey is in the middle of a curve, as in other editors
- **One mask:** Everything done to an area belongs to one layer
- **Fast:** All of step 2 is a single lookup

## Alternatives Considered
- **One operation per layer:** Rejected, masks would have to be copied
- **Free order within a layer:** Rejected, results would depend on the order of clicks.
  Several layers allow any order
- **Change only the brightness, not each channel:** Rejected for now. It keeps hues
  more exact, but looks flat with strong contrast

## Consequences
- Strong contrast or curves also change saturation
- New adjustments need a fixed place in this order
