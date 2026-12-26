# Design: Similar Photos

## Two kinds of hashes

| | BLAKE3 | Perceptual hash |
|---|---|---|
| Describes | The bytes of a file | What the photo looks like |
| Same hash | The files are identical | The photos may be similar |
| Used for | Skipping duplicates, as before | Suggestions, which the user confirms |

Nothing is skipped, replaced, or deleted because of a perceptual hash.

## The hash

1. The brightness (linear light, Rec. 709) of the photo without edits is averaged in a square of
   64 × 64 parts, whatever the shape of the photo, and encoded like sRGB with 12 bits. Transparent
   parts are black
2. A discrete cosine transform describes the square with 16 × 16 waves
3. Each of the 255 bits tells whether a wave is positive. The average brightness is left out

- The usual pHash compares waves with their median. Their signs need no median, and are the reason
  why the hashes of the turned and mirrored photo follow from the bits: mirroring inverts every second
  column or row, and turning also swaps both directions. One stored hash is enough
- After averaging, only integers are used, and a test checks one hash bit by bit. The result does not
  depend on the computer
- Photos with fewer than 96 strong waves have no hash. These are black frames, clear skies, or simple
  drawings, which would be similar to many others. Identical files are still found by BLAKE3
- It needs about 40 lines of code and no new crate

`PerceptualHash` in `lumenark-core` is the type, with its version, the format for storing it, and the
comparison. `perceptual_hash` in `lumenark-image` calculates it from pixels.

## Limits

Up to 72 different bits count as similar, and up to 40 if one photo was turned or mirrored. The
[evaluation](evaluation.md) explains why.

## Known limits

- Removing 10% or more of the width and height, or tilting by several degrees, changes too many bits
- Photos of a burst are as similar as copies. Together with the capture time, the application can tell
  the user which of both is likely, but not decide it
- A very different development of a RAW photo can look too different from the JPEG of the camera

## For the next parts

- The catalog stores the 32 bytes and the version for each content hash (BLAKE3), so virtual copies
  share it, and changed files get a new one. Hashes of another version count as missing. That a photo
  has no perceptual hash is stored as well, so that it is not calculated again
- Similarity is not transitive: A can be similar to B, and B to C, but not A to C. Groups must not
  become long chains of photos
- Decoding takes much longer than the hash, so it should be calculated together with thumbnails if
  possible. The hash describes the photo without edits, though
