# Tasks: Milestone 3 — Address Known Gaps

## Phase 1: Quick Wins ✅ COMPLETE

### 1.1 BLAKE3 Content Hashing ✅
- [x] Add `blake3` to workspace dependencies
- [x] Add `compute_file_hash()` function to `lumenark-core`
- [x] Update `services/import.rs` to compute hash during import
- [x] Add tests: same content → same hash, different content → different hash
- [x] Add `Io` variant to `ServiceError`

### 1.2 Export Overwrite Resolution ✅
- [x] Add `OverwritePolicy` enum (Error/Rename/Skip/Overwrite) to `services/export.rs`
- [x] Add `export_image_with_policy()` function
- [x] Implement auto-rename logic (`_1`, `_2` suffixes)
- [x] Add `DestinationExists` error variant
- [x] Default `export_image` uses `Overwrite` (originals still protected)
- [x] Update app.rs caller for new `Result<PathBuf, _>` return type

### 1.3 Hard Link & Symlink Detection ✅
- [x] Add `same_file()` using inode comparison (Unix) / file index (Windows)
- [x] Update `is_original()` to use `same_file()`
- [x] Canonicalization + inode comparison covers symlinks and hard links

### 1.4 macOS .app Bundle ✅
- [x] Add `mac-pkg-config` to cargo-dist config in `Cargo.toml`
- [x] Add `msi` installer for Windows

## Phase 2: Performance

### 2.3 GPU Export Fast-Path ✅
- [x] Route uniform-gain exports through CPU (faster than GPU round-trip)
- [x] `render_full()` checks `plan.uniform_gain().is_some()` before GPU path

### 2.1 4K Preview Optimization ⬜
- [ ] Profile GPU shader passes to identify bottleneck
- [ ] Optimize `combine.wgsl` shader
- [ ] Target: < 50 ms for 10 layers at 3840×2560

### 2.2 Histogram CPU Optimization ⬜
- [ ] Move histogram computation to background thread
- [ ] Implement sampled histogram (downscale then scale counts)
- [ ] Target: < 10 ms, non-blocking

## Phase 3: Features

### 3.2 Brush & AI Mask Storage ✅
- [x] Add `BrushStroke` struct to `lumenark-core/src/mask.rs`
- [x] Add `Brush`, `AiSubject`, `AiSky` variants to `MaskShape`
- [x] Update CPU mask renderer: new variants return 0.0 (no effect until M4)
- [x] Update GPU params: new variants use shape 255 (shader returns 0.0)
- [x] Update WGSL shader: explicit `case 3u` for color range, `default` returns 0.0

### 3.1 Mask Edge Smoothing ⬜
- [ ] Implement CPU Gaussian blur for mask alpha
- [ ] Implement GPU two-pass blur shader

### 3.3 Virtual Copies UI ⬜
- [ ] Add variant selector to app toolbar

### 3.4 Dockable Panels ⬜
- [ ] Add `egui_dock` dependency
- [ ] Restructure app layout using `DockArea`

### 3.5 Theme System & Settings ⬜
- [ ] Add light theme preset
- [ ] Create settings panel

## Phase 4: Async Architecture ⬜
- [ ] Add `tokio` to app dependencies
- [ ] Move `decode_image` to `spawn_blocking`
- [ ] Move `export_image` to background task

## Verification ✅
- [x] `cargo clippy --workspace --all-targets -- -D warnings` passes
- [x] `cargo test --workspace` passes (113 tests)
- [x] `cargo fmt --all` is clean
- [x] `cargo build --release --workspace` succeeds
