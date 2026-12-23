# Proposal: Develop Presets and Copy/Paste Edits

## Summary

Add develop presets (save/load/apply named edit configurations) and
copy/paste of adjustments between photos. These are fundamental
photo-editing workflows present in every RAW editor.

## Motivation

Users repeatedly apply the same look to multiple photos (e.g. a consistent
edit across a wedding shoot). Currently every adjustment must be redone
manually per photo. Presets and copy/paste eliminate this repetition.

## Scope

### In Scope

- **Copy adjustments** — copy the base adjustments (white balance, light,
  curves, color, sharpening, noise reduction) from the current photo to an
  internal clipboard
- **Paste adjustments** — paste copied adjustments onto the current photo,
  or onto selected photos in the Library (batch)
- **Partial copy/paste** — choose which adjustment categories to
  copy/paste (e.g. only color, only light)
- **Develop presets** — save the current base adjustments as a named preset
  stored as a JSON file; apply presets to the current photo or batch
- **Preset management** — list, apply, rename, delete presets
- **Keyboard shortcuts** — Ctrl+C / Ctrl+Shift+C / Ctrl+V in Develop

### Out of Scope

- Layer stack presets (templates that recreate full layer hierarchies) —
  the spec requires them but they are complex; tracked separately
- Preset categories/folders — flat list for MVP
- Preset import/export as `.lumpreset` files — JSON storage is internal
  for MVP; file sharing comes later
- Camera input profiles and creative look profiles — separate features
- Preset versioning — not needed for MVP
- Copying geometry (crop/rotation) or lens corrections — adjustments only

## Design Decisions

1. **Presets capture base adjustments only.** The `base` field of
   `EditGraph` holds the global adjustments. Layer stacks are not included
   in MVP presets. This keeps the data model simple and avoids conflicts
   with the concurrent color mixer/grading work.

2. **Presets are stored in the services layer.** A `DevelopPreset` struct
   in `lumenark-services` serializes to JSON. Storage is a single
   `presets.json` file in the user's data directory, following the same
   pattern as `SettingsFile`.

3. **Copy/paste uses an internal clipboard.** A `CopiedAdjustments` struct
   holds the copied data in app memory. Not the system clipboard — photo
   adjustments are structured data, not text.

4. **AdjustmentKind drives partial copy/paste.** The existing
   `AdjustmentKind` enum (NoiseReduction, WhiteBalance, Light, Curves,
   Color, Sharpening) defines the categories users can selectively
   copy/paste.

5. **Paste is a single undoable operation.** Applying pasted adjustments
   or a preset modifies the edit graph in one step, so undo reverts it
   cleanly.
