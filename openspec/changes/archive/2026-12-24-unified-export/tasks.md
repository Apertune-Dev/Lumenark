# Tasks: Unified Export Module

## 1. Module layout

- [x] The Export module shows three areas per the v2 mockup: presets list (left), queued photos with the open photo previewed (center), settings sections (right)
- [x] Right panel sections: File (format, JPEG quality, bit depth, color space), Size (resize, output sharpening), Save to (destination folder, existing-file policy), Export button

## 2. Unified export state

- [x] The module holds the queued photo IDs as UI state; a new handoff replaces the queue
- [x] Export settings render from the `Settings` struct in the module only; selecting a builtin preset applies its values to the shown controls
- [x] The Settings window's Export section is removed

## 3. Handoff

- [x] Develop's export action switches to the Export module and queues the open photo; the rfd save dialog path (`export_with_dialog`) is removed
- [x] The Library's export action for the selection switches to the Export module and queues the selected photos; `MassExportDialog` (`mass_export.rs`) is removed

## 4. Execution

- [x] One queued photo exports via `ExportJob`, several via `export_photos`, both as background tasks with status reporting as today
- [x] Destination folder + generated file names, existing-file policy, and originals protection behave as they do today
- [ ] Manual check: single and batch exports produce the same files as before the change, for every builtin preset

## 5. Review

- [x] `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --all-targets`
- [x] `docs/roadmap.md` status updated

## Progress, cancel, and retry

- [x] The queue shows the state of every photo, and the status bar the progress
- [x] Cancel after the current photo, and retry photos that failed or were not started
- [x] Photos with the same file name do not replace each other
- [x] Tests for the names, failures, cancelling, and the open photo

## Own presets

- [x] Save all export settings with a name, by choice with the folder; replace, update, rename, and delete them
- [x] The module shows whether the settings still match the applied preset
- [x] Projects can use them, and follow when they are renamed
- [x] Backups contain them
- [x] The watermark is shown in the module, because presets can change it
- [x] The export folder is remembered, and a missing one is reported before the export starts

## Archived

The open checks by hand are in [`docs/release-checklist.md`](../../../../docs/release-checklist.md).
