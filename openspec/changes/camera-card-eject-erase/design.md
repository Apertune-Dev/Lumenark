# Design: Eject and Erase Memory Card After Import

See ADR-017 for USB camera import with `mtp-rs`, ADR-036 for the rules about moving files after
import, and the "Import from Camera" requirement in `openspec/specs/image-import/spec.md` for the
existing behavior.

## Two Source Kinds

The import distinguishes two kinds of sources, and the new options apply differently to each:

| Source | Appears as | Eject | Erase all data |
|---|---|---|---|
| Memory card / camera as drive | A volume with a `DCIM` folder | Yes | Yes |
| Camera / phone via USB (MTP/PTP) | No drive; files are listed with `mtp-rs` | No | Yes |
| Folder on disk | A folder | No | No |

## Eject Memory Card After Import

- Offered only when the source is a memory card or camera that appears as a drive (recognized by
  its `DCIM` folder). Not offered for USB cameras (MTP/PTP) or folders on disk.
- A checkbox in the import dialog, near the destination choices. Off by default. The choice is
  remembered like the other import settings.
- The eject runs after the import job finishes, including any removal of source files. It runs
  on all storages of the source (a card reader can hold more than one card).
- The eject uses a platform backend behind a `VolumeEjector` trait in `lumenark-services`, like
  `TrashMover` (ADR-036):
  - **Linux:** `udisks2` (`udisksctl unmount` and `udisksctl power-off`) when available, falling
    back to `umount`. No new dependency; calls the system tool.
  - **macOS:** `diskutil eject` via `std::process::Command`. No new dependency.
  - **Windows:** `FMIFS` / `SetupAPI` through a small `unsafe` wrapper, or the
    `eject`-style crate if one fits the license rules (ADR-007).
- If the eject fails (for example because another program has a file open on the card), the
import report says so. The import itself is not marked as failed; the photos are safe in the
  library.
- If the user chose to erase the card (below), ejecting happens after the erase.

## Erase Card After Import

This is a separate choice from the existing "Move them to a folder" (which deletes only the
imported files, one by one, after verifying each copy). "Erase card" deletes everything on the
card.

### When It Is Offered

- Only for camera sources (memory card as drive, or USB camera via MTP/PTP). Not for folders on
  disk.
- Only when every photo on the card was imported: no skipped files, no failed files, no files
  left out by the user's selection, no duplicates that were skipped. If anything on the card was
  not imported, the option is disabled with a hint explaining why.
- Not offered through MCP (ADR-036: destructive actions are not exposed to assistants).

### How It Works

- A radio button in the import dialog with three choices for camera sources:
  1. **The source stays as it is** (existing)
  2. **Delete imported photos** (existing "Move them to a folder": each imported file is deleted
     after its copy is verified)
  3. **Erase the whole card** (new: everything on the card is deleted after the import)
- Choosing "Erase the whole card" shows a confirmation dialog that names the card, says how many
  files will be erased, and warns that this cannot be undone. The import does not start until the
  user confirms.
- The erase runs as the last step of the import job, after all files are transferred and verified.
  For a memory card as drive, it deletes all files in `DCIM` (and `PRIVATE` for cameras that
  store videos there). For a USB camera, it deletes every object on every storage.
- The erase is all-or-nothing per file: each file is deleted independently, and failures are
  listed in the import report. There is no trash and no undo; erased files are gone.
- After erasing, the card is ejected if the user chose that too.

### Safety

- The erase only runs after every file on the card has been imported and verified. The check is
  the same one that "Continue Interrupted Imports" uses: the library, the copy, and the source
  must confirm that each photo is safe.
- If the import is interrupted and later continued, the erase only runs when the continued import
  finishes and the card still has no unimported photos.
- If another memory card is in the camera when an import is continued (different photos with the
  same names), the erase does not run. The system cannot know that the new card was fully
  imported.

## Not in This Change

- Ejecting USB cameras (MTP/PTP). They have no volume to eject.
- Formatting the card (writing a new filesystem). Erasing deletes the files; formatting is a
  function of the camera.
- Erasing folders on disk.
- MCP commands for erasing or ejecting.
