# Proposal: Global Watermark in Settings

## Summary

Add a global text watermark to the application Settings, applied to every
export. A project watermark (from the `text-watermark` change) overrides the
global one when exporting within a project.

## Motivation

The text-watermark change made watermarks work only within a project context.
Photographers who are not using projects still expect a watermark on all
exports. A global default with per-project override matches how Capture One
and Lightroom behave.

## Scope

- `WatermarkSettings { enabled, config }` added to the app Settings (serde)
- A "Watermark" section in the Settings window (same fields as the project
  dialog: text, 9-grid position, size, opacity, color)
- Resolution: project watermark wins; otherwise the global watermark applies
- A shared `ui_watermark_fields()` helper so the project dialog and the
  Settings section render the same controls

## Out of scope

- Image watermarks, custom offsets, font selection, canvas preview
