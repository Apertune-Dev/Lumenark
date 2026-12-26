# Tasks: Mass Export with Presets

## 1. WebP Export Format

- [ ] 1.1 Add `"webp"` feature to image crate in workspace `Cargo.toml`
- [ ] 1.2 Add `Self::Webp` to `is_exportable()` in `image_ref.rs`
- [ ] 1.3 Add `Self::Dng` to `is_exportable()` in `image_ref.rs`
- [ ] 1.4 Add WebP encode path in `encode.rs` using `WebPEncoder`
- [ ] 1.5 Add WebP quality field to `EncodeOptions`
- [ ] 1.6 Add WebP test in `encode.rs` tests
- [ ] 1.7 Add "webp" to export dialog filters in `app.rs`

## 2. DNG Export (Copy Original)

- [ ] 2.1 Add `copy_as_dng()` function in `lumenark-image` or `lumenark-services`
- [ ] 2.2 Handle DNG in `ExportJob::run()` — copy instead of encode
- [ ] 2.3 Add DNG test

## 3. Resize Support

- [ ] 3.1 Add `ResizeTarget` enum in `lumenark-core`
- [ ] 3.2 Add `resize.rs` in `lumenark-image` with Lanczos3 resize
- [ ] 3.3 Add `resize` field to `EncodeOptions` or `ExportJob`
- [ ] 3.4 Add resize tests

## 4. Export Presets

- [ ] 4.1 Create `export_preset.rs` in `lumenark-services`
- [ ] 4.2 Define `ExportPreset` struct
- [ ] 4.3 Define built-in presets (Instagram, Web, Print, etc.)
- [ ] 4.4 Add preset tests

## 5. Mass Export UI

- [ ] 5.1 Add `PhotoAction::Export` variant in `library_view.rs`
- [ ] 5.2 Add "Export…" to photo context menu
- [ ] 5.3 Create mass export dialog (preset picker + folder picker)
- [ ] 5.4 Wire up batch export via TaskManager
- [ ] 5.5 Add progress reporting in status bar

## 6. Polish

- [ ] 6.1 Update `docs/dependencies.md`
- [ ] 6.2 Update `docs/roadmap.md`
- [ ] 6.3 Run `cargo fmt --all -- --check`
- [ ] 6.4 Run `cargo clippy --workspace --all-targets -- -D warnings`
- [ ] 6.5 Run `cargo test --workspace --all-targets`

## Archived

Everything was implemented, but the tasks were never ticked off. WebP is only lossless.
