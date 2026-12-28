# Design: Dodge and Burn

See ADR-061 for the reasons.

- **Core:** `BrushStroke::builds_up`. The version of the edit graph is 23
- **Image:** `PaintChange` says what a stroke does with earlier paint, for the GPU and the CPU
- **Services:** `develop/dodge_burn.rs` makes the layers and finds them again
- **App:** `develop/dodge_burn_tool.rs`. It is the brush with another purpose, so that pens, the second window, and undoing work without
  changes. `MaskTools` keeps two sets of brush settings
