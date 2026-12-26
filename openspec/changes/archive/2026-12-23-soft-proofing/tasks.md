# Tasks: Soft Proofing and Table-Based ICC Profiles

- [x] Accept table-based (LUT) ICC profiles as screen profiles in `Profile::read()`
- [x] Add `ProofTransform` struct in `profile.rs` (linear → printer → linear via moxcms)
- [x] Add gamut detection to the proof transform
- [x] Add soft proof settings to `Settings` (enabled, profile path, intent, gamut warning)
- [x] Integrate proof transform into the renderer preview path
- [x] Add soft proof UI toggle + profile picker + intent selector in Settings panel
- [x] Add gamut warning highlighting option
- [x] Remove soft proofing gap from roadmap
- [x] Tests: proof transform round-trip, gamut detection, table-based profile reading

## Deferred

- [ ] GPU-accelerated proof transform (currently CPU-only when proof is active)
- [ ] Soft proof toggle button in the Develop toolbar (currently in Settings panel)
- [ ] Soft proofing in Library loupe/compare views
- [ ] Absolute colorimetric and saturation rendering intents

## Archived

What is still missing is listed under the known gaps in [`docs/roadmap.md`](../../../../docs/roadmap.md). Checks by hand are in [`docs/release-checklist.md`](../../../../docs/release-checklist.md).
