# Milestone 1: Minimal Viable Pipeline

## Why

Before building any complex feature, we need to prove the entire architecture
works end-to-end with the simplest possible vertical slice. This milestone
establishes patterns, validates technology choices, and creates a foundation
that all future work builds on.

## What

A minimal but complete pipeline:

```
JPEG file → Import → Catalog → Display → Exposure adjustment → Export JPEG
```

This touches every architectural layer:
- File I/O and format decoding
- SQLite catalog storage
- GPU image pipeline (wgpu)
- egui desktop UI
- Non-destructive edit graph
- Export pipeline

## Scope

### IN SCOPE
- Import a single JPEG file from disk
- Store image reference + metadata in SQLite catalog
- Display the image in an egui window
- Apply ONE adjustment: exposure slider (-2.0 to +2.0 EV)
- Store the adjustment in the edit graph (non-destructive)
- Export the edited image as a new JPEG
- Basic error handling and logging

### OUT OF SCOPE (future milestones)
- RAW file support
- Multiple images / library management
- Layers, masks, or any other adjustments
- GPU compute shaders (use simple CPU processing for M1, GPU in M2)
- AI features
- MCP server
- Camera import / tethering
- Presets, collections, tags
- Themes, focus mode, keyboard shortcuts

## Architecture Validation

This milestone validates these architectural decisions:

| Decision | ADR | Validated by |
|---|---|---|
| Rust workspace with separate crates | ADR-001 | Crates compile and link correctly |
| SQLite via rusqlite for catalog | ADR-002 | Image metadata persists across restarts |
| egui/eframe for UI | ADR-003 | Window opens, image displays, slider works |
| wgpu for image pipeline | ADR-004 | Image texture renders (basic blit, no compute yet) |
| Non-destructive edit graph | ADR-005 | Original file unchanged after edit + export |
| tokio for async | ADR-006 | Import/export run without blocking UI |

## Success Criteria

- [ ] `cargo build` succeeds for the entire workspace
- [ ] `cargo test` passes (unit tests for each crate)
- [ ] Application window opens on Linux, macOS, and Windows
- [ ] User can select a JPEG file via native file dialog
- [ ] Image displays in the canvas area
- [ ] Exposure slider adjusts the preview in real-time
- [ ] Original JPEG file is byte-identical after editing
- [ ] Exported JPEG reflects the exposure adjustment
- [ ] Catalog persists image reference and edit settings across restarts
- [ ] No panics, no `unwrap()` in non-test code
- [ ] `cargo clippy -- -D warnings` passes
- [ ] `cargo fmt` is clean

## Dependencies (approved)

All dependencies are pre-approved in `docs/dependencies.md`. For M1, you need:

| Crate | Version | Purpose |
|---|---|---|
| `egui` / `eframe` | latest | UI framework |
| `rfd` | latest | Native file dialogs |
| `image` | latest | JPEG decode/encode |
| `rusqlite` | latest (bundled) | Catalog database |
| `serde` + `serde_json` | latest | Edit graph serialization |
| `tokio` | latest | Async runtime |
| `tracing` + `tracing-subscriber` | latest | Logging |
| `thiserror` | latest | Error types |
| `anyhow` | latest | App-level errors |
| `wgpu` | latest | GPU texture rendering |
| `directories` | latest | Config/data paths |
| `uuid` | latest | Image IDs |
| `chrono` | latest | Timestamps |

## Definition of Done

1. All success criteria met
2. All tasks in `tasks.md` checked off
3. Code reviewed against `AGENTS.md` conventions
4. ADRs updated if any decision changed during implementation
5. `docs/dependencies.md` updated if any dependency version changed
