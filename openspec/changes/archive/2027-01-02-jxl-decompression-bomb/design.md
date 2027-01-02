# Design

## The problem
`ffi::decode` calls `JxlDecoderImageOutBufferSize` to learn the output buffer size, which libjxl
computes from the width and height declared inside the file. It then allocates `vec![0_u8; size]`
with no upper bound. A crafted file of a few kilobytes (e.g. a solid-color image) can declare
dimensions like 100000x100000, causing a multi-gigabyte allocation. A failed allocation aborts the
process; a large successful allocation exhausts system memory.

The header is parsed earlier by `jxl-oxide` in `jxl::header`, which reads `header.size.width` and
`header.size.height` but never bounds them. The size consistency check in `jxl::decode` (via
`expand`) runs only after the allocation has already happened.

The decoder is created with `JxlDecoderCreate(null())`, which selects the default allocator with no
memory cap.

## The fix
Two layers of defense:

1. **Dimension bound in `jxl.rs`**: The `header()` function rejects images whose width or height
   exceeds `MAX_SIDE` (65535, matching the practical limit of most image formats and well beyond
   any real photograph). This happens before `ffi::decode` is called, so the allocation never
   occurs.

2. **Allocation size check in `ffi.rs`**: Before allocating the output buffer, the size returned
   by `JxlDecoderImageOutBufferSize` is checked against `MAX_MEMORY` (1 GiB). The ICC profile size
   is also checked. This catches cases where the dimension check is bypassed or where libjxl
   reports an unexpectedly large buffer size.

## Dimension limit
`MAX_SIDE = 65535` (2^16 - 1). This is:
- Far beyond any real photograph (the largest camera sensors are ~150 MP, e.g. 16000x9000)
- Consistent with limits in other formats (WebP uses 16383, TIFF uses 65535)
- Small enough that width * height * 4 bytes stays well under the memory cap for reasonable
  channel counts

At 65535x65535 with 4 channels, the pixel buffer would be ~17 GB, which exceeds the memory cap.
The dimension check and memory cap work together: the dimension check catches the obvious case,
and the memory cap catches edge cases.

## Memory limit
`MAX_MEMORY = 1 << 30` (1 GiB). This is:
- Large enough for any legitimate photo (a 100 MP photo at 4 channels is ~400 MB)
- Small enough to prevent system memory exhaustion
- Enforced by checking the size before allocation, covering both the output buffer and the ICC
  profile

## The tests
- `test_huge_dimensions_are_rejected` verifies that `check_dimensions` rejects dimensions above
  `MAX_SIDE` and accepts dimensions at or below it.
