# Tasks: Additional Brushes

## 1. Decisions and format
- [ ] ADR for where the two brushes store input and result, and for the edit graph version 24, with an upgrade test that leaves existing masks untouched

## 2. Edge-aware brush
- [ ] Region growing in `lumenark-services` over the unedited photo: seeds from the stroke, no growth across changes stronger than the setting, none beyond the round brush area
- [ ] New mask shape in `lumenark-core` with strokes, settings, and the stored region; rendering on CPU and GPU from the stored region, compared by a test
- [ ] Settings for edge strength and softness, and re-computation of a finished component when they change
- [ ] Brush type choice, settings, cursor, and Alt to erase in the mask tools of the app
- [ ] Layer templates compute the region again in the other photo; XMP sidecars and copies carry the new shape

## 3. Similarity brush
- [ ] New mask shape in `lumenark-core` with strokes, sampled colors, tolerance, and smoothness
- [ ] Per-pixel evaluation from the unedited photo on CPU and GPU, compared by a test
- [ ] Sampling of the colors while painting; tolerance, smoothness, and colors editable afterwards
- [ ] Brush type choice and Alt to erase in the app

## 4. Texts and checks
- [ ] User-facing text in `crates/lumenark-app/src/locales/en.ftl` and `de.ftl`
- [ ] `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --all-targets`, `python3 scripts/check_docs.py`
- [ ] The scenarios of the delta spec tried by hand

## Notes

- The similarity brush selects only within the painted area. A brush that grows to
  connected similar pixels beyond the stroke is out of scope (see `design.md`).
- The edge-aware region never grows beyond the area of the round brush; it is that
  area cut along strong edges.
- Changing the edge settings of a finished component computes its region again from
  the stored stroke, like moving the marked area of a subject mask searches again.
  Pressure settings stay as in ADR-044: they do not change finished strokes.
- Both brushes are computed from the unedited photo, so edits below the layer never
  move what they select, as with the range masks.
