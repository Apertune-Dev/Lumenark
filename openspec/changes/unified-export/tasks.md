# Tasks: Unified Export Module

## 1. Module layout

- [ ] The Export module shows three areas per the v2 mockup: presets list (left), queued photos with preview and filmstrip (center), settings sections (right)
- [ ] Right panel sections: File (format, JPEG quality, bit depth, color space), Size (resize, output sharpening), Save to (destination folder, existing-file policy), Export button

## 2. Unified export state

- [ ] The module holds the queued photo IDs as UI state; a new handoff replaces the queue
- [ ] Export settings render from the `Settings` struct in the module only; selecting a builtin preset applies its values to the shown controls
- [ ] The Settings window's Export section is removed

## 3. Handoff

- [ ] Develop's export action switches to the Export module and queues the open photo; the rfd save dialog path (`export_with_dialog`) is removed
- [ ] The Library's export action for the selection switches to the Export module and queues the selected photos; `MassExportDialog` (`mass_export.rs`) is removed

## 4. Execution

- [ ] One queued photo exports via `ExportJob`, several via `export_photos`, both as background tasks with status reporting as today
- [ ] Destination folder + generated file names, existing-file policy, and originals protection behave as they do today
- [ ] Manual check: single and batch exports produce the same files as before the change, for every builtin preset

## 5. Review

- [ ] `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --all-targets`
- [ ] `docs/roadmap.md` status updated
