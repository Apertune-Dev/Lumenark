# Design

## The problem
`decode_av1` in `photo.rs` handles AVIF images that are stored as a grid of tiles. The `grid`
function reads the grid dimensions from the file; columns and rows are a byte each plus one, so a
grid can have up to 256 × 256 = 65,536 cells. The tile loop decodes every tile with a full AV1
decoder run (`single_picture` plus `libheif::decode_av1`) before the visible-area check.

`references_from` in `container.rs` does not deduplicate, and `references` has no cap on
reference counts, so all 65,536 `dimg` references of a grid can name the same item id. A crafted
file of about 128 KB of `iref` data then makes the app run 65,535 full decode cycles of one tile
while the file is being opened (issue #399).

Distinct tiles are already bounded by `MOST_ITEMS = 4096` in `container.rs`, because every
referenced id must exist as an item. The unbounded factor is the number of cells that refer to
the same tile.

## The fix
Two changes in `photo.rs`, both in the grid assembly, which is extracted into an `assemble_grid`
helper that takes the tile decoder as a closure so that tests can count decoder runs:

1. **Deduplicate decoding.** Group the cells by the tile id they refer to, and decode each unique
   tile once. Its decoded image is pasted into every cell that refers to it. The result is
   identical, because a repeated id always decodes to the same image. Pasting stays bounded by
   the visible area of the grid, which `MOST_PIXELS` already limits.
2. **Cap the tiles.** Refuse a grid with more than `MOST_TILES = 4096` cells as damaged, before
   any tile is decoded. This bounds the number of decoder runs per image by 4096 even when all
   tiles are distinct, and refuses the crafted 256 × 256 file of the issue outright.

`MOST_TILES = 4096` matches `MOST_ITEMS` ("more than any camera writes"): a file cannot reference
more distinct tiles than it has items, and 4096 cells (64 × 64) with the pixel cap of `MOST_PIXELS`
mean tiles of at least 256 × 256 pixels on average, which no camera exceeds.

The HEIC path is not changed: there the system decoder receives the grid as one file and handles
the tiles itself.

## The tests
The helper takes `decode` as a closure, so tests count how often the decoder runs:

- A grid whose cells all refer to one tile decodes that tile exactly once, and the assembled
  image is correct. Without the fix, the decoder runs once per cell.
- A grid with more than `MOST_TILES` cells fails as damaged, and the decoder never runs. Without
  the fix, it decodes.
- Grids with distinct tiles still decode each tile once, and a tile with wrong dimensions or
  color still fails as damaged.
