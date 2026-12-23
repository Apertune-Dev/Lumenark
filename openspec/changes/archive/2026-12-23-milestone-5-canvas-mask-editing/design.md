# Design: Milestone 5 — Canvas Mask Editing

## Coordinate Conversion

`ImageCanvas` gains public methods for screen↔normalized image coordinates:

```rust
impl ImageCanvas {
    /// Convert a screen position to normalized image coords (0.0–1.0).
    /// Returns `None` if the point is outside the image.
    pub fn screen_to_image(&self, area: Rect, image_size: [u32; 2], pos: Pos2) -> Option<[f32; 2]>

    /// Convert normalized image coords (0.0–1.0) to a screen position.
    pub fn image_to_screen(&self, area: Rect, image_size: [u32; 2], uv: [f32; 2]) -> Pos2
}
```

Both use the existing `image_rect()` internally.

## Canvas Overlay Architecture

The canvas `ui()` method gains an optional overlay callback, invoked after
the image is drawn but before the zoom label. The overlay receives the
`image_rect` and can draw handles, brush cursors, and capture pointer events.

```
canvas.ui(ui, image_size, render_fn, |ui, image_rect| {
    // Draw gradient handles at image_to_screen(start), image_to_screen(end)
    // Handle drag events → update mask shape via services
    // For brush: capture drag, convert to normalized coords, add BrushStroke
})
```

## Tool Mode State

```rust
enum CanvasTool {
    None,           // default: pan/zoom only
    GradientEdit,   // dragging gradient handles
    BrushPaint,     // painting brush strokes
}
```

Active when a layer with a compatible mask is selected. GradientEdit is
passive (handles always visible for gradient masks). BrushPaint is activated
by clicking "Paint" in the mask properties.

## Gradient Handles

**Linear gradient**: two circular handles (start = green, end = red) connected
by a dashed line. Drag either handle to reposition. Handles are drawn in
screen space at `image_to_screen(start/end)`.

**Radial gradient**: center handle (green), radius handle (red, on the ellipse
edge), rotation handle (blue, outside the ellipse). Drag to update.

Handle hit-testing: 10px radius around each handle center. Dragging a handle
captures the pointer until release.

## Brush Painting

When BrushPaint is active:
1. Pointer press on canvas → start new `BrushStroke`
2. Pointer drag → append points (normalized coords) to current stroke
3. Pointer release → finalize stroke via `add_brush_stroke()` service
4. `Alt` held → `erase: true` on the stroke
5. Brush cursor: circle at pointer position, radius = brush_size in screen px

Brush size is stored in app state (default 0.05 = 5% of image width).
`[` decreases, `]` increases by 0.01 per press.

## Keyboard Shortcuts

Handled in `ui()` via `ctx.input(|i| ...)`:

| Shortcut | Action |
|---|---|
| `Ctrl+G` | Group selected layer |
| `Ctrl+Shift+G` | Ungroup selected group |
| `Delete` | Delete selected layer |
| `Ctrl+J` | Duplicate selected layer |
| `Ctrl+Shift+N` | Add exposure layer |
| `[` / `]` | Brush size -/+ (when brush active) |

## Files Changed

- `crates/lumenark-app/src/canvas.rs` — coordinate conversion, overlay callback
- `crates/lumenark-app/src/app.rs` — tool state, handle rendering, brush painting, shortcuts
