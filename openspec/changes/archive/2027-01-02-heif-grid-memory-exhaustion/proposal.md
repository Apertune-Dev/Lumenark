# Memory Exhaustion via Crafted HEIF/AVIF Grid Dimensions

## Why
A crafted HEIF/AVIF file can cause a 1-2 GiB memory allocation from a ~200 KB file by declaring
large grid dimensions that pass the pixel-count check but not a byte-size check (CWE-400, issue
#398). The `grid` function in `photo.rs` bounds only the pixel count (`MOST_PIXELS = 2^28`), not
the byte size of the allocation. `decode_av1` allocates `grid.width × grid.height ×
bytes-per-pixel` after decoding only the first tile.

Files reach this path automatically through the hub shared-files feature, which downloads files
from other members and decodes them for previews and thumbnails.

## What Changes
- Add a `MOST_BYTES` cap (1 GiB) alongside `MOST_PIXELS` in `photo.rs`
- Check the byte size (`width × height × bytes-per-pixel`) before allocating the grid image in
  `decode_av1`
- Tests prove that a crafted grid with huge byte size is rejected before allocation

## Impact
- Specs: `image-import`
- Code: `lumenark-heif` (`photo.rs`)
- Dependencies: none
