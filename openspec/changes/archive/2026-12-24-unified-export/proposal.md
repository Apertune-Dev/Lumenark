# Proposal: Unified Export Module

**Status: draft**

## Why

The application has two separate export user interfaces:

1. The **Export module** (in the module switcher) — a thin right panel
   with color space, JPEG quality, bit depth, output sharpening, and an
   existing-file policy, plus an "Export…" button that opens the system
   save dialog. Single photo only, no resize.
2. The **mass export dialog** (opened from the Library) — a preset radio
   list, a destination folder, and an existing-file policy. Batch only,
   no manual controls.

The functionality is split across the two: neither can do what the other
can, and the settings live in two different places (the Settings window
and the dialog). The v2 design mockup (`mockups/v2/export.html`) already
designs a single Export module that contains everything: presets panel,
preview with the queued photos, and settings sections, in the style of
Capture One's exporter (format, size, sharpening, metadata, watermark,
destination, saveable recipes).

## What Changes

1. **One Export module** — the existing Export module is built out per
   the v2 mockup structure: a presets panel on the left, the queued
   photos with a preview in the center, and the export settings in a
   right panel (File: format, quality, bit depth, color space; Size:
   resize, output sharpening; Save to: destination folder, existing-file
   policy; Export button). All functionality of both current UIs is
   available here, for one photo or many.
2. **Queue-based handoff** — Develop gains an export action that opens
   the Export module with the current photo queued; the Library gains an
   export action that queues the selected photos. The system save dialog
   and the mass export dialog are removed.
3. **Settings move** — the export controls move from the Settings window
   into the Export module (the values keep persisting in the settings
   file as today); the Settings window's Export section is removed.

Parity scope: this change unifies what exists today. The export spec
additionally mandates watermarking, metadata control, user-saved
presets, resampling algorithms, size estimates, and a persistent queue
with progress, cancellation, and retry — none implemented anywhere yet.
Those become follow-up changes inside the new module structure.

## Impact

- **Specs:** adds one requirement ("Export Module") to the
  `ui-framework` spec. The `export` spec's requirements are unchanged;
  this change implements part of them in one place. Note: "Export
  Presets" and "Export Resize" are among the diverged deltas pending
  spec reconciliation.
- **Removed UI:** the system save dialog path for single export
  (`export_with_dialog`) and the mass export dialog
  (`mass_export.rs`) are deleted; the Settings window loses its Export
  section.
- **Services:** unchanged — `ExportJob`, `export_photos`, presets, and
  the originals protection are reused as they are.
- **No new dependencies.**
