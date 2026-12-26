# Proposal: Import View

**Status: implemented**

## Why

Importing photos today happens through a modal dialog (`import_dialog.rs`)
opened from the Library's "Import photos…" button. The dialog offers the
source, destination, and copy/move choices, but it shows no photos: the
user cannot see what will be imported, select a subset, or filter the
list before committing. The unified Export module set the pattern of
doing such tasks in a view inside the main window instead of a dialog,
and the Library grid already provides the thumbnail grid to model the
photo list on.

The `image-import` spec covers the underlying behavior (sources,
copy/move with verified deletion, duplicate detection, background
queue), but nothing specifies the import user interface. This change
specifies the Import view.

## What Changes

1. **Import view in the Library module** — an Import action in the
   Library opens a view inside the main window, over the library grid.
   A close/cancel button and the Esc key close it and return to the
   Library grid.
2. **Thumbnail grid of candidates** — the view lists the photos
   available at the chosen source as a thumbnail grid, modeled on the
   Library grid. All photos are selected by default; Select all and
   Select none buttons quickly select or deselect everything; only the
   selected photos are imported when the user clicks Import.
3. **Source, destination, and transfer choices** — the view offers the
   source (folder, or camera / mass storage, like the current dialog),
   the destination folder, and the choice between copying and moving
   (moving removes the source file only after its copy was verified,
   per the Non-Destructive Guarantee).
4. **Virtual folder organization** — the user can choose to create a
   new virtual folder in the catalog that the imported photos are
   organized into.
5. **Filters** — the view can show only photos not yet imported into
   the catalog, and can filter the grid by file format (or show all
   formats) when the source contains several.

## Impact

- **Specs:** adds one requirement ("Import View") to the `ui-framework`
  spec. The `image-import` spec's requirements are unchanged; they
  cover the underlying behavior this view exposes.
- **Services:** needs a way to list the photos available at a source
  (with format and already-imported status) without importing them —
  the current import job scans only while importing. See `design.md`.
- **App:** the import dialog's setup step is replaced by the view; the
  background import job, progress reporting, and duplicate handling
  stay as they are.
- **No new dependencies.**
