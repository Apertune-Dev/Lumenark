# ADR-060: An Own Network Enlarges Photos in the Export

**Status:** Accepted. ADR-063 extends it to prints, and ADR-072 makes it an edit as well
**Date:** 2026-12

## Context
The project owner asked for AI enlargement (super resolution), for large prints and strong crops. Until now, exports never
enlarged a photo. Edits have masks, repairs, and crops with places in the photo, so another size of the photo that
is edited would affect all of them.

## Decision
1. **It is a part of the export,** after all edits and the crop, and before sharpening and the watermark. It works for every photo
   and changes neither the edits nor the library
2. **It is off by default,** and only for photos that are smaller than the chosen size. Without it, they keep their size as before
3. **An own small network** (0.4 million values, 0.8 MB) is part of the app, trained with the same photos as the one that removes
   noise (ADR-057). It needs no provider, download, or network connection
4. **It doubles the size, once or twice,** and the usual resizing makes the exact size of it. More than four times is not possible
5. **The network returns what to add** to a photo that was enlarged with the usual interpolation. Light above white and colors outside
   of sRGB, which it never sees, stay
6. **It is trained to be close to the real photo,** and not to invent structures that look sharp. Users of the app want their
   photo, and invented letters or faces would be wrong
7. **It runs on the graphics card, and on the processor without one,** or if the card fails

## Alternatives Considered
- **Ready networks,** such as Real-ESRGAN and SwinIR: Sharper, but trained with photos that only allow research, or for which
  nobody says what they allow. Many invent details, and they are many times slower
- **A new enlarged file in the library,** like Lightroom: Can be edited further, but needs hundreds of megabytes for each photo. It
  can be added later, with the same network
- **A part of the edits:** Every mask, repair, and preview would have to handle four times the pixels, for a result that is
  only visible in the export
- **Using the values of the sensor:** Would find more details in RAW photos, but does nothing for other files

## Consequences
- Exported photos can have at most 400 million pixels, and less in formats that limit the sides. Larger ones fail with a message
  before the work starts
- Without a graphics card, a photo takes minutes. The export shows the progress, and can be stopped
- The network has no number, because no edits refer to it. A better one can replace it
- Files of a graphics card and of the processor differ by rounding, which is not visible
- The project is responsible for the quality of this network (measurements: `assets/enlarge/README.md`)
