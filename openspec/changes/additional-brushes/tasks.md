# Tasks: Additional Brushes

## 1. Decisions and format
- [ ] ADR for what the brush stores, and the next edit graph version, with an upgrade test that leaves existing masks untouched

## 2. Similarity brush
- [ ] New mask shape in `lumenark-core` with strokes, sampled colors, tolerance, and smoothness
- [ ] Per-pixel evaluation from the unedited photo on CPU and GPU, compared by a test
- [ ] Sampling of the colors while painting; tolerance, smoothness, and colors editable afterwards
- [ ] Brush type choice and Alt to erase in the app

## 3. Texts and checks
- [ ] User-facing text in `crates/lumenark-app/src/locales/en.ftl` and `de.ftl`
- [ ] `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --all-targets`, `python3 scripts/check_docs.py`
- [ ] The scenarios of the delta spec tried by hand

## Notes

- The similarity brush selects only within the painted area. A brush that grows to
  connected similar pixels beyond the stroke is out of scope (see `design.md`).
- It is computed from the unedited photo, so edits below the layer never move what it
  selects, as with the range masks.
- The [edge-aware brush](../archive/2027-01-01-edge-aware-brush/tasks.md) is finished. The
  choice of the brush in the app, **Round** and **Edge-aware**, gets a third one.
