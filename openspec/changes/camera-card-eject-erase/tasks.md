# Tasks: Eject and Erase Memory Card After Import

## How This Was Understood

- **Eject** means unmounting and powering off the volume of a memory card that appears as a
  drive, so that it can be unplugged safely. It does not apply to cameras connected via USB
  (MTP/PTP), which do not appear as a drive.
- **Erase card** means deleting all data from the memory card or camera after the import, not
  just the files that were imported. It is a separate, more destructive choice from the existing
  "Move them to a folder" (which deletes only imported files, one by one, after verification).
- **Erase card** is only offered when every photo on the card was imported. If anything was
  skipped, failed, or left out, the option is disabled.

## 0. Before the Start

- [ ] Review and approve the proposal and the deltas for implementation
- [ ] Decide the Windows eject backend: own `unsafe` wrapper for `FMIFS`/`SetupAPI`, or a crate
  that fits ADR-007. Note the decision here.
- [ ] Decide whether erasing a card as drive deletes only `DCIM` and `PRIVATE`, or all files on
  the volume. Note the decision here.

## 1. Eject Memory Card After Import

- [ ] Define a `VolumeEjector` trait in `lumenark-services` with a method per storage/volume
- [ ] Implement the Linux backend (`udisksctl`, falling back to `umount`)
- [ ] Implement the macOS backend (`diskutil eject`)
- [ ] Implement the Windows backend (as decided above)
- [ ] Add a checkbox "Eject card after import" to the import dialog, shown only for memory cards
  that appear as a drive. Off by default, remembered like other settings.
- [ ] Run the eject after the import job finishes, on all storages of the source
- [ ] Report eject failures in the import report without failing the import
- [ ] Add localization strings to `en.ftl` and `de.ftl`
- [ ] Tests: eject is offered only for drive sources; eject runs after import; eject failure is
  reported

## 2. Erase Card After Import

- [ ] Add a third radio choice "Erase the whole card" for camera sources in the import dialog,
  next to "The source stays as it is" and "Delete imported photos"
- [ ] Disable the choice when not every photo on the card was imported, with a hint explaining
  why (skipped, failed, or left out files)
- [ ] Show a confirmation dialog that names the card, counts the files, and warns that erasing
  cannot be undone
- [ ] Implement the erase as the last step of the import job: for drive sources, delete all files
  in `DCIM` (and `PRIVATE`); for USB cameras, delete every object on every storage via `mtp-rs`
- [ ] Do not run the erase when an import is continued and the camera has a different card
  (photos with the same names but different content)
- [ ] Report erase failures per file in the import report
- [ ] Run the eject after the erase when both were chosen
- [ ] Add localization strings to `en.ftl` and `de.ftl`
- [ ] Tests: erase is offered only when all photos were imported; erase deletes everything on the
  card; erase does not run for a different card; erase failure is reported; erase + eject runs
  in the right order

## 3. Finish

- [ ] Merge the delta specs into `openspec/specs/`, archive the change, and move checks by hand
  with a real memory card and a real USB camera to `docs/release-checklist.md`
