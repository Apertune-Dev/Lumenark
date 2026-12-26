# ADR-046: Similar Photos Are Found by the Signs of Waves

**Status:** Accepted
**Date:** 2026-12

## Context
The library shall find photos that look the same in different files. BLAKE3 (`file_hash`) only finds identical
files. Several simple perceptual hashes exist, and their usual limits are rules of thumb.

## Decision
1. **A hash with 255 bits:** the signs of 16 × 16 waves of the brightness (a variant of pHash). It was the best of
   nine candidates in an [evaluation](../../openspec/changes/archive/2026-12-26-similar-photos/evaluation.md) with 4,100 public photos
2. **Up to 72 different bits are similar,** and up to 40 for turned or mirrored photos. The hashes of all orientations
   follow from the stored one
3. **It only suggests.** Identical files are still recognized by BLAKE3, and only users decide to skip, replace, or
   delete similar photos
4. **It has a version.** Hashes of other versions are never compared, but calculated again
5. **Our own code.** The calculation is short, and exact integers give the same hash on all computers

## Alternatives Considered
- **aHash and dHash:** Even simpler, but dHash finds fewer JPEG files of RAW photos, and aHash is useless for large
  libraries
- **pHash with 64 bits:** Finds clearly fewer slightly cropped photos and JPEG files of RAW photos
- **A crate for image hashes:** One more dependency for about 40 lines of code, and an update could change the hashes
  in catalogs
- **Neural networks:** Also find crops and other views of a subject, but need a model and much more time

## Consequences
- Strong crops are not found
- Photos of a burst are as similar as copies, so the application must not call similar photos duplicates
- Photos that show nearly nothing have no hash
