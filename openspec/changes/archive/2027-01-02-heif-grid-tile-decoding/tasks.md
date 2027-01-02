# Tasks

- [x] Extract the grid assembly of `decode_av1` into an `assemble_grid` helper that takes the tile decoder as a closure, without changing behavior
- [x] Add tests that count decoder runs: repeated references to one tile must decode it once, and a grid over the tile cap must fail before any decode; see them fail without the fix
- [x] Decode each unique tile only once, and refuse grids with more than `MOST_TILES` cells before any decode
- [x] Run the four checks of AGENTS.md
- [x] Archive the change with the spec

## Decisions

- `MOST_TILES = 4096` matches `MOST_ITEMS` in `container.rs`: a file cannot reference more
  distinct tiles than it has items, and no camera writes more tiles than that.
- The cap refuses the grid before any tile is decoded, so a crafted file cannot make the decoder
  run at all.
- Deduplication groups cells by tile id instead of caching decoded images, so a repeated tile is
  never cloned; it is decoded once and pasted into each of its cells, and only one decoded tile
  is in memory at a time, as before.
- The HEIC path is left to the system decoder, which receives the grid as one file.

## Proof

- The three security tests fail without the fix, verified by running them after the
  behavior-preserving extraction and before the fix: the decoder ran 4 times instead of 1 and of
  2, and the grid with 4225 tiles decoded successfully instead of failing. With the fix, all 16
  tests of the crate pass.
- End to end with real libheif decoding, with crafted files made from a 64×64 AVIF of ffmpeg and
  a script (not committed): a grid of 64×64 cells that all refer to one tile decoded in 891 ms
  without the fix (4096 decoder runs) and in 48 ms with it (one run, same image). A grid of 65×65
  cells was accepted in 908 ms without the fix and is refused in 9 µs with it. The attack of the
  issue, a grid of 256×256 cells in a 131 KB file, decoded for 14 s without the fix (65,536
  decoder runs) and is refused in 79 µs with it. A normal AVIF opens in both.
- `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo test --workspace --all-targets` (about 2600 tests), and `python3 scripts/check_docs.py`
  pass on the branch. One run of the workspace tests segfaulted in `lumenark-image` while another
  session was building and running the app on the same machine; a re-run passed, and
  `cargo test -p lumenark-image --lib` passes on its own.
