# Tasks: Milestone 1 — Minimal Viable Pipeline

## Phase 1: Workspace Setup

- [ ] Create root `Cargo.toml` with workspace members
- [ ] Create `crates/apertune-core/` with `Cargo.toml` and `src/lib.rs`
- [ ] Create `crates/apertune-catalog/` with `Cargo.toml` and `src/lib.rs`
- [ ] Create `crates/apertune-image/` with `Cargo.toml` and `src/lib.rs`
- [ ] Create `crates/apertune-app/` with `Cargo.toml` and `src/main.rs`
- [ ] Verify `cargo build` succeeds for empty workspace
- [ ] Set up `rustfmt.toml` and verify `cargo fmt` works
- [ ] Verify `cargo clippy -- -D warnings` passes on empty workspace

## Phase 2: Core Types (apertune-core)

- [ ] Define `ImageId` (UUID newtype) and `LayerId` types
- [ ] Define `ImageRef` struct with all fields from design.md
- [ ] Define `EditGraph`, `Layer`, `LayerType` (Exposure only) types
- [ ] Implement `Serialize`/`Deserialize` for all types
- [ ] Write unit test: EditGraph JSON round-trip
- [ ] Write unit test: ImageRef serialization
- [ ] Add `thiserror` error types for core operations

## Phase 3: Catalog (apertune-catalog)

- [ ] Create SQLite schema (images table, schema_version table)
- [ ] Implement `Catalog::create(path)` — creates new catalog file
- [ ] Implement `Catalog::open(path)` — opens existing catalog
- [ ] Implement `Catalog::insert_image(&ImageRef, &EditGraph)`
- [ ] Implement `Catalog::get_image(id) -> Option<(ImageRef, EditGraph)>`
- [ ] Implement `Catalog::list_images() -> Vec<ImageRef>`
- [ ] Implement `Catalog::update_edit_graph(id, &EditGraph)`
- [ ] Write integration test: create, insert, read back
- [ ] Write integration test: update edit graph, verify persistence
- [ ] Write integration test: open non-existent catalog returns error

## Phase 4: Image Processing (apertune-image)

- [ ] Implement `decode_jpeg(path) -> Result<RgbaImage>` using `image` crate
- [ ] Implement `apply_exposure(image: &RgbaImage, ev: f32) -> RgbaImage`
- [ ] Implement `encode_jpeg(image: &RgbaImage, path, quality) -> Result<()>`
- [ ] Write unit test: exposure math (0 EV = identity, +1 EV = 2x brightness)
- [ ] Write unit test: exposure clamping (values don't exceed 255)
- [ ] Write integration test: decode → process → encode round-trip
- [ ] Add `thiserror` error types (DecodeError, EncodeError, ProcessError)

## Phase 5: Desktop App (apertune-app)

- [ ] Set up `eframe` window with basic app structure
- [ ] Implement toolbar with "Open…" button using `rfd` file dialog
- [ ] Implement image canvas widget (display `egui::TextureHandle`)
- [ ] Implement exposure slider panel (range -2.0 to +2.0, step 0.01)
- [ ] Implement "Export…" button with file save dialog
- [ ] Implement status bar showing catalog state
- [ ] Wire up: Open → decode → display → catalog insert
- [ ] Wire up: Slider change → apply exposure → update preview → save to catalog
- [ ] Wire up: Export → apply full edit graph → encode → save file
- [ ] Add `tracing` logging throughout
- [ ] Handle errors gracefully (no panics, show in status bar)

## Phase 6: Integration & Polish

- [ ] Test full workflow: open JPEG → adjust exposure → export → verify output
- [ ] Test persistence: close app → reopen → verify edit graph restored
- [ ] Test error cases: invalid file, missing file, corrupt catalog
- [ ] Verify original file is byte-identical after all operations
- [ ] Run `cargo clippy -- -D warnings` — fix all issues
- [ ] Run `cargo fmt` — ensure clean
- [ ] Run `cargo test` — all tests pass
- [ ] Test on Linux (primary development platform)
- [ ] Test on macOS (if available)
- [ ] Test on Windows (if available)
- [ ] Update `docs/dependencies.md` with actual versions used
- [ ] Update ADRs if any decisions changed during implementation

## Phase 7: Documentation

- [ ] Add README section: "Building M1" with build instructions
- [ ] Document any deviations from the design in this file
- [ ] Create `CHANGELOG.md` entry for M1
