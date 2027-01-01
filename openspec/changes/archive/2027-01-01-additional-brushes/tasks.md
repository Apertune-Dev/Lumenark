# Tasks: Additional Brushes

## 1. Decisions and format
- [x] ADR for what the brush stores, and the next edit graph version, with an upgrade test that leaves existing masks untouched

## 2. Similarity brush
- [x] New mask shape in `lumenark-core` with strokes, sampled colors, tolerance, and smoothness
- [x] Per-pixel evaluation from the unedited photo on CPU and GPU, compared by a test
- [x] Sampling of the colors while painting; tolerance, smoothness, and colors editable afterwards
- [x] Brush type choice and Alt to erase in the app

## 3. Texts and checks
- [x] User-facing text in `crates/lumenark-app/src/locales/en.ftl` and `de.ftl`
- [x] `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --all-targets`, `python3 scripts/check_docs.py`
- [x] The scenarios of the delta spec tried by hand

## Notes

- The similarity brush selects only within the painted area. A brush that grows to
  connected similar pixels beyond the stroke is out of scope (see `design.md`).
- It is computed from the unedited photo, so edits below the layer never move what it
  selects, as with the range masks.
- The [edge-aware brush](../2027-01-01-edge-aware-brush/tasks.md) is finished. The
  choice of the brush in the app, **Round** and **Edge-aware**, got a third one, **Similarity**.
- The first version of the requirement sampled all colors under the stroke. Then a stroke over a red jacket and a grey wall would
  select both, against its own scenario. So a stroke takes the color where it starts, as the edge-aware brush
  starts on one side of an edge.
- A stroke on another color gets a component of its own, because colors count for all strokes of a component (ADR-069).
- Erasing goes by the color where the stroke starts, too, and changes the whole mask, as with the edge-aware brush. It uses the
  tolerance of the component that it erases in, so that it takes back what the same stroke painted.
- Names and hints of both brushes were wrong in languages that did not know them yet: an edge-aware brush was an AI sky in French.
  A test now finds missing entries in lists of all shipped languages.
