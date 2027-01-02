# Design

## The problem
`decode_av1` in `photo.rs` handles AVIF images that are stored as a grid of tiles. The `grid`
function (photo.rs:249-269) reads the grid dimensions from the file and checks only the total
pixel count against `MOST_PIXELS = 2^28` (about 268 million pixels). It does not check the byte
size of the eventual allocation.

After decoding the first tile, `decode_av1` allocates the full grid image with
`DynamicImage::new(grid.width, grid.height, first.image.color())` (photo.rs:228). The allocation
size is `grid.width × grid.height × bytes-per-pixel`, where bytes-per-pixel depends on the color
format of the decoded tile (1 for Luma8, 2 for Luma16, 3 for Rgb8, 4 for Rgba8, 6 for Rgb16, 8 for
Rgba16).

A crafted file with grid width=height=16384 (exactly 2^28 pixels, passing the pixel check) and
16-bit RGBA color would allocate about 2 GiB from a file of roughly 200 KB.

## The fix
Add a `MOST_BYTES` constant (1 GiB) and check the byte size before the allocation in `decode_av1`:

1. After decoding the first tile and before `DynamicImage::new`, compute
   `grid.width × grid.height × bytes_per_pixel` and reject if it exceeds `MOST_BYTES`.

This is the precise check because the actual bytes-per-pixel is known at this point from the
decoded tile's color format.

## Memory limit
`MOST_BYTES = 1 << 30` (1 GiB). This is:
- Large enough for any legitimate photo (a 100 MP photo at 8 bytes per pixel is ~800 MB)
- Small enough to prevent system memory exhaustion
- Consistent with the `MAX_MEMORY` limit used for JPEG XL

## The tests
- `test_grid_with_excessive_byte_size_is_rejected` crafts a grid declaration with dimensions that
  pass the pixel check but exceed the byte-size cap, and verifies that `decode_av1` returns an
  error before allocating.
