# ADR-015: Files on Disk and Virtual Folders

**Status:** Superseded by ADR-036 only for the blanket post-import file-move prohibition
(virtual-folder decisions remain accepted; decided by project owner)
**Date:** 2026-12

## Context
Photos need a place on disk and an organization in the library. If both are the same
folder tree, a photo can only be in one place, and organizing means moving files.

## Decision
- **Files:** A photo is stored in one folder on disk. It is chosen when importing.
  Afterwards, the application does not move the file
- **Virtual folders:** All organization happens in the catalog. Moving a photo to a
  folder in the application only records that it is shown there. A photo
  can be in any number of folders

## Rationale
- **Safe:** Organizing photos cannot lose or overwrite a file
- **Flexible:** The same photo can be in a trip, a portfolio, and a client folder

## Alternatives Considered
- **Show the folders on disk and move files:** Rejected by the project owner
- **Folders on disk plus collections:** Rejected, two similar trees are confusing

## Consequences
- Virtual folders are not visible in other programs
- Files moved by other programs must be located again
- Smart collections and projects are special virtual folders
