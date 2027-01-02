# Design

## The problem
`single_picture` in `single.rs` builds a single-picture HEIF file from a multi-picture one. For
each property of each item, it deduplicates against a growing `Vec<Vec<u8>>` using
`properties.iter().position(|other| *other == property)`. This is a linear scan with full `Vec<u8>`
equality comparison for every property lookup.

The container parser caps are: 4096 items (`MOST_ITEMS`), 255 properties per item (u8 count in
`ipma`), and 16384 distinct properties (`MOST_PROPERTIES`). In the worst case, this means
~4096 × 255 = ~1M property lookups, each scanning up to 16384 entries with byte-by-byte
comparison: ~1.7×10¹⁰ comparisons. A crafted file of a few MB can force minutes to hours of CPU.

## The fix
Use a `HashMap<Vec<u8>, usize>` alongside the `Vec<Vec<u8>>` to map each unique property to its
index. Lookups become O(1) average instead of O(n). The `Vec` is still needed to maintain
insertion order for the final `ipco` box serialization.

The clone of the property bytes for the `HashMap` key happens only once per unique property (at
most 16384 times), which is negligible compared to the quadratic scan it replaces.

## The test
A test crafts a HEIF file with many items each referencing many duplicate properties and verifies
that `single_picture` completes quickly. Without the fix, the same input takes quadratically
longer.
