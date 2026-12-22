# Tasks: Milestone 4 — Layer Stack UI

## Phase 1: Services Layer (workflow logic in `lumenark-services`)

### 1.1 Layer CRUD operations
- [ ] Add `graph_mut()` to `ImageSession` for direct graph access
- [ ] Implement `add_layer()` — push layer to graph, return LayerId
- [ ] Implement `remove_layer()` — remove by LayerId (not base layer)
- [ ] Implement `reorder_layer()` — move layer to new index
- [ ] Implement `rename_layer()` — update layer name
- [ ] Implement `duplicate_layer()` — clone layer with new LayerId
- [ ] Unit tests for all CRUD operations

### 1.2 Layer property operations
- [ ] Implement `set_layer_enabled()` — toggle visibility
- [ ] Implement `set_layer_opacity()` — clamp 0.0–1.0
- [ ] Implement `set_layer_blend_mode()` — change blend mode
- [ ] Implement `set_layer_color_tag()` — set/clear color tag
- [ ] Implement `set_layer_adjustment()` — update layer-type-specific params (e.g. exposure EV)
- [ ] Unit tests for all property operations

### 1.3 Group operations
- [ ] Implement `group_layers()` — create group from selected LayerIds
- [ ] Implement `ungroup_layers()` — dissolve group, return children to parent level
- [ ] Implement `set_group_collapsed()` — UI state for collapse (not persisted in graph)
- [ ] Unit tests for group operations

### 1.4 Mask operations
- [ ] Implement `add_mask_component()` — add shape to layer's mask
- [ ] Implement `remove_mask_component()` — remove shape by index
- [ ] Implement `set_mask_feather()` / `set_mask_density()` / `set_mask_inverted()`
- [ ] Implement `add_brush_stroke()` — append stroke to brush mask
- [ ] Implement `clear_brush_strokes()` — remove all strokes from brush mask
- [ ] Unit tests for all mask operations

## Phase 2: Layers Panel UI (in `lumenark-app`)

### 2.1 Add Layers tab to dock system
- [ ] Add `Tab::Layers` variant to the `Tab` enum
- [ ] Update `AppTabViewer` to handle `Tab::Layers`
- [ ] Update `create_default_dock_state()` to include Layers panel
- [ ] Add layer selection state to `LumenarkApp` (`selected_layer: Option<LayerId>`)

### 2.2 Layer list rendering
- [ ] Render layer rows: eye icon, color dot, name, drag handle
- [ ] Implement layer selection (click to select, highlight selected)
- [ ] Implement visibility toggle (click eye icon)
- [ ] Implement inline name editing (double-click to edit)
- [ ] Implement drag-to-reorder (egui drag-and-drop)
- [ ] Render group rows with collapse/expand arrow
- [ ] Render Background row (not deletable, shows base exposure)
- [ ] Color tag picker (click dot to cycle or open picker)

### 2.3 Layer toolbar
- [ ] "+ Add Layer" button with dropdown menu (Exposure for now)
- [ ] "Group" button (groups selected layers)
- [ ] "Delete" button (deletes selected layer)
- [ ] "Duplicate" button

### 2.4 Layer properties in Tools panel
- [ ] When layer selected, show layer properties below base exposure
- [ ] Opacity slider (0–100%)
- [ ] Blend mode dropdown (all 12 modes)
- [ ] Color tag picker row
- [ ] Layer-type-specific controls (Exposure EV slider for exposure layers)
- [ ] Delete layer button

## Phase 3: Mask UI

### 3.1 Mask list in layer properties
- [ ] Show mask components list for selected layer
- [ ] "+ Add Mask" dropdown (Linear Gradient, Radial Gradient, Luminance Range, Color Range, Brush)
- [ ] Per-component: remove button, combine mode selector (Add/Subtract/Intersect)
- [ ] Mask-level controls: feather slider, density slider, invert checkbox

### 3.2 Gradient mask editing on canvas
- [ ] Linear gradient: drag to set start/end points, render handles
- [ ] Radial gradient: drag center, corner handle for radius, rotation handle
- [ ] Visual overlay showing gradient direction/extent

### 3.3 Brush mask painting
- [ ] Brush tool activation button in mask properties
- [ ] Click-drag on canvas paints strokes (project screen → image coords)
- [ ] Brush size slider + `[` / `]` keyboard shortcuts
- [ ] Alt-to-erase (paint with subtract combine)
- [ ] "Clear" button to remove all strokes
- [ ] Brush cursor preview (circle showing brush size)

### 3.4 Mask overlay visualization
- [ ] Hold `\` to show active layer's mask as red overlay
- [ ] Overlay opacity follows mask density
- [ ] Works for all mask types (gradient, brush, luminance, etc.)

## Phase 4: Integration & Polish

### 4.1 Module switcher
- [ ] Enable "Layers" button in module switcher (remove `ui_planned_module`)
- [ ] Layers module shows Layers panel + Canvas + layer properties

### 4.2 Keyboard shortcuts
- [ ] `Ctrl+Shift+N` — new layer menu
- [ ] `Ctrl+G` — group selected
- [ ] `Ctrl+Shift+G` — ungroup
- [ ] `Delete` — delete selected layer
- [ ] `Ctrl+J` — duplicate layer
- [ ] `\` (hold) — mask overlay
- [ ] `[` / `]` — brush size

### 4.3 Preview invalidation
- [ ] Any layer/mask change invalidates preview texture
- [ ] Any layer/mask change invalidates histogram
- [ ] Debounce rapid changes (slider drags) to avoid excessive re-renders

### 4.4 Persistence
- [ ] Verify edit graph JSON roundtrips through save/load with layers
- [ ] Verify virtual copies work with multi-layer graphs
- [ ] Test: create layers → save → close → reopen → layers restored

## Phase 5: Testing & Verification

- [ ] `cargo fmt --all -- --check` passes
- [ ] `cargo clippy --workspace --all-targets -- -D warnings` passes
- [ ] `cargo test --workspace --all-targets` — all tests pass
- [ ] Manual test: full workflow (add layers, mask, group, save, reload)
- [ ] Manual test: GPU rendering with 5+ layers at 4K
- [ ] Manual test: CPU fallback rendering with layers
- [ ] Update `docs/roadmap.md` — mark M4 complete
- [ ] Archive this change to `openspec/changes/archive/YYYY-MM-DD-milestone-4-layer-stack-ui/`
