# Design: High Bit Depth

`LinearImage` replaces 8-bit images everywhere except for display, JPEG files, and
thumbnails. Both renderers read and write it. The GPU result is copied back as it is, and
encoded to 8 or 16 bits with tables on the CPU.

## Highlights of RAW files (`highlights.rs`)
1. Decode as usual. If no color is near white, this is the result
2. Decode again without white balance, so that no channel is cut off
3. Undo the color conversion of the decoder, apply the white balance, and estimate
   channels at their limit from the other two
4. Fade from the first to the second result between 90 % of white and white

The limit of a channel is its highest value in the photo, because some cameras stop below
the limit that the file states. Thumbnails need one decoding only, since they are not
interpolated. Files with a gain map (some phones) keep the result of the decoder.

## Look (`look.rs`)
The curve comes from the decoder, so photos without edits look as before. It is the last step
of the render plan, before a shown mask is drawn.

## Measured
Four photos with 2 to 21 megapixels, on 4 CPU cores without a graphics card. Before and after:

| | Before | After |
|---|---|---|
| Difference of photos without edits | | 0.4 of 255 on average |
| Open a RAW file with 12 to 21 megapixels | 0.4 to 0.6 s | 0.9 to 1.4 s |
| Decode for a thumbnail | 0.06 to 0.18 s | 0.06 to 0.22 s |
| Preview with 1600 pixels | 0.05 to 0.14 s | 0.1 to 0.23 s |
