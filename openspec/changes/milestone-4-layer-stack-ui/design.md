# Design: Milestone 4 — Layer Stack UI

## Architecture

```
┌─────────────────────────────────────────────────────┐
│                    lumenark-app                      │
│  ┌─────────────┐  ┌──────────────┐  ┌────────────┐  │
│  │ LayersPanel │  │ MaskCanvas   │  │ AppTabViewer│  │
│  │  (new tab)  │  │  (brush/grad)│  │  + Layers  │  │
│  └──────┬──────┘  └──────┬───────┘  └─────┬──────┘  │
│         │                │                 │         │
│         └────────────────┼─────────────────┘         │
│                          ▼                           │
│                  ImageSession                        │
│              (lumenark-services)                     │
└──────────────────────────┬──────────────────────────┘
                           ▼
┌──────────────────────────────────────────────────────┐
│                   lumenark-core                       │
│   EditGraph { base, layers: Vec<Layer> }             │
│   Layer { id, name, type, enabled, opacity,          │
│           blend_mode, mask, color_tag }              │
│   Mask { components, inverted, feather, density }    │
└──────────────────────────┬───────────────────────────┘
                           ▼
┌──────────────────────────────────────────────────────┐
│                  lumenark-image                       │
│   Plan::new(&graph) → Vec<Step> → GPU/CPU render     │
└──────────────────────────────────────────────────────┘
```

All workflow logic (add layer, reorder, group, mask CRUD) lives in
`lumenark-services` per ADR-011. The app crate only renders widgets and
forwards user intent.

## New UI Components

### 1. Layers Panel (new dockable `Tab::Layers`)

Added as a third dockable tab alongside Tools and Canvas. Default layout:
Canvas (center), Tools (right), Layers (far right or below Tools).

```
┌─ Layers ──────────────────┐
│ [+ Add Layer ▾]  [Group]  │
│ ───────────────────────── │
│ 👁 ● Sky darkening    ⋮⋮  │  ← drag handle
│ 👁 ● Exposure +0.5    ⋮⋮  │
│ 👁 ○ Group: Retouch   ⋮⋮  │  ← collapsible
│ │  👁 ● Heal spots    ⋮⋮  │
│ ───────────────────────── │
│ ▸ Background              │  ← base, not deletable
└───────────────────────────┘
```

Each row: visibility eye icon, color tag dot, editable name, drag handle.
Selected layer highlights. Right-click context menu: rename, duplicate,
delete, add mask, group.

### 2. Layer Properties (in Tools panel when a layer is selected)

When a layer is selected in the Layers panel, the Tools panel shows its
properties instead of (or below) the base exposure slider:

```
┌─ Layer: Sky darkening ────┐
│ Opacity    [────────●──]  │
│ Blend Mode [Soft Light ▾] │
│ Color Tag  [● ○ ○ ○ ○ ○]  │
│ ───────────────────────── │
│ Exposure   [─────●────]   │  ← layer-type-specific
│ ───────────────────────── │
│ Mask                       │
│ [＋ Add Mask ▾]            │
│ • Linear Gradient     [x]  │
│   Feather  [──●──────]     │
│   Density  [────●────]     │
│   [ ] Invert               │
│ • Brush               [x]  │
│   [Paint] [Erase] [Clear]  │
│   Size     [──●──────]     │
│ ───────────────────────── │
│ [🗑 Delete Layer]          │
└────────────────────────────┘
```

### 3. Mask Canvas Overlay

When a layer with a mask is selected and the user activates a mask tool:

- **Brush**: click-drag paints strokes. `[` / `]` adjust brush size.
  `Alt` held = erase mode.
- **Linear gradient**: drag from start to end point. Handles shown on canvas.
- **Radial gradient**: drag from center, corner handle for radius.
- **Mask overlay**: hold `\` to show active mask as red overlay at 50% opacity.

### 4. Services Layer (new functions in `lumenark-services`)

```rust
// Layer operations
pub fn add_layer(session: &mut ImageSession, layer_type: LayerType) -> LayerId
pub fn remove_layer(session: &mut ImageSession, id: LayerId)
pub fn reorder_layer(session: &mut ImageSession, id: LayerId, new_index: usize)
pub fn rename_layer(session: &mut ImageSession, id: LayerId, name: &str)
pub fn set_layer_enabled(session: &mut ImageSession, id: LayerId, enabled: bool)
pub fn set_layer_opacity(session: &mut ImageSession, id: LayerId, opacity: f32)
pub fn set_layer_blend_mode(session: &mut ImageSession, id: LayerId, mode: BlendMode)
pub fn set_layer_color_tag(session: &mut ImageSession, id: LayerId, tag: Option<ColorTag>)
pub fn group_layers(session: &mut ImageSession, ids: &[LayerId], name: &str) -> LayerId
pub fn ungroup_layers(session: &mut ImageSession, group_id: LayerId)

// Mask operations
pub fn add_mask_component(session: &mut ImageSession, layer_id: LayerId, shape: MaskShape) 
pub fn remove_mask_component(session: &mut ImageSession, layer_id: LayerId, index: usize)
pub fn set_mask_feather(session: &mut ImageSession, layer_id: LayerId, feather: f32)
pub fn set_mask_density(session: &mut ImageSession, layer_id: LayerId, density: f32)
pub fn set_mask_inverted(session: &mut ImageSession, layer_id: LayerId, inverted: bool)
pub fn add_brush_stroke(session: &mut ImageSession, layer_id: LayerId, stroke: BrushStroke)
```

### 5. ImageSession Extensions

```rust
impl ImageSession {
    pub fn graph_mut(&mut self) -> &mut EditGraph  // new
    pub fn selected_layer(&self) -> Option<LayerId> // new, UI state
    pub fn select_layer(&mut self, id: Option<LayerId>) // new, UI state
}
```

## Data Flow

1. User clicks "+ Add Layer" → selects "Exposure"
2. App calls `services::add_layer(session, LayerType::Exposure { ev: 0.0 })`
3. Service pushes `Layer` to `graph.layers`, marks session dirty
4. App invalidates preview + histogram
5. Next frame: `Plan::new(&graph)` recompiles, GPU re-renders
6. On pointer-up: `session.save(catalog)` persists JSON to SQLite

## Keyboard Shortcuts

| Shortcut | Action |
|---|---|
| `Ctrl+Shift+N` | New layer (opens type menu) |
| `Ctrl+G` | Group selected layers |
| `Ctrl+Shift+G` | Ungroup selected group |
| `Delete` | Delete selected layer |
| `Ctrl+J` | Duplicate selected layer |
| `\` (hold) | Show mask overlay |
| `[` / `]` | Decrease / increase brush size |
| `Alt` (hold) | Erase mode (when brush active) |
| `Ctrl+Z` / `Ctrl+Shift+Z` | Undo / redo (future — needs undo stack) |

## Testing Strategy

- **Unit tests**: each service function (add, remove, reorder, group, mask ops)
- **Integration tests**: full workflow — add layer → adjust → mask → save →
  reload → verify graph roundtrips
- **Render tests**: verify GPU output changes when layer opacity/blend mode
  changes (existing test patterns in `lumenark-image")
- **Manual**: UI interaction testing on Linux (Windows/macOS hand-testing
  remains a known gap)

## Dependencies

No new external crates needed. Everything uses existing dependencies:
- `egui` for widgets
- `egui_dock` for the new panel tab
- `lumenark-core` types (already defined)
- `lumenark-image` rendering (already works)
