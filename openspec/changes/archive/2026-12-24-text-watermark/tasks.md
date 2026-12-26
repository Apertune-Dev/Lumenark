# Tasks: Text Watermark

- [x] Bundle Roboto-Regular.ttf (Apache-2.0) + license in `assets/fonts/`
- [x] Create OpenSpec change (proposal, design, tasks, spec delta)
- [x] Add `ab_glyph` to workspace deps + `docs/dependencies.md`
- [x] Add `WatermarkConfig`, `WatermarkPosition`, `WatermarkColor` to lumenark-core (serde)
- [x] Implement `apply_watermark()` in `lumenark-image/src/watermark.rs` (ab_glyph rasterize + alpha blend on LinearImage)
- [x] Add `watermark: Option<WatermarkConfig>` to `ExportJob`, applied after sharpening before encode
- [x] Pass watermark through `export_photos` (mass export)
- [x] App: parse project watermark JSON (`current_project_watermark()`), pass to single + mass export
- [x] Project settings dialog: structured watermark editing (text, position, scale, opacity, color)
- [x] Tests: config serde round-trip (core), rendering coverage/position/opacity/color (image)
- [x] Update roadmap + dependencies + export spec delta

## Deferred

- [ ] Image watermarks (logo overlay)
- [ ] Custom offset beyond the 9-grid
- [ ] Font selection (system fonts via fontdb)
- [x] ~~Global (non-project) watermark~~ — implemented in the `global-watermark` change
- [ ] Watermark preview in the Develop canvas
- [ ] Multi-line text

## Archived

What is still missing is listed under the known gaps in [`docs/roadmap.md`](../../../../docs/roadmap.md). Checks by hand are in [`docs/release-checklist.md`](../../../../docs/release-checklist.md).
