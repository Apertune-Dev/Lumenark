# Design: Undo in the Library

## Steps

Every action of the user is one step, no matter how many photos it changes. The last 100 steps are
kept in memory until the application closes or another catalog is restored. A new change clears
what could be redone. An action that changes nothing is not a step.

A step contains only the values that it changed, before and after. Undoing sets a value back only
if it is still the one that the step set. Anything that changed it since, for example a sidecar that
was read, stays.

Steps are independent of the edit history of Develop. In Develop and Export, undo changes edits. In
the Library, it changes the library, including ratings that were given in Develop.

## Removed photos

The rows of removed photos are copied to temporary tables of the connection before they are deleted:
the photo with its edits and metadata, its history, its folders and keywords, the JPEG file of a
pair, and the state of its sidecar. Large histories are not kept in memory this way. SQLite deletes
these tables when the connection closes, so they need no migration and are never part of a backup.

The catalog may have changed before the photos are restored:

- **The file was imported again:** the restored photo becomes a virtual copy of it, so neither loses
  its edits
- **A folder or keyword was deleted:** the photo is restored without it
- **A keyword was merged into another one:** the photo is restored without it, and gets it back when
  the merge is undone

Catalog-only removal and undo never delete sidecars. After a photo was restored,
its sidecar is written again. The separate confirmed OS trash action can move
sidecars with their photos; it creates no undo step and clears older library
undo/redo history so missing photos cannot be restored.

## Deleted folders and keywords

Deleting them can be undone, too, and their IDs are never used again. See
[Undo for Folders and Keywords](../2026-12-24-undo-folders-keywords/design.md).
