# Tasks

- [x] 1. Add a test that an oversized plugin file is refused, and see it fail while there is no size limit
- [x] 2. Refuse files larger than 8 MiB in `Plugin::new`, with the new error `TooLarge`
- [x] 3. Add a test that compilation past the deadline stops with `TooSlow`, and see it fail while compilation has no deadline
- [x] 4. Compile on a worker thread with a deadline of 10 seconds in `runtime.rs`
- [x] 5. Show the new error in the app, in English and German, with a test of the mapping
- [x] 6. Document the limits for authors in `docs/plugins.md`
- [x] 7. Archive the change with the spec

## Decisions

- `MAX_WASM_SIZE = 8 MiB` is far beyond any real plugin (the examples are KiB, an embedded 3D LUT
  about 3 MB) and an order of magnitude below the 64 MiB that services read.
- `COMPILE_TIMEOUT = 10 s` matches the 10 seconds that the spec allows a run.
- A compilation past the deadline is reported as `TooSlow`, the same error as a run past its
  deadline, and is cached in the plugin so that later uses fail at once.
- The worker thread of a timed-out compilation keeps running until it finishes; its result is
  dropped. This is bounded by the size limit and happens at most once per plugin and session, and is
  listed in the known gaps of `docs/roadmap.md`.
