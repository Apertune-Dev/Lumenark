# Tasks

- [x] Add a test that crafts a HEIF file with many items sharing many duplicate properties, and see it fail without the fix
- [x] Replace linear `Vec::iter().position()` dedup with `HashMap<Vec<u8>, usize>` in `single.rs`
- [x] Verify the test passes quickly with the fix
- [x] Archive the change with the spec

## Decisions

- A `HashMap<Vec<u8>, usize>` is used alongside the existing `Vec<Vec<u8>>`. The `Vec` preserves
  insertion order for `ipco` serialization; the `HashMap` provides O(1) lookups.
- The property bytes are cloned once per unique property for the `HashMap` key. With at most
  16384 unique properties, this is negligible.

## Proof

- `test_many_duplicate_properties_are_fast` crafts a file with 1024 items and 16320 unique
  properties. Without the fix, deduplication takes 7.5s (quadratic, fails the 1s assertion).
  With the fix, it takes 0.02s (linear, passes).
- `test_deduplication_produces_correct_indices` verifies the output file is valid HEIF.
