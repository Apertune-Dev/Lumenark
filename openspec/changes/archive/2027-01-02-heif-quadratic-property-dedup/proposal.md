# CPU Amplification via Quadratic Property Deduplication in HEIF Parser

## Why
A crafted multi-megabyte HEIF file forces minutes to hours of CPU via quadratic property
deduplication. In `crates/lumenark-heif/src/single.rs:59`, the function `single_picture`
deduplicates properties by scanning a growing `Vec<Vec<u8>>` with full byte equality for every
property of every referenced item. The in-repo caps allow 4096 items, 255 properties per item, and
16384 distinct properties, so up to ~1.7×10¹⁰ comparisons, each costing O(property length). A
crafted file of a few MB forces minutes to hours of CPU while the photo is opened; the work grows
~10⁶-fold relative to the file size (CWE-407, issue #407).

## What Changes
- Replace the linear `Vec::iter().position()` scan with a `HashMap<Vec<u8>, usize>` for O(1)
  property deduplication lookups
- Add a test that proves many duplicate properties are handled in linear time

## Impact
- Specs: `image-import`
- Code: `lumenark-heif` (`single.rs`)
- Dependencies: none
