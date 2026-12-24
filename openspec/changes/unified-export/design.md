# Design: Unified Export Module

## Current state

- **Export module** (`Module::Export` → `ui_export` in `app.rs`): a right
  panel (`ui_export_panel`) rendering `settings.ui_export` (color space,
  JPEG quality, PNG/TIFF bit depth, output sharpening preset + amount,
  existing-file policy) and an "Export…" button that calls
  `export_with_dialog`, which opens the system save dialog (rfd) and
  runs an `ExportJob` for the open photo. The center shows the canvas.
- **Mass export dialog** (`mass_export.rs`): an `egui::Window` with the
  builtin presets as radio buttons, a destination folder picker, and an
  existing-file policy; runs `export_photos` on a background task.
  Opened from the Library.
- **Settings window**: an "Export" section rendering the same
  `settings.ui_export` controls.

## Target layout (per `mockups/v2/export.html`, parity scope)

- **Left panel — Presets:** the builtin presets as a list; selecting one
  applies its settings to the right panel (format, quality, bit depth,
  color space, resize, output sharpening). The mockup's "save as
  preset" button is a follow-up (user-saved presets are spec'd but
  unimplemented).
- **Center — photos:** a grid with the thumbnails and names of all queued
  photos and their count ("N photos queued"). If the open photo is
  queued, a large preview of it is above the grid. Every photo has a
  button to remove it from the queue. Every thumbnail shows
  whether the photo is waiting, exporting, exported, skipped, or
  failed.
- **Right panel — settings**, in sections like the mockup and Capture
  One's exporter:
  - **File:** format (JPEG, TIFF, PNG, WebP, AVIF, DNG copy — today the
    single export picks the format by file extension in the save dialog,
    so an explicit format control is new UI over existing capability),
    JPEG quality slider, PNG/TIFF bit depth radio, color space combo.
  - **Size:** resize (none + long-edge choices; today resize exists only
    through presets), output sharpening preset + amount.
  - **Save to:** destination folder picker (single photos get their
    file name + extension inside the folder, like mass export today),
    existing-file policy radio (rename/skip/overwrite; "ask" stays
    available as today's settings offer).
  - **Export button:** runs `ExportJob` (one photo) or `export_photos`
    (batch) on a background task, exactly like today; originals
    protection and overwrite semantics are unchanged.

## Handoff

- Develop: the "Export…" button in the export panel (and any shortcut)
  switches to the Export module and queues the open photo instead of
  opening the system save dialog.
- Library: an export action for the selection switches to the Export
  module and queues the selected photos, replacing the mass export
  dialog.
- The module keeps the queued photo IDs as UI state; re-opening the
  module keeps the last queue until a new handoff replaces it.
- Opening the module with the switcher while the queue is empty queues
  the photos selected in the Library, or the one open in Develop.
- The switcher is disabled if there is nothing to export: the queue is
  empty, and no photo with an existing file is selected or open.
- Photos that are removed from the library also leave the queue.

## Running an export

- One export runs at a time, on a background task, one photo after the
  other. Until it ends, the queue cannot be changed. The progress is
  in the status bar of all modules.
- Cancel stops after the current photo. Exported files stay.
- A photo that fails does not stop the others. The module lists the
  reasons, and exports the photos that failed or were not started
  again on request, with the settings that are shown then.
- Photos of one export never replace each other. If several have the
  same file name, all but the first get a number. A retry keeps these
  numbers, so it cannot replace a photo that was exported before.
- The open photo is exported with its edits as they are now.

## Settings

- The export values keep living in the `Settings` struct (persisted as
  today), but their controls move from the Settings window into the
  Export module's right panel. The Settings window's Export section is
  removed; `settings.ui_export` is rendered by the module only.
- Preset application writes through to the same settings values, so a
  preset chosen in the module is what the next export uses.

## Deleted code

- `export_with_dialog` (rfd save dialog path) and `MassExportDialog`
  (`mass_export.rs`) are removed; `ExportJob`, `export_photos`,
  `builtin_presets`, and the services layer are reused unchanged.

## Own presets

- They are stored in `export-presets.json` next to the develop presets,
  with the same `PresetStore`. Built-in presets have the same type, but
  leave the metadata, watermark, and folder unset, which keeps the
  current ones.
- A preset with a watermark changes the global watermark, like it
  changes the other settings. The watermark of a project still wins.
  A preset without a watermark turns it off, but keeps the text.
- The module remembers the name of the applied preset and compares its
  values with the settings, instead of tracking changes of each control.
- Projects refer to presets by name. Renaming changes the projects in
  the open catalog as well. Built-in presets win if names are the same.

## Follow-ups (not in this change)

Resampling algorithm
choice, size estimates, and a queue that survives a restart — all
mandated by `openspec/specs/export/spec.md` and designed in the v2 mockup, none implemented yet.

## Testing

- Services tests are unchanged and must keep passing.
- App: manual check that Develop → export queues the open photo, Library
  → export queues the selection, presets apply, single and batch exports
  produce the same files as before, and existing-file policies behave as
  today.
- `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets
  -- -D warnings`, `cargo test --workspace --all-targets`.
