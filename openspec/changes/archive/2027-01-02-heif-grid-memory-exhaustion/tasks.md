# Tasks

- [x] Add a test that crafts a HEIF/AVIF grid with dimensions passing the pixel check but exceeding a safe byte size, and see it fail while byte size is unbounded
- [x] Add `MOST_BYTES` constant and byte-size check in `decode_av1` before `DynamicImage::new`
- [x] Add test for the byte-size check
- [x] Archive the change with the spec

## Decisions

- `MOST_BYTES = 1 GiB` (1 << 30) matches the `MAX_MEMORY` limit used for JPEG XL and is large
  enough for legitimate photos while preventing memory exhaustion.
- The check is placed in `decode_av1` where the actual bytes-per-pixel is known from the decoded
  first tile, making it precise rather than relying on a worst-case estimate.
- The byte-size check is extracted into a `check_grid_bytes` helper function for testability,
  following the pattern of `check_dimensions` in the JPEG XL fix.
