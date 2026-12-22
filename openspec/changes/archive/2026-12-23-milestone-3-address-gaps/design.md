# Design: Milestone 3 — Address Known Gaps

## Phase 1: Quick Wins

### 1.1 BLAKE3 Content Hashing

**File:** `crates/lumenark-core/src/image_ref.rs`

Replace the placeholder `file_hash` (currently `path:width:height` string) with
a real BLAKE3 hash of the file contents.

```rust
// Add to Cargo.toml: blake3 = "1"

pub fn compute_file_hash(path: &Path) -> Result<String, std::io::Error> {
    let mut hasher = blake3::Hasher::new();
    let mut file = std::fs::File::open(path)?;
    std::io::copy(&mut file, &mut hasher)?;
    Ok(hasher.finalize().to_hex().to_string())
}
```

Update `ImageRef::new()` to accept the computed hash. Update import flow in
`services/import.rs` to compute the hash during import.

### 1.2 Export Overwrite Resolution

**File:** `crates/lumenark-services/src/export.rs`

Add an `OverwritePolicy` enum:

```rust
pub enum OverwritePolicy {
    Ask,           // Show dialog (default)
    Rename,        // Auto-rename with _1, _2 suffix
    Skip,          // Skip existing files
    Overwrite,     // Overwrite (only for non-originals)
}
```

The app layer shows a dialog when `Ask` is used and the file exists.

### 1.3 Hard Link & Symlink Detection

**File:** `crates/lumenark-services/src/export.rs`

On Unix, compare inode numbers using `std::os::unix::fs::MetadataExt`:

```rust
#[cfg(unix)]
fn same_file(a: &Path, b: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    match (a.metadata(), b.metadata()) {
        (Ok(ma), Ok(mb)) => ma.ino() == mb.ino() && ma.dev() == mb.dev(),
        _ => false,
    }
}
```

On Windows, use `std::os::windows::fs::MetadataExt` with file index.

### 1.4 macOS .app Bundle

**File:** `Cargo.toml` (cargo-dist config)

Add `macos-bundle` to installers. cargo-dist handles `.app` bundle creation
automatically when the target is `apple-darwin`.

## Phase 2: Performance

### 2.1 4K Preview Optimization (76ms → 50ms)

**File:** `crates/lumenark-image/src/gpu/mod.rs`

- Profile which shader passes dominate
- Merge simple operations into fewer passes
- Use `half` precision textures for intermediate results where acceptable
- Optimize the `combine.wgsl` shader (currently 218 lines)

### 2.2 Histogram CPU Optimization (34ms → 10ms, non-blocking)

**File:** `crates/lumenark-image/src/histogram.rs`, `crates/lumenark-app/src/app.rs`

- Move histogram computation to a background thread using `std::thread` or tokio
- Use sampling: compute histogram from a downscaled version (e.g., 1/4 resolution)
  then scale counts proportionally
- Return results via channel to avoid blocking

### 2.3 GPU Export Fast-Path

**File:** `crates/lumenark-image/src/renderer.rs`

The `uniform_gain()` fast-path already exists for `render_full`. Ensure it's
used for export when the edit graph is a simple exposure adjustment:

```rust
pub fn render_full(&self, photo: &Photo, graph: &EditGraph) -> Result<RgbaImage, ImageError> {
    if let Some(gain) = Plan::new(graph)?.uniform_gain() {
        if gain == 1.0 {
            return Ok(photo.source.image().clone());
        }
        // Use CPU for simple uniform gain — it's faster than GPU round-trip
        let mut image = photo.source.image().clone();
        cpu::apply_gain(&mut image, gain);
        return Ok(image);
    }
    // ... existing GPU path for complex graphs
}
```

## Phase 3: Features

### 3.1 Mask Edge Smoothing

**File:** `crates/lumenark-core/src/mask.rs`, `crates/lumenark-image/src/cpu/mask.rs`,
`crates/lumenark-image/src/gpu/shaders/combine.wgsl`

The `edge_smoothness` field exists but is not rendered. Implement it as a
post-process blur on the mask alpha channel:

- CPU: separable Gaussian blur on the mask buffer
- GPU: two-pass blur shader (horizontal + vertical)

### 3.2 Brush & AI Mask Storage

**File:** `crates/lumenark-core/src/mask.rs`

Add new `MaskShape` variants:

```rust
pub enum MaskShape {
    // ... existing variants
    Brush { strokes: Vec<BrushStroke> },
    AiSubject { model: String, confidence_threshold: f32 },
    AiSky { model: String },
}

pub struct BrushStroke {
    pub points: Vec<[f32; 2]>,  // Normalized coordinates
    pub radius: f32,             // Fraction of image width
    pub hardness: f32,           // 0.0 = soft, 1.0 = hard
    pub strength: f32,           // 0.0 to 1.0
}
```

Rendering brush strokes requires rasterization — defer full rendering to M4,
but store the data format now.

### 3.3 Virtual Copies UI

**File:** `crates/lumenark-app/src/app.rs`

Add a variant selector dropdown in the toolbar showing available virtual copies
for the current image. Switching variants loads the corresponding edit graph.

### 3.4 Dockable Panels

**File:** `crates/lumenark-app/Cargo.toml`, `crates/lumenark-app/src/app.rs`

Add `egui_dock` dependency and restructure the app layout:

```rust
// Add to Cargo.toml: egui_dock = "0.16"

use egui_dock::{DockArea, DockState, NodeIndex};

// Create a DockState with the existing panels as tabs
```

### 3.5 Theme System & Settings

**File:** `crates/lumenark-app/src/theme.rs` (exists), new `settings.rs`

- Expand `theme.rs` with light theme preset
- Add settings panel accessible via toolbar button
- Bundle Inter/Roboto fonts as fallback for design fonts
- Persist theme choice in catalog or config file

## Phase 4: Async Architecture (ADR-006)

**Files:** `crates/lumenark-app/src/app.rs`, `crates/lumenark-services/src/`

- Add `tokio` runtime to the app
- Move `decode_image` to `tokio::task::spawn_blocking`
- Move `export_image` to background task with progress channel
- Move CPU rendering to `spawn_blocking` when GPU is unavailable
- Use `tokio::sync::mpsc` channels to communicate results back to UI thread
