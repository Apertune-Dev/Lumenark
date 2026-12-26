# ADR-036: Explicit OS Trash Is the Only Post-Import File Move

**Status:** Accepted
**Date:** 2026-12
**Supersedes:** ADR-015 (only its blanket prohibition on moving files; virtual folders are unchanged)

## Context
Users need a way to discard selected photos completely, not only remove their
catalog entries. ADR-015 said that the application never moves a file after
import. A blanket exception would make virtual-folder organization unsafe, while
permanent erasure would make a mistake unrecoverable.

## Decision
1. **Virtual organization remains non-destructive.** Folders, keywords,
   projects, ratings, and catalog-only removal never move or delete files.
2. **One explicit exception:** a separate warning-marked right-click action,
   confirmed by the user, moves selected originals, existing XMP sidecars, and
   stored RAW+JPEG companions to the OS trash/recycle bin. It never falls back
   to permanent erasure and is not exposed through MCP.
3. **Shared files are protected.** Every virtual copy/reference must be selected;
   missing primaries and ambiguous sidecars block their unit before any move.
4. **Failures are visible.** Each original/pair is independent. Files move before
   their catalog rows are deleted in a separate transaction. Partial moves and
   catalog failures are reported with already-moved paths.
5. **No application undo:** successful filesystem moves clear library undo/redo
   history. Recovery is through the OS followed by reimport; restoring files does
   not restore deleted catalog edit graphs or metadata.
6. The OS backend sits behind `TrashMover` in `lumenark-services`, so the
   currently unmaintained MIT-licensed `trash` crate can be replaced without
   changing the safety workflow.
7. Active imports, watched folders, exports, sidecar writers, and photo/thumbnail
   loads must finish before deletion. Catalog revalidation, fail-closed
   physical-alias checks, and stale-load invalidation protect against concurrent
   changes.

## Rationale
- **Recoverable:** the OS trash is safer than permanent erasure
- **Explicit:** no organizing, editing, import, export, or MCP operation can move
  an original implicitly
- **Honest:** filesystem and SQLite operations cannot be atomic, so partial
  success is reported rather than hidden

## Alternatives Considered
- **Permanent deletion:** Rejected; a mistaken click could not be recovered
- **Only catalog removal:** Rejected; it does not let users discard files
- **Infer RAW+JPEG pairs from names:** Rejected; an unselected catalog photo
  could lose its file. Only stored companions are included
- **A background delete in this change:** Rejected initially; a stale preflight
  could race catalog changes. A future implementation must revalidate and
  exclude concurrent writers

## Consequences
- Originals can leave their imported folder only through the confirmed trash
  action; their contents are still never edited destructively
- OS restoration does not restore catalog state, so users must reimport
- The trash backend needs hand testing on Linux, macOS, and Windows and a
  maintained replacement or sustained ownership before release
- No catalog migration is needed; existing catalog-only removal and undo stay
  unchanged
