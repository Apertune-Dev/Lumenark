# Proposal: Eject and Erase Memory Card After Import

**Status:** requirements only. Nothing is implemented. Work starts after the proposal and the deltas are reviewed.

## Why

- After importing from a memory card that appears as a drive, users must eject it safely before
  unplugging it. The system does not offer this; users must switch to their file manager.
- The existing "Move them to a folder" option deletes only the files that were imported. Users
  often want to erase everything on the card after a shoot (formatting it in the camera is the
  common workflow), not just the imported files. Photos that were skipped, failed, or left out
  stay on the card with no way to clear them from within Lumenark.
- Cameras connected via USB (MTP/PTP) have the same gap: there is no way to clear the card from
  within Lumenark after import.

## What Changes

1. **Eject memory card after import:** for memory cards that appear as a drive (recognized by
   their `DCIM` folder), the import dialog offers to eject the volume after the import finishes.
   This is not offered for cameras connected via USB (MTP/PTP), which do not appear as a drive.
2. **Erase card after import:** the import dialog offers to erase all data from the memory card
   or camera after the import, as a separate choice from deleting only the imported files. This
   is a destructive action that requires explicit confirmation and is only offered when every
   photo on the card was imported.

## Out of Scope

- Ejecting cameras connected via USB (MTP/PTP). They do not appear as a drive and have no volume
  to eject. The connection is closed when the import ends.
- Formatting the card in the camera itself. That is a function of the camera.
- Erasing cards for imports from folders on disk. The source is the user's own disk.
- Commands for assistants (MCP). Destructive actions on a card are not exposed through MCP
  (ADR-036).

## Impact

- **ADR-036** (explicit OS trash is the only post-import file move) covers files on the user's
  disk. Deleting files from a camera or memory card is the source side of an import and is
  already allowed by the spec ("Remove photos from the camera"). This change extends that with
  an explicit erase-all option and adds ejecting the volume. No ADR changes.
- **ADR-017** (`mtp-rs` for USB import) already supports deleting individual files from a camera.
  Erasing all data uses the same delete command for every object on the storage.
- New localization strings in `en.ftl` and `de.ftl` for the new options and confirmation dialog.
- Platform-specific eject backends for Linux, macOS, and Windows, behind a trait in
  `lumenark-services` like `TrashMover` (ADR-036).
