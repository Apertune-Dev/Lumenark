# Tasks: Drag and Drop Import

## Specification and review assumptions

- [x] Define drop targets (Library module only), confirmation through the import
  view, single-folder drops, mixed-drop feedback, and the files source in the
  import pipeline
- [x] Record the interpretation that every drop opens the pre-filled import view
  instead of importing immediately: duplicate resolution, destination, and presets
  need the user, and no existing spec allows a user-driven import without them
- [x] Record that a hover overlay while dragging is out of scope for this change
- [x] Record that dropped files win over the automatic exclusion of project export
  folders, because the user picked them one by one
- [x] Record that "recreate folders" files each dropped photo under its own parent
  folder's name
- [x] Record that the stored-job format version increases from 1 to 2 with an
  upgrade path for version 1

## 1. Services: a files source

- [x] Add `ImportSource::Files(Vec<PathBuf>)` in `lumenark-services` and handle it
  in `check_options` (reference only when no file is on a camera, destination rules
  as for folders)
- [x] Add `find_files` in `import/photo_import/sources.rs` (supported, unsupported,
  missing files) and `Scanner::scan_files` in `import/scan.rs`, sharing the
  candidate/check/thumbnail tail with `scan_folder`
- [x] Handle `Files` in recorded jobs (`recorded.rs`): file-list fallback,
  per-file parent folders as origins, reuse of `import_from_folder`
- [x] Handle `Files` in unrecorded runs (`ImportJob::run` with a new
  `import_files`, sharing the loop with `import_folder` in `import_found`)
- [x] Add `StoredImportSource::Files` with `find`, `Display`, conversions, and
  `check_available` reporting the first missing pending file
- [x] Increase the stored-job version to 2 and upgrade version 1 in
  `store::parse`
- [x] Test all of the above, including resume of an interrupted files import and
  the version upgrade

## 2. App: drops on the Library

- [x] Read `raw.dropped_files` once per frame in `LumenarkApp::ui` and partition
  the paths (single folder, only files, mixed) as a pure, tested function
- [x] Accept drops only on the Library module, with no import running and no import
  view open; show the existing wait message while an import runs and the new
  message for mixed drops
- [x] Open the import view pre-filled: folder source for a single dropped folder,
  files mode for dropped files

## 3. App: the import view in files mode

- [x] Add `ImportView.files` and return `ImportSource::Files` from
  `chosen_source`
- [x] Show the localized count of dropped files instead of the folder field and
  device list; hide "include subfolders"
- [x] Mark dropped files on a card as on a camera when the view opens (cached in
  `is_camera`, not checked in every frame), so cards force copy mode
- [x] Add the new message ids and the texts in `en.ftl` and `de.ftl`

## 4. Finish

- [x] Run `cargo fmt --all -- --check`,
  `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo test --workspace --all-targets`, and
  `python3 scripts/check_docs.py`
- [x] Archive the change: merge the delta into `openspec/specs/image-import/spec.md`
  and move the folder to `openspec/changes/archive/2026-12-30-drag-and-drop-import/`
