# Decompression Bomb in JPEG XL Decoder via Unbounded Dimension-Driven Allocation

## Why
A crafted JPEG XL file of a few kilobytes declaring very large dimensions causes an allocation of
attacker-chosen size, up to gigabytes or more. `decode()` in `ffi.rs` hands file bytes to libjxl,
which computes the required output buffer size from the width/height declared inside the file via
`JxlDecoderImageOutBufferSize`. The code then allocates `vec![0_u8; size]` with no upper bound on
size or dimensions. The only caller, `jxl::decode`, parses the header with jxl-oxide but never
bounds width/height, and its size consistency check runs only after the allocation. The decoder is
created with a null memory manager, so no library-level memory cap is set either (CWE-409, issue
#402).

Files reach this path automatically through the hub shared-files feature, which downloads files
from other members and decodes them for previews and thumbnails.

## What Changes
- The header parser in `jxl.rs` rejects images whose width or height exceeds a safe maximum before
  any pixel decoding is attempted
- The FFI decoder in `ffi.rs` is created with a memory manager that caps total allocations, so
  even a dimension check bypass cannot exhaust system memory
- Tests prove that a crafted file with huge declared dimensions is rejected before allocation

## Impact
- Specs: `image-import`
- Code: `lumenark-image` (`jxl.rs`, `jxl/ffi.rs`)
- Dependencies: none
