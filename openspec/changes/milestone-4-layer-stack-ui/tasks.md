# Tasks: Milestone 4 — Layer Stack UI

## Phase 1: Services Layer (workflow logic in `lumenark-services`) ✅ COMPLETE

### 1.1 Layer CRUD operations ✅
- [x] Add `graph_mut()` to `ImageSession` for direct graph access
- [x] Implement `add_layer()` — push layer to graph, return LayerId
- [x] Implement `remove_layer()` — remove by LayerId (not base layer)
- [x] Implement `reorder_layer()` — move layer to new index
- [x] Implement `rename_layer()` — update layer name
- [x] Implement `duplicate_layer()` — clone layer with new LayerId
- [x] Unit tests for all CRUD operations

### 1.2 Layer property operations ✅
- [x] Implement `set_layer_enabled()` — toggle visibility
- [x] Implement `set_layer_opacity()` — clamp 0.0–1.0
- [x] Implement `set_layer_blend_mode()` — change blend mode
- [x] Implement `set_layer_color_tag()` — set/clear color tag
- [x] Implement `set_layer_exposure()` — update exposure layer EV
- [x] Unit tests for all property operations

### 1.3 Group operations ✅
- [x] Implement `group_layers()` — create group from selected LayerIds
- [x] Implement `ungroup_layers()` — dissolve group, return children to parent level
- [x] Unit tests for group operations

### 1.4 Mask operations ✅
- [x] Implement `add_mask_component()` — add shape to layer's mask
- [x] Implement `remove_mask_component()` — remove shape by index
- [x] Implement `set_mask_feather()` / `set_mask_density()` / `set_mask_inverted()`
- [x] Implement `set_mask_component_combine()` — change combine mode
- [x] Implement `add_brush_stroke()` — append stroke to brush mask
- [x] Implement `clear_brush_strokes()` — remove all strokes from brush mask
- [x] Unit tests for all mask operations

## Phase 2: Layers Panel UI (in `lumenark-app`) ✅ COMPLETE

### 2.1 Add Layers tab to dock system ✅
- [x] Add `Tab::Layers` variant to the `Tab` enum
- [x] Update `AppTabViewer` to handle `Tab::Layers`
- [x] Update `create_default_dock_state()` to include Layers panel
- [x] Add layer selection state to `LumenarkApp` (`selected_layer: Option<LayerId>`)

### 2.2 Layer list rendering ✅
- [x] Render layer rows: eye icon, color dot, name
- [x] Implement layer selection (click to select, highlight selected)
- [x] Implement visibility toggle (click eye icon)
- [x] Implement inline name editing (double-click to edit)
- [x] Implement reorder via up/down buttons (drag-and-drop deferred)
- [x] Render group rows with children indented
- [x] Render Background row (not deletable, shows base exposure)
- [x] Color tag picker (click dot to cycle through colors)

### 2.3 Layer toolbar ✅
- [x] "+ Add Layer" button with dropdown menu (Exposure)
- [x] "Group" button (groups selected layer)
- [x] "Delete" button (deletes selected layer)
- [x] "Duplicate" button

### 2.4 Layer properties in Tools panel ✅
- [x] When layer selected, show layer properties below base exposure
- [x] Opacity slider (0–100%)
- [x] Blend mode dropdown (all 13 modes)
- [x] Layer-type-specific controls (Exposure EV slider for exposure layers)
- [x] Ungroup button for groups

## Phase 3: Mask UI — PARTIAL

### 3.1 Mask list in layer properties ✅
- [x] Show mask components list for selected layer
- [x] "+ Add Mask" dropdown (Linear Gradient, Radial Gradient, Brush, Luminance Range)
- [x] Per-component: remove button, combine mode selector (Add/Subtract/Intersect)
- [x] Mask-level controls: feather slider, density slider, invert checkbox

### 3.2 Gradient mask editing on canvas ⬜ DEFERRED
- [ ] Linear gradient: drag to set start/end points, render handles
- [ ] Radial gradient: drag center, corner handle for radius, rotation handle
- [ ] Visual overlay showing gradient direction/extent

### 3.3 Brush mask painting on canvas ⬜ DEFERRED
- [ ] Brush tool activation button in mask properties
- [ ] Click-drag on canvas paints strokes (project screen → image coords)
- [ ] Brush size slider + `[` / `]` keyboard shortcuts
- [ ] Alt-to-erase (paint with subtract combine)
- [ ] "Clear" button to remove all strokes
- [ ] Brush cursor preview (circle showing brush size)

### 3.4 Mask overlay visualization ⬜ DEFERRED
- [ ] Hold `\` to show active layer's mask as red overlay
- [ ] Overlay opacity follows mask density
- [ ] Works for all mask types (gradient, brush, luminance, etc.)

## Phase 4: Integration & Polish — PARTIAL

### 4.1 Module switcher ✅
- [x] Enable "Layers" button in module switcher (remove `ui_planned_module`)
- [x] Layers module shows Layers panel + Canvas + layer properties

### 4.2 Keyboard shortcuts ⬜ DEFERRED
- [ ] `Ctrl+Shift+N` — new layer menu
- [ ] `Ctrl+G` — group selected
- [ ] `Ctrl+Shift+G` — ungroup
- [ ] `Delete` — delete selected layer
- [ ] `Ctrl+J` — duplicate layer
- [ ] `\` (hold) — mask overlay
- [ ] `[` / `]` — brush size

### 4.3 Preview invalidation ✅
- [x] Any layer/mask change invalidates preview texture
- [x] Any layer/mask change invalidates histogram

### 4.4 Persistence ✅
- [x] Edit graph JSON roundtrips through save/load with layers (tested in unit tests)
- [x] Virtual copies work with multi-layer graphs (graph is per-variant)

## Phase 5: Testing & Verification — PARTIAL

- [x] `cargo fmt --all -- --check` passes
- [x] `cargo clippy --workspace --all-targets -- -D warnings` passes
- [x] `cargo test --workspace --all-targets` — 139 tests pass
- [ ] Manual test: full workflow (add layers, mask, group, save, reload)
- [ ] Manual test: GPU rendering with 5+ layers at 4K
- [ ] Manual test: CPU fallback rendering with layers
- [ ] Update `docs/roadmap.md` — mark M4 complete
- [ ] Archive this change to `openspec/changes/archive/YYYY-MM-DD-milestone-4-layer-stack-ui/`

## Deferred to M5

- Canvas-based gradient mask editing (drag handles on canvas)
- Brush mask painting on canvas
- Mask overlay visualization (hold `\`)
- Keyboard shortcuts
- Drag-and-drop layer reordering
- Multi-select layers for group operations
- Additional adjustment layer types (curves, color balance, etc.)
