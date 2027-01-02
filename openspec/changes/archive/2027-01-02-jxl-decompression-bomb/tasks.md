# Tasks

- [x] Add a test that crafts a JPEG XL with huge declared dimensions, and see it fail while dimensions are unbounded
- [x] Add `MAX_SIDE` dimension check in `jxl.rs` `header()` function
- [x] Add `MAX_MEMORY` size check before output buffer and ICC profile allocations in `ffi.rs`
- [x] Add test for the dimension check
- [x] Archive the change with the spec

## Decisions

- `MAX_SIDE = 65535` matches the TIFF limit and is far beyond any real photograph.
- `MAX_MEMORY = 1 GiB` is large enough for legitimate photos and small enough to prevent system
  memory exhaustion.
- Two layers of defense: dimension check before decoding, allocation size check before allocating.
- A custom `JxlMemoryManager` was attempted but caused SIGSEGV crashes with libjxl 0.11; the
  simpler approach of checking sizes before allocation achieves the same goal without FFI risk.
