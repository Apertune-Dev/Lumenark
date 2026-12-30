# Proposal: Drag and Drop Import

**Status: approved; implementation in progress**

## Why

Users keep photos in folders of their operating system and often want exactly the
files they see in their file browser in Lumenark. Today they must open the import
view, type or browse to the folder, and select the files there. Dragging files from
the file browser of the operating system onto the Library is the fastest and most
natural way to say "import these", and users expect it from every modern photo
application.

## What Changes

1. **Drop files onto the Library** — when the user drags image files from the file
   browser of the operating system and drops them on the Library module, the import
   view opens with exactly these files as its source. The user reviews the photos,
   the import options, and possible duplicates there, and starts the import with the
   usual button. Nothing is imported without this confirmation, so every existing
   rule about duplicates, destinations, and presets keeps its choices.
2. **Drop one folder** — dropping a single folder opens the import view with that
   folder as its source, like typing its path does today.
3. **A files source in the import pipeline** — the import services learn a source
   that is a list of files instead of a folder or a camera. Scanning, duplicate
   detection, RAW+JPEG pairing, copying or referencing, progress, cancellation, and
   continuing an interrupted import work for it like for a folder. Files that are
   dropped from several folders keep their own paths; no file is moved or changed
   unless the user chose a copy mode that says so.
4. **Clear feedback for unusable drops** — a drop that mixes files and folders, or
   that happens while an import is running, is answered with a message instead of
   being silently ignored. Drops on other modules than the Library do nothing.

## Out of Scope

- Importing without the confirmation of the import view (a "quick import" with the
  last settings). Duplicate resolution and the destination need the user, so every
  drop goes through the import view.
- Dropping onto other modules (Develop, Export, Print), onto single photos, or onto
  virtual folders to file the photos there.
- A hover overlay or other animation while files are dragged over the window.
- Watching the folders of dropped files for new photos (watch folders already exist).

## Impact

- **Specs:** adds a requirement to `image-import`.
- **Code:** `lumenark-services` gains the files source (`ImportSource::Files`,
  scanning, recorded jobs, stored jobs). `lumenark-app` reads the dropped files that
  egui delivers, opens the pre-filled import view, and shows the new texts.
- **Stored jobs:** the file format of recorded import jobs gains a variant for the
  files source. Its version increases from 1 to 2, and version 1 is upgraded when
  read, so interrupted imports of older versions still continue.
- **Localization:** new texts in `en.ftl` and `de.ftl`.
- **Dependencies:** none. egui already delivers dropped files with their absolute
  paths on Linux, macOS, and Windows.
- **Non-destructive guarantee:** unchanged. Dropped files are referenced in place or
  copied like any other import; dropping never modifies or moves an original.
