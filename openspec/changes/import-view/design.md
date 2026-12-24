# Design: Import View

## Current state

- The Library's "Import photos…" button (`library_view.rs`) opens
  `import_dialog.rs`: a modal dialog with the source choice (folder,
  camera via `find_devices` / `is_on_camera`), destination, and the
  `ImportSettings` choices — include subfolders, copy files vs leave in
  place, destination folder, by-date subfolders, remove source.
- The services layer already does the heavy lifting: `ImportJob`,
  `ImportOptions`, `ImportSource`, `Destination`, duplicate detection
  by BLAKE3 content hash, background execution with progress, and
  verified removal of sources when moving.
- The Library grid (`library_view.rs`) renders thumbnails through
  `ThumbnailTextures` and paints photos with `paint_photo` — the model
  for the import grid.

## Target structure

- **Placement:** a sub-view of the Library module, not a dialog and not
  a switcher module. Library state gains an import-view mode; when
  active, the Library's central area shows the Import view instead of
  the grid. Esc and the cancel button leave the mode and return to the
  grid. (Esc currently clears the library selection; the Import view
  consumes it first while open.)
- **Candidate scanning (main services work):** the view needs the list
  of photos at a source *before* importing. Today the scan happens
  inside the import job. Add a services API that scans a source and
  returns candidates — path, file name, format, size, and whether the
  content hash already exists in the catalog — without importing
  anything. The Import view renders these candidates; the existing
  import job then imports the selected ones.
- **Grid:** reuse the Library grid's thumbnail machinery
  (`ThumbnailTextures`, `paint_photo`) for the candidate list, with a
  selection model on top: a set of selected candidate paths, defaulting
  to all. Select all / Select none operate on the *filtered* list, so
  the buttons do what the user sees.
- **Controls** (a side panel or a bar above the grid, following the
  Export module's section style):
  - Source: folder picker, or camera / mass storage from the detected
    devices, like the current dialog.
  - Destination folder picker (required before Import, like today).
  - Copy vs move radio; move keeps the verified-delete behavior.
  - "Create virtual folder" checkbox + name field; when set, the import
    creates the folder in the catalog and adds the imported photos to
    it. The existing by-date and include-subfolders choices stay
    available as they are today.
  - Filters: "Only new photos" checkbox (uses the candidate's
    already-imported status from the scan) and a format combo (All
    formats + one entry per format present at the source).
  - Import button, enabled when the destination is chosen and the
    selection is non-empty; imports only the selected candidates.
- **What stays:** the background import job, progress reporting,
  cancellation, duplicate-handling options, and camera detection are
  unchanged; the dialog's setup step is replaced by the view, while the
  progress UI remains.

## Decisions made while implementing

- **Files can still stay where they are.** The `image-import` spec requires this mode, so the
  view has three choices: leave, copy, and move. A destination is only required for the last two.
- **The scan is one object that lives as long as the view.** A camera cannot be opened twice, so
  the same thread lists the photos and gets their thumbnails. The import waits until it has
  ended. Thumbnails are only created for photos that are visible.
- **The list appears before the photos were compared with the library.** Comparing the content
  means reading every file, which takes minutes for a full card. Photos count as new until then,
  and the view shows the progress.
- **Photos on a USB camera are recognized by name, size, and time.** Comparing their content
  would mean downloading all of them. If in doubt, a photo counts as new. The import still
  compares the content, so nothing is imported twice.
- **Only photos that are visible are imported.** A photo that is selected but hidden by a filter
  stays where it is. The button shows the number of photos.
- **The new virtual folder is created with the first photo**, inside of the chosen folder if
  there is one. If a folder with this name exists, the photos are added to it.

## Open points

- RAW+JPEG pairs from the same shot appear as separate grid entries
  (the format filter operates on files, as specified). Grouping pairs
  into one selectable photo is a possible follow-up.
- Thumbnails of USB cameras are shown as the camera provides them, which can be sideways for
  portrait photos. Some cameras have none for RAW files.

## Testing

- Services: the scan lists supported files with correct formats and
  already-imported status; unsupported files are skipped.
- App: manual check of the full flow — open, filter, select, import a
  subset, move vs copy, virtual folder creation, Esc/cancel return.
- `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets
  -- -D warnings`, `cargo test --workspace --all-targets`.
