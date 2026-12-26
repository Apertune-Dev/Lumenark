# ADR-018: 16-bit Floating Point and the Look of RAW Photos

**Status:** Accepted
**Date:** 2026-12

## Context
Photos were stored with 8 bits per channel before editing. Strong edits showed steps
between tones, and light above white was lost. RAW files have 12 to 14 bits, and their
highlights are the main reason to use them.

## Decision
1. **Photos and all steps between use linear light with 16-bit floating point numbers per
   channel.** White is 1. Brighter light and colors outside of sRGB are kept.
2. **RAW photos are edited as the light of the scene.** The curve that gives them a
   normal brightness and contrast (their look) is applied after all edits. JPEG and PNG
   photos have no look.
3. **Highlights are taken from a second decoding without white balance.** `flashraw` cuts all
   channels at the limit of the first one, usually green. Red and blue often have
   one more stop. A channel at its own limit is estimated from the other two, and becomes
   white if all are at their limit.
4. **PNG exports have 16 bits per channel by default**, or 8 if the user chooses it.

## Rationale
- **Precision:** 1024 steps for each stop, also in the darkest tones. This is finer than the
  noise of a sensor in highlights, and many times finer than 8 bits
- **Range:** Up to 15 stops above white
- **Native on graphics cards:** No conversion, and every card can use it

## Alternatives Considered
- **32-bit floating point:** Rejected. Twice the memory, for differences below the noise
- **16-bit integers:** Rejected, no light above white and few steps in dark tones
- **Decode once without white balance:** Rejected. Interpolation gets visibly worse
- **Highlight modes of `flashraw`:** Rejected, they squeeze highlights below white
- **Apply the look before edits:** Rejected, it turns highlights white first

## Consequences
- Photos need twice as much memory: 8 bytes per pixel, and a third more on the
  graphics card
- Opening a RAW file takes about twice as long if it has highlights near white
- Edits of RAW photos made before this change look different
- Range masks count light above white as white
- Blend modes, curves, and the colors of files and screens followed with ADR-019
