# Proposal: Erase Memory Card After Import

**Status:** requirements only. Nothing is implemented. Work starts after the proposal and the deltas are reviewed.

## Why

- The existing "Move them to a folder" option deletes only the files that were imported. Users
  often want to erase everything on the card after a shoot (formatting it in the camera is the
  common workflow), not just the imported files. Photos that were skipped, failed, or left out
  stay on the card with no way to clear them from within Lumenark.
- Cameras connected via USB (MTP/PTP) have the same gap: there is no way to clear the card from
  within Lumenark after import.

## What Changes

- **Erase card after import:** the import dialog offers to erase all data from the memory card
  or camera after the import, as a separate choice from deleting only the imported files. This
  is a destructive action that requires explicit confirmation and is only offered when every
  photo on the card was imported.

## Out of Scope

- Ejecting memory cards, which is [implemented](../archive/2027-01-01-eject-memory-card/proposal.md).
- Formatting the card in the camera itself. That is a function of the camera.
- Erasing cards for imports from folders on disk. The source is the user's own disk.
- Commands for assistants (MCP). Destructive actions on a card are not exposed through MCP
  (ADR-036).

## Impact

- **ADR-036** (explicit OS trash is the only post-import file move) covers files on the user's
  disk. Deleting files from a camera or memory card is the source side of an import and is
  already allowed by the spec ("Remove photos from the camera"). This change extends that with
  an explicit erase-all option. No ADR changes.
- **ADR-017** (`mtp-rs` for USB import) already supports deleting individual files from a camera.
  Erasing all data uses the same delete command for every object on the storage.
- New localization strings in `en.ftl` and `de.ftl` for the new options and confirmation dialog.
