# Milestone 3: Address Known Gaps

**Status: proposed**

## Why

The roadmap ([`docs/roadmap.md`](../../../../docs/roadmap.md)) lists 14 known gaps
after M2. This milestone addresses 13 of them (all except Windows/macOS
hand-testing, which requires physical hardware access). The gaps fall into
four categories: quick wins, performance, features, and architecture.

## Gap Inventory & Plan

### Phase 1: Quick Wins (low effort, high impact)

| # | Gap | Fix |
|---|---|---|
| 1 | `file_hash` is a placeholder | Implement BLAKE3 content hashing |
| 2 | Export overwrite: no rename/skip choice | Add overwrite resolution dialog |
| 3 | Export protection: no hard link/symlink detection | Canonicalize + inode comparison on Unix |
| 4 | macOS has no `.app` bundle | Add `bundle` target to cargo-dist config |

### Phase 2: Performance Optimizations

| # | Gap | Current | Target | Fix |
|---|---|---|---|---|
| 5 | 4K preview, 10 layers | 76 ms | < 50 ms | Shader optimization, reduce passes |
| 6 | Histogram CPU, 10 layers | 34 ms, blocks UI | < 10 ms, non-blocking | Move to background thread, optimize sampling |
| 7 | GPU export exposure-only | 160 ms | < 90 ms | Use `uniform_gain` fast-path for export |

### Phase 3: Feature Implementations

| # | Gap | Fix |
|---|---|---|
| 8 | Mask edge smoothing not rendered | Implement blur-based edge smoothing in CPU + GPU |
| 9 | Brush/AI masks: no storage format | Add `BrushStroke` and `AiMask` to `MaskShape` enum |
| 10 | Virtual copies: catalog only, no UI | Add variant selector to app |
| 11 | Panels fixed, not dockable | Integrate `egui_dock` |
| 12 | Only dark theme, no settings, fonts not bundled | Theme system, settings panel, bundle fonts |

### Phase 4: Architecture

| # | Gap | Fix |
|---|---|---|
| 13 | Decoding/export/CPU rendering block UI thread | Apply ADR-006: tokio async, move work to background threads |

### Skipped

| Gap | Reason |
|---|---|
| Windows/macOS hand-testing | Requires physical hardware access |

## Success Criteria

- [ ] All Phase 1 gaps resolved with tests
- [ ] 4K preview with 10 layers renders in < 50 ms on integrated GPU
- [ ] Histogram with 10 layers computes in < 10 ms without blocking UI
- [ ] GPU export of exposure-only edit is faster than CPU export
- [ ] Mask edge smoothing renders on both CPU and GPU
- [ ] Brush and AI masks can be saved and loaded
- [ ] Virtual copies are selectable in the UI
- [ ] Panels are dockable via egui_dock
- [ ] Theme switching works with at least dark + light presets
- [ ] File operations (decode, export) do not block the UI thread
- [ ] `cargo clippy -- -D warnings` passes
- [ ] `cargo test --workspace` passes

## Out of Scope

- New adjustment types (contrast, curves, etc.) — M4+
- Layers UI and mask painting tools — M4
- RAW file support — future milestone
- AI provider integrations — future milestone
- MCP server — future milestone
