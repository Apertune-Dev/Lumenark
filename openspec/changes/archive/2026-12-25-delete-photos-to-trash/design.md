# Design: Delete Photos to the OS Trash

## Architecture

| Part | Location |
|---|---|
| File planning, safety checks, trash execution, and reports | `crates/lumenark-services/src/trash.rs` |
| Library reload and undo-history invalidation | `crates/lumenark-services/src/library.rs`, `library_steps.rs` |
| Existing sidecar discovery | `crates/lumenark-services/src/sidecar.rs` |
| Context-menu action, confirmation, and failure dialog | `crates/lumenark-app/src/library_view.rs` |
| OS trash adapter | `SystemTrash` in `lumenark-services` |
| Architectural exception | ADR-036 in `docs/architecture-decisions.md` |

Workflow logic stays in `lumenark-services` (ADR-011). The app only presents the
action and reports the result. No MCP tool is added.

## Dependency

Add `trash = "5.4.2"` to the workspace and `lumenark-services`. It is MIT
licensed and supports Linux, macOS, and Windows. crates.io marks it
unmaintained, so `SystemTrash` implements a small public `TrashMover` trait and
contains no workflow logic:

```rust
pub trait TrashMover {
    fn move_to_trash(&self, path: &Path) -> std::io::Result<()>;
}
```

Tests use a fake mover that renames files into a temporary directory and can
inject failures. Tests never use the real system trash. A future maintained
backend can replace `SystemTrash` without changing planning or catalog rules.
The dependency and its maintenance risk are recorded in
`docs/dependencies.md`; generated notices are refreshed.

## Planning and Shared Files

1. Read selected `ImageRef`s without loading edit graphs and deduplicate IDs.
2. Group IDs by original path. All virtual copies of one original form one
   deletion unit.
3. Before moving anything, inspect all catalog entries. If an original or
   cataloged companion is referenced by an ID outside that unit, block the
   affected unit and explain that every virtual copy/reference must be selected.
   This check covers unselected variants and references in another selected
   group.
4. Collect existing sidecars with the same naming rules used by the sidecar
   workflow: both `<filename>.xmp` and `<original-filename>.xmp`. The separate
   fallible `find_all` path enumerates every case variant found on disk without
   changing the existing reader/writer `find` behavior. Directory, entry, and
   metadata errors block the affected unit rather than producing a partial
   plan. Names are compared as OS strings, never through lossy Unicode. The
   legacy reader/writer path keeps its original stable mtime ordering; only the
   deletion path adds a deterministic path tie-break. Collect sidecars for the
   original and JPEG companion, and deduplicate only
   identical paths; distinct linked paths and physical collisions are rejected
   rather than silently skipped.
5. Require the original and every cataloged companion to be accessible regular
   files. A missing/inaccessible primary file blocks that unit before any of
   its files are moved. Sidecars are optional.
6. Check each candidate sidecar against other originals/companions in every
   folder, including unselected catalog entries. Physical identity checks cover
   symlinks, hard links, and case aliases, including cross-directory links.
   Physical-identity inspection errors are returned and block the affected
   units; they are never treated as proof that files are distinct. A sidecar
   discovered for another photo blocks the affected units rather than being
   moved out from under that photo.

A candidate sidecar that is itself cataloged as a photo or companion is blocked
as ambiguous rather than deleted. Files are never permanently deleted as a
fallback.

## Execution and Consistency

For each unblocked unit:

1. Replan the unit against a fresh complete catalog snapshot and the current
   filesystem before moving anything. This rechecks IDs, paths, companions,
   sidecars, outside references, and physical aliases. Move sidecars and the
   JPEG companion first, and the original last. Keeping the original until last
   leaves the primary photo available if an earlier operation fails. Compare
   the complete snapshot again before every file move and stop the unit when a
   catalog reference changes.
2. If a move fails, keep all catalog IDs for that unit, record the original
   path, reason, and every file already moved, then continue with the next
   unit. Filesystem operations cannot be rolled back atomically.
3. Call `Catalog::delete_images_if_unchanged` for all IDs in the unit. Its
   immediate write transaction rechecks the exact variant set and compares the
   complete planning snapshot of every cataloged ID, original, and companion
   before deleting. This catches a new outside owner of an original, companion,
   or sidecar as well as changes to the selected rows. A changed catalog keeps
   its entries and reports the moved files. This deliberately does not use
   `remove_images`, so no undo copy is created. The existing schema trigger
   removes the companion row after the last variant is deleted.
4. If catalog deletion fails, report that the files were moved but the catalog
   update failed. Do not claim success or hide the inconsistency.

The report contains removed catalog IDs, the number of files moved, one failure
per blocked/failed unit, and any post-move library refresh error. The UI shows a
scrollable failure dialog with reasons and already-moved paths; successful units
remain removed. A refresh error is returned with the report rather than
discarding it, so app cleanup still runs.

After any file moves, clear both library undo and redo stacks and forget their
temporary removed-row copies. This prevents older actions from restoring a photo
whose files were trashed. Reload the library, close removed open/compare/export
sessions, invalidate pending open/read-ahead/compare results, clear thumbnails
and selection through the existing removal cleanup, and refresh missing-file
state. Removed IDs are explicitly removed from the grid and selection even if
that reload fails. A pending-removal set filters those IDs on every stale-grid
refresh until a successful reload clears it, and a failed reload remains marked
outdated so a later frame retries it. Old thumbnail results for removed entries
are ignored.

The initial implementation runs synchronously after confirmation. The app
refuses the action while imports, watched-folder workers, exports, sidecar
writers, main/compare/read-ahead loads, or thumbnail workers are active, and
asks the user to retry when they finish. This prevents those writers from adding
shared references, recreating an XMP, reading a moved original, or completing an
old thumbnail after cleanup. The service also replans each unit, revalidates the
complete catalog file-reference snapshot before every file move, and repeats
that check in the commit transaction for other frontends and external writers.
Pending load results are invalidated after success, and `open_loaded`
rejects a stale variant instead of reimporting it. A future background
implementation must preserve these guards and revalidation.

## Confirmation and Recovery

The context-menu item is separate from **Remove from the library…** and shows a
warning triangle. Its modal states:

- files move to the OS trash/recycle bin, not permanent erasure;
- originals, existing XMP sidecars, and RAW+JPEG companions are included;
- catalog entries and their edits/metadata are removed after successful moves;
- Lumenark cannot undo the action and clears library undo/redo history;
- a failure can leave earlier files in the trash and will be reported;
- active imports, watched folders, exports, sidecar writers, and photo loads
  must finish before the action can run;
- recovery uses the OS trash followed by reimport.

Cancel, Escape, and closing the modal perform no service call. The existing
Delete shortcut remains catalog-only. Trash-unavailable and permission errors
are failures; permanent deletion is never a fallback.
