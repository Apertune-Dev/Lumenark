# Design: Drag and Drop Import

## How the drop reaches the app

egui 0.38 delivers OS file drops in `RawInput::dropped_files`
(`Vec<DroppedFileHandle>`, a shared `dyn DroppedFile`). On native platforms
`DroppedFile::path()` is the absolute path; egui never reads the contents.
`LumenarkApp::ui` reads them once per frame with
`ctx.input(|i| i.raw.dropped_files.clone())`, next to the other `handle_*`
calls, before the module UI is drawn so the import view opens in the same frame.

A drop is accepted only when all of these hold:

- `self.module == Module::Library` (drops on Develop, Export, Print do nothing)
- no import is running (otherwise the existing `ImportWaitFinished` message shows)
- the import view is not open already (the user is in the import flow; the drop is
  ignored rather than replacing the source under them)

The dropped paths are partitioned into directories and files:

- exactly one path, a directory → the import view opens with that folder as source
  (the existing folder flow, `ImportView.source` pre-filled)
- only files → the import view opens in the new files mode
- anything else (mixed, or several folders) → a status message asks for files or a
  single folder; nothing opens

## A files source in the services

`ImportSource` in `lumenark-services::import::photo_import` gains a third variant:

```rust
pub enum ImportSource {
    Folder(PathBuf),
    Camera(UsbCamera),
    /// Single files on disk, for example dropped from a file browser.
    Files(Vec<PathBuf>),
}
```

Everything downstream keys off this enum, so the variant carries the feature
through the whole pipeline instead of bolting a parallel one on:

- **Scanning** (`import/scan.rs`): `Scanner::scan_folder` is split into the part
  that finds files (`find_at_source`) and a shared `scan_found` tail that builds
  candidates, pairs, duplicate checks, and thumbnails. A new `scan_files` builds a
  `FoundFiles` from the explicit list via a new `find_files` in
  `import/photo_import/sources.rs` and calls the same tail. `find_files` marks
  missing paths as failed and counts unsupported formats, exactly like
  `find_photos` does for folders; videos are filtered by the caller when
  `includes_videos` is off, as with folders. Export folders of projects are not
  left out: the user picked these files one by one, so an explicit drop wins over
  the automatic exclusion. `ImportScan::start` gains the match arm.
- **Options check** (`check_options` in `photo_import.rs`): `Files` without a
  destination (reference mode) is allowed only when no file `is_on_camera`,
  mirroring the folder rule; with a destination the existing absolute/not-on-camera
  checks apply. This keeps the spec rule that a catalog entry never refers to a
  file on a camera or memory card.
- **Recorded jobs** (`import/photo_import/recorded.rs`): the local `Source` enum
  gains `Files`. `import_recorded` calls a new `find_in_files` (the fallback that
  fills the job's file list when it is empty, mirroring `find_in_folder`), computes
  `Origin.folders` per file from its own parent folder
  (`source_folders(parent, path)` yields the parent folder name, so "recreate
  folders" files each photo under its parent folder's name), and reuses
  `import_from_folder` unchanged — it already works per file path, including copy,
  verify, and remove-source semantics.
- **Unrecorded runs** (`ImportJob::run` in `photo_import.rs`): a new `import_files`
  mirrors `import_folder`, taking the files from `options.selection` when set and
  from `find_files` otherwise, with per-file parent folders as origins.
- **Stored jobs** (`import/jobs.rs`, `import/jobs/store.rs`):
  `StoredImportSource::Files(Vec<StoredPath>)` is added with `find()`, `Display`,
  and the conversions in `StoredImportOptions::new`/`to_options`. `Display` shows
  the distinct parent folders joined with ", " (raw path values, like the folder
  variant shows its path; no user-facing sentence is built in the services).
  `check_available` reports the first pending file whose path is missing as
  `SourceMissing`, so an interrupted import on an unplugged drive stays
  interrupted and says which file is missing.
- **Format version**: `CURRENT_VERSION` in `jobs.rs` increases from 1 to 2, because
  older versions cannot deserialize the new variant. `store::parse` upgrades
  version 1 by deserializing it as before and stamping version 2, per the versioning
  rule in `jobs.rs`. Jobs of version 1 never contain the new variant, so the
  upgrade is lossless.

## The import view in files mode

`ImportView` in `lumenark-app::import::view` gains `files: Option<Vec<PathBuf>>`.
When it is `Some`:

- `chosen_source` returns `ScanOptions` with `ImportSource::Files` and
  `include_subfolders: false`; the scan-equality check keeps working because
  `ImportSource` is `PartialEq`.
- `ui_source` shows a localized count of the dropped files instead of the folder
  text field and the device list; the "include subfolders" checkbox is hidden (it
  means nothing for single files).
- `is_on_camera()` also sees dropped files, so a file on a memory card forces copy
  mode and a destination, like a camera source does. The check runs once when the
  view opens and is cached in `is_camera`, because `is_on_camera` stats the disk and
  must not run in every frame.
- Everything else — photo grid, duplicate review, presets, virtual folder choice,
  project folder suggestion, start button — is shared with the folder flow.
  `start_import` needs no change: it already passes `selection` (the chosen
  files) and the scanned source into `ImportOptions`, and
  `StoredImportJob::new` records the file list from the selection.

`LumenarkApp` gets `open_import_view_for_drop(ctx, folder, paths)` next to
`open_import_view`, which fills `ImportView.source` (single folder) or
`ImportView.files` (files) before the first scan.

## Localization

New message ids in `localization/messages.rs` with texts in `locales/en.ftl` and
`locales/de.ftl` (German stays complete, per `docs/translating.md`):

- a plural label for the source panel: "1 dropped file" / "N dropped files"
- a status message for a drop that mixes files and folders

No hover overlay is built in this change; it is listed as out of scope in the
proposal.

## Tests

- services: `find_files` (supported, unsupported, missing), `scan_files` candidates
  and pairs, `check_options` for `Files` (reference allowed on disk, rejected on a
  card, destination rules), recorded import of a `Files` source in reference and
  copy mode, resume of an interrupted `Files` job, missing-file reporting in
  `check_available`, stored round-trip of the new variant, and the version 1 → 2
  upgrade in `store::parse`.
- app: the drop partition (single folder, files, mixed) as a pure function with
  unit tests; localization registry coverage is enforced by the existing tests.
