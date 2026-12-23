# Proposal: Milestone 8 — Library

## Why
Lumenark could only open one photo at a time through a file dialog. There was no way to
see, find, or organize photos.

## What Changes
- Import from folders and memory cards in the background. Files stay where they
  are, or are copied or moved to a folder that is given for the import
- The Library is the first screen, with a grid of thumbnails
- Virtual folders. A photo can be in several of them, and no file is moved (ADR-015)
- Star ratings, color labels, flags, and a filter

## Specs
The project owner changed the folder model. The requirements were changed directly in
`openspec/specs/library` and `openspec/specs/image-import`, so there are no delta specs:

- Virtual folders replace collections and the tree of folders on disk
- The mode of an import alone decides whether files are copied. Before, the default
  folder decided it as well
- An import may delete source files, if the user chose it and the copy was verified.
  Before, "Import from Camera" and "Non-Destructive Guarantee" did not say how photos
  get off a camera

## Not in this milestone
USB cameras, RAW files, keywords, smart folders, projects, loupe and compare views,
import presets, and watch folders.
