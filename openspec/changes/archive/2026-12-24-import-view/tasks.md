# Tasks: Import View

## 1. Services: candidate scanning

- [x] A services API scans an import source (folder or camera) and returns candidates — path, file name, format, and already-imported status by content hash — without importing anything
- [x] Tests: the scan lists supported files with correct formats and already-imported status; unsupported files are skipped

## 2. View structure

- [x] The Library gains an Import view mode: an Import action opens it inside the main window; a close/cancel button and Esc close it and return to the Library grid
- [x] The view shows a thumbnail grid of the candidates, modeled on the Library grid

## 3. Selection

- [x] All candidates are selected by default; Select all and Select none buttons select/deselect the filtered list
- [x] The Import button imports only the selected candidates and is disabled when the selection is empty or no destination is chosen

## 4. Choices and filters

- [x] Source choice (folder, camera / mass storage), destination folder, and copy vs move radios are wired to the import options; move keeps verified deletion
- [x] "Create virtual folder" checkbox + name field organizes the imported photos into a new catalog virtual folder
- [x] "Only new photos" filter hides candidates already in the catalog; format filter shows one format or all

## 5. Cutover

- [x] The import dialog's setup step is replaced by the view; the background job, progress UI, and duplicate handling stay

## 6. Review

- [x] Checked on Linux: open, filter, select a subset, import; move vs copy; virtual folder; Esc/cancel return
- [x] `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --all-targets`
- [x] `docs/roadmap.md` status updated
- [ ] Check by hand with a real camera and memory card, on Windows, and on macOS

## Archived

The open checks by hand are in [`docs/release-checklist.md`](../../../../docs/release-checklist.md).
