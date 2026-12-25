# Proposal: Delete Photos to the OS Trash

## Why

The Library can currently remove photos from the catalog, but their original
files always stay on disk. Users also need an explicit way to discard selected
photos completely. This must not weaken the non-destructive editing model or
make the existing catalog-only removal ambiguous.

## What Changes

- Add a separate right-click action for selected photos, marked with a warning
  triangle, that moves their files to the operating system trash/recycle bin.
- Include the original photo, existing XMP sidecars in both supported naming
  conventions, and the JPEG companion of a RAW+JPEG pair, including its
  sidecars.
- Require a distinct confirmation that explains the file scope, catalog
  removal, lack of application undo, and possible partial failure.
- Block a photo when an unselected catalog entry or virtual copy shares its
  original or companion file.
- Process each original/pair as one unit. Remove its catalog entries only after
  all existing files reach the trash; report failures and already-moved files
  while continuing with other photos.
- Keep the existing Delete shortcut and **Remove from the library…** action
  catalog-only and undoable.
- Clear library undo/redo history after a successful filesystem deletion so an
  older step cannot restore catalog rows for files that are no longer present.
- Add ADR-036 to supersede ADR-015's blanket prohibition on moving files after
  import with this narrow, confirmed exception.

## Decisions

- Use the OS trash/recycle bin, never permanent erasure. If the OS trash is
  unavailable, report the failure and do not fall back to permanent deletion.
- Use the MIT-licensed `trash` crate behind a replaceable `TrashMover` service
  trait. The crate is cross-platform but marked unmaintained; isolation limits
  the impact and permits a maintained replacement without changing the
  workflow. Its license does not restrict commercial use of user works.
- A missing original or cataloged pair partner blocks that photo before any of
  its files are moved. Optional sidecars may be absent.
- Filesystem deletion is not exposed through MCP and is not added to library
  undo. Recovery is through the operating system and reimport.
- Active imports, watched folders, exports, sidecar writers, and photo/thumbnail
  loads must finish first. Catalog revalidation and stale-load invalidation
  protect against concurrent changes and queued results.

## Not in This Change

- Permanent deletion or emptying the trash.
- Automatically deleting files, duplicates, or rejected photos.
- Deleting unrecognized companion formats or arbitrary files in a folder.
- Changing import, develop, export, virtual-folder, or catalog-only removal
  behavior.
- Exposing this destructive operation as an MCP tool.
