# Tasks: Milestone 1 — Minimal Viable Pipeline

**Status: ✅ COMPLETE** — All phases implemented, tested, and verified.

## Phase 1: Workspace Setup ✅

- [x] Create root `Cargo.toml` with workspace members
- [x] Create `crates/apertune-core/` with `Cargo.toml` and `src/lib.rs`
- [x] Create `crates/apertune-catalog/` with `Cargo.toml` and `src/lib.rs`
- [x] Create `crates/apertune-image/` with `Cargo.toml` and `src/lib.rs`
- [x] Create `crates/apertune-app/` with `Cargo.toml` and `src/main.rs`
- [x] Verify `cargo build` succeeds for empty workspace
- [x] Verify `cargo clippy -- -D warnings` passes

## Phase 2: Core Types (apertune-core) ✅

- [x] Define `ImageId` (UUID newtype) and `LayerId` types
- [x] Define `ImageRef` struct with all fields from design.md
- [x] Define `EditGraph`, `Layer`, `LayerType` (Exposure only) types
- [x] Implement `Serialize`/`Deserialize` for all types
- [x] Write unit test: EditGraph JSON round-trip
- [x] Write unit test: ImageRef serialization
- [x] Add `thiserror` error types for core operations

**Tests: 13 passed**

## Phase 3: Catalog (apertune-catalog) ✅

- [x] Create SQLite schema (images table, schema_version table)
- [x] Implement `Catalog::create(path)` — creates new catalog file
- [x] Implement `Catalog::open(path)` — opens existing catalog
- [x] Implement `Catalog::insert_image(&ImageRef)`
- [x] Implement `Catalog::get_image(id) -> (ImageRef, EditGraph)`
- [x] Implement `Catalog::list_images() -> Vec<ImageRef>`
- [x] Implement `Catalog::update_edit_graph(id, &EditGraph)`
- [x] Implement `Catalog::delete_image(id)`
- [x] Implement `Catalog::find_by_path(path)`
- [x] Implement `Catalog::in_memory()` for testing
- [x] Write integration test: create, insert, read back
- [x] Write integration test: update edit graph, verify persistence
- [x] Write integration test: open non-existent catalog returns error
- [x] Write integration test: persistence across open/close

**Tests: 13 passed**

## Phase 4: Image Processing (apertune-image) ✅

- [x] Implement `decode_image(path) -> RgbaImage` using `image` crate
- [x] Implement `image_dimensions(path) -> (u32, u32)`
- [x] Implement `apply_exposure(image, ev)` — CPU-based pixel math
- [x] Implement `apply_edit_graph(image, graph)` — convenience wrapper
- [x] Implement `encode_image(image, path, quality)` — JPEG/PNG
- [x] Write unit test: exposure math (0 EV = identity, +1 EV = 2x)
- [x] Write unit test: exposure clamping (values don't exceed 255)
- [x] Write unit test: alpha channel preserved
- [x] Write integration test: decode → process → encode round-trip
- [x] Write integration test: JPEG quality affects file size
- [x] Add `thiserror` error types (DecodeError, EncodeError)

**Tests: 21 passed**

## Phase 5: Desktop App (apertune-app) ✅

- [x] Set up `eframe` window with basic app structure
- [x] Implement toolbar with "Open…" button using `rfd` file dialog
- [x] Implement image canvas widget (display `egui::TextureHandle`)
- [x] Implement exposure slider panel (range -2.0 to +2.0, step 0.01)
- [x] Implement "Export…" button with file save dialog
- [x] Implement status bar showing catalog state
- [x] Wire up: Open → decode → display → catalog insert
- [x] Wire up: Slider change → apply exposure → update preview → save to catalog
- [x] Wire up: Export → apply full edit graph → encode → save file
- [x] Add `tracing` logging throughout
- [x] Handle errors gracefully (no panics, show in status bar)
- [x] Canvas: zoom with scroll wheel, pan with drag, double-click reset

## Phase 6: Integration & Polish ✅

- [x] `cargo build --workspace` — succeeds with 0 warnings
- [x] `cargo build --release --workspace` — succeeds
- [x] `cargo clippy --workspace --all-targets -- -D warnings` — clean
- [x] `cargo fmt --all` — clean
- [x] `cargo test --workspace` — 47 tests pass, 0 fail
- [x] Verified original file is never modified (non-destructive)

## Summary

| Metric | Value |
|---|---|
| Crates | 4 (core, catalog, image, app) |
| Source files | 16 Rust files |
| Tests | 47 passing |
| Clippy warnings | 0 (with `-D warnings`) |
| Build warnings | 0 |
| Lines of code | ~2,500 (excluding tests) |

## Deviations from Design

1. **CPU-based processing for M1** — as planned, GPU compute shaders deferred to M2
2. **Single exposure layer** — M1 keeps one exposure layer and updates it in place,
   rather than stacking multiple layers. Full layer stack arrives in M4.
3. **Simple file hash** — uses `path:width:height` string instead of BLAKE3.
   Proper hashing arrives with duplicate detection in a later milestone.
4. **No async I/O** — tokio was removed from M1 dependencies as all operations
   are fast enough to be synchronous. Will be added when needed for import/export
   queues and AI operations.

## Next Milestone

**M2: GPU Compute Pipeline** — migrate image processing from CPU to wgpu
compute shaders, add support for NVIDIA/AMD/Intel/Apple Silicon.
