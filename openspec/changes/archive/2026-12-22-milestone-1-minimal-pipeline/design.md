# Design: Milestone 1 — Minimal Viable Pipeline

## Crate Structure for M1

Only the minimum crates needed for the vertical slice:

```
apertune/
├── Cargo.toml              # Workspace root
├── crates/
│   ├── apertune-core/      # Edit graph, image reference types
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── edit_graph.rs   # EditGraph, AdjustmentLayer types
│   │       └── image_ref.rs    # ImageRef, ImageId types
│   ├── apertune-catalog/   # SQLite catalog
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── schema.rs       # SQL schema + migrations
│   │       └── store.rs        # Catalog read/write operations
│   ├── apertune-image/     # Image decode + basic processing
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── decode.rs       # JPEG decode via `image` crate
│   │       ├── process.rs      # Exposure adjustment (CPU for M1)
│   │       └── export.rs       # JPEG encode
│   └── apertune-app/       # egui desktop application
│       ├── Cargo.toml
│       └── src/
│           ├── main.rs         # Entry point
│           ├── app.rs          # egui App implementation
│           ├── canvas.rs       # Image display widget
│           └── panels.rs       # Exposure slider panel
```

## Data Model

### Edit Graph (apertune-core)

```rust
/// The complete non-destructive edit state for one image.
pub struct EditGraph {
    pub image_id: ImageId,
    pub layers: Vec<Layer>,
}

/// A single adjustment layer.
pub struct Layer {
    pub id: LayerId,
    pub layer_type: LayerType,
    pub enabled: bool,
    pub opacity: f32,           // 0.0 - 1.0
}

/// For M1, only Exposure is supported.
pub enum LayerType {
    Exposure { ev: f32 },       // -2.0 to +2.0
}

/// Reference to an image file in the catalog.
pub struct ImageRef {
    pub id: ImageId,
    pub path: PathBuf,
    pub filename: String,
    pub width: u32,
    pub height: u32,
    pub format: ImageFormat,
    pub imported_at: DateTime<Utc>,
    pub file_hash: String,      // BLAKE3 (can be simple hash for M1)
}
```

### Catalog Schema (apertune-catalog)

```sql
-- Schema version 1 (M1)
CREATE TABLE schema_version (version INTEGER PRIMARY KEY);
INSERT INTO schema_version VALUES (1);

CREATE TABLE images (
    id TEXT PRIMARY KEY,           -- UUID
    path TEXT NOT NULL UNIQUE,     -- Absolute file path
    filename TEXT NOT NULL,
    width INTEGER NOT NULL,
    height INTEGER NOT NULL,
    format TEXT NOT NULL,          -- 'jpeg', 'png', etc.
    file_hash TEXT NOT NULL,
    imported_at TEXT NOT NULL,     -- ISO 8601
    edit_graph TEXT NOT NULL       -- JSON serialized EditGraph
);

CREATE INDEX idx_images_path ON images(path);
```

## Processing Pipeline (M1: CPU-based)

For M1, image processing is CPU-based using the `image` crate. GPU compute
shaders come in M2. The pipeline is:

```
JPEG bytes
  → decode (image crate)
  → RgbaImage (CPU buffer)
  → apply exposure (simple multiply per pixel)
  → display texture (upload to GPU as egui texture)
  → OR export (encode as JPEG)
```

Exposure adjustment formula (simple, for M1):
```
factor = 2^ev
output_pixel = clamp(input_pixel * factor, 0, 255)
```

## UI Layout (M1)

Minimal egui window:

```
┌──────────────────────────────────────────┐
│  Apertune M1                    [Open…]  │  ← toolbar
├──────────────────────────────────┬───────┤
│                                  │       │
│         Image Canvas             │ Exposure│
│         (centered image)         │  ──●──  │
│                                  │  +0.35  │
│                                  │       │
│                                  │[Export] │
├──────────────────────────────────┴───────┤
│  Ready · 1 image in catalog              │  ← status bar
└──────────────────────────────────────────┘
```

## Error Handling Strategy

- Library crates (`apertune-core`, `apertune-catalog`, `apertune-image`):
  use `thiserror` for typed errors
- Application crate (`apertune-app`): use `anyhow` for error propagation
- All errors logged via `tracing` before being shown to user
- File dialog errors shown as egui modal dialog
- Catalog errors shown in status bar with detail in log

## Testing Strategy

| Crate | Test Type | What to Test |
|---|---|---|
| `apertune-core` | Unit | EditGraph serialization round-trip |
| `apertune-catalog` | Integration | Create catalog, insert image, read back |
| `apertune-image` | Unit | Exposure adjustment math (known inputs) |
| `apertune-image` | Integration | Decode real JPEG, process, encode |
| `apertune-app` | Manual | Full workflow (file dialog → edit → export) |

## What M1 Deliberately Does NOT Do

- No GPU compute shaders (textures are uploaded but processing is CPU)
- No async file I/O (tokio is a dependency but used minimally)
- No proper error recovery UI (errors are logged and shown simply)
- No catalog migration framework (schema v1 is hardcoded)
- No thumbnail generation or caching
- No multi-image support

These are intentional simplifications. M2+ will address them.
