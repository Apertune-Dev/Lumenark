# Design: Develop Presets and Copy/Paste Edits

## Architecture

```
┌─────────────────────────────────────────────────┐
│                   lumenark-app                  │
│  Develop: Ctrl+C / Ctrl+Shift+C / Ctrl+V        │
│  Develop: Presets panel (save/apply/delete)     │
│  Library: context menu → Paste adjustments      │
│  Library: context menu → Apply preset           │
│  CopiedAdjustments clipboard (app memory)       │
├─────────────────────────────────────────────────┤
│                lumenark-services                │
│  DevelopPreset { name, categories, adjustments }│
│  PresetStore — load/save/delete presets.json    │
│  apply_preset(graph, preset) -> modifies graph  │
│  CopiedAdjustments { categories, adjustments }  │
│  paste_adjustments(graph, copied) -> modifies   │
├─────────────────────────────────────────────────┤
│                 lumenark-core                   │
│  Adjustments — existing, serializable           │
│  AdjustmentKind — existing category enum        │
│  EditGraph.base — target for paste/apply        │
│  (new) Adjustments::copy_categories_from()      │
│  (new) Adjustments::apply_categories_from()     │
└─────────────────────────────────────────────────┘
```

## Data Model

### DevelopPreset (lumenark-services)

```rust
pub struct DevelopPreset {
    pub name: String,
    /// Which adjustment categories this preset captures.
    pub categories: Vec<AdjustmentKind>,
    /// The captured adjustment values.
    pub adjustments: Adjustments,
}
```

### CopiedAdjustments (lumenark-services)

```rust
pub struct CopiedAdjustments {
    /// Which categories were copied.
    pub categories: Vec<AdjustmentKind>,
    /// The copied values.
    pub adjustments: Adjustments,
}
```

Both are structurally identical — a named preset is just a persisted
`CopiedAdjustments`. The services layer provides conversions between them.

### PresetStore (lumenark-services)

```rust
pub struct PresetStore {
    path: PathBuf,
    presets: Vec<DevelopPreset>,
}

impl PresetStore {
    pub fn load(path: PathBuf) -> Self;
    pub fn save(&self) -> io::Result<()>;
    pub fn presets(&self) -> &[DevelopPreset];
    pub fn add(&mut self, preset: DevelopPreset);
    pub fn remove(&mut self, name: &str) -> bool;
    pub fn find(&self, name: &str) -> Option<&DevelopPreset>;
}
```

Storage: `~/.local/share/lumenark/presets.json` (follows `directories`
crate pattern used by settings).

## Category-Based Copy/Paste

The core addition is category-filtered copy on `Adjustments`:

```rust
impl Adjustments {
    /// Create a copy containing only the given categories.
    /// Non-selected categories are left at default (neutral) values.
    pub fn selective_copy(&self, categories: &[AdjustmentKind]) -> Self;

    /// Overwrite only the given categories from `source`.
    /// Non-selected categories in `self` are unchanged.
    pub fn apply_selective(&mut self, source: &Adjustments, categories: &[AdjustmentKind]);
}
```

Each `AdjustmentKind` maps to a field on `Adjustments`:

| AdjustmentKind | Field |
|---|---|
| NoiseReduction | `noise_reduction` |
| WhiteBalance | `white_balance` |
| Light | `light` |
| Curves | `curves` |
| Color | `color` |
| Sharpening | `sharpening` |

## Apply to EditGraph

```rust
/// Apply a preset's adjustments to the base of an edit graph.
/// Only the preset's categories are modified.
pub fn apply_preset_to_graph(graph: &mut EditGraph, preset: &DevelopPreset) {
    graph.base.apply_selective(&preset.adjustments, &preset.categories);
}

/// Paste copied adjustments onto the base of an edit graph.
pub fn paste_to_graph(graph: &mut EditGraph, copied: &CopiedAdjustments) {
    graph.base.apply_selective(&copied.adjustments, &copied.categories);
}
```

## UI Flows

### Copy/Paste in Develop

1. User presses Ctrl+C → copies all non-neutral categories from `graph.base`
2. User presses Ctrl+Shift+C → opens category picker dialog, then copies
3. User switches to another photo
4. User presses Ctrl+V → pastes onto the new photo's `graph.base`
5. Edit graph is saved to catalog (existing auto-save)

### Presets Panel in Develop

1. Panel lists all saved presets
2. "Save current as preset…" button → name input → saves
3. Click preset name → applies to current photo
4. Right-click preset → rename / delete

### Batch from Library

1. User selects photos, right-click → "Paste adjustments" (if clipboard has data)
2. Or right-click → "Apply preset" → submenu of presets
3. Each photo's edit graph is modified and saved to catalog
4. Runs as a background task (reuse `export_photos` pattern)

## Files Changed

| File | Change |
|------|--------|
| `crates/lumenark-core/src/adjustments.rs` | Add `selective_copy` / `apply_selective` |
| `crates/lumenark-services/src/develop_preset.rs` | New: preset types, store, apply logic |
| `crates/lumenark-services/src/lib.rs` | Export new module |
| `crates/lumenark-app/src/shortcuts.rs` | Add Copy/Paste shortcut actions |
| `crates/lumenark-app/src/app.rs` | Clipboard state, shortcut handling |
| `crates/lumenark-app/src/develop_tabs.rs` | Presets panel tab or section |
| `crates/lumenark-app/src/library_view.rs` | Context menu: paste/apply preset |
