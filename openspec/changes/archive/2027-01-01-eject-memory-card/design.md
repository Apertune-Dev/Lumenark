# Design: Eject Memory Card After Import

## What Can Be Ejected

A drive with a `DCIM` folder: on Linux and macOS a mounted volume where the system puts drives, and on Windows a drive
letter of a removable drive. A copy of a card on the disk of the user has a `DCIM` folder too, so the folder alone is not
enough. A card that has the catalog or the new photos on it is never ejected.

## When

After the last file, and only if the import is complete. A stopped or interrupted import still needs the card. Failed files
do not prevent it, because the report lists them, and trying them again ejects the card again. The result is stored with the
import, so the history shows it too.

## How

`VolumeEjector` in `lumenark-services` hides the system, like `TrashMover` (ADR-036):

- **Linux:** `udisksctl unmount`, then `umount` if that fails
- **macOS:** `diskutil eject`
- **Windows:** locks the volume, dismounts it, and ejects the medium with `DeviceIoControl` of `windows-sys`, in a small
  `unsafe` wrapper

No new dependency.

## Different from the First Proposal

- **No `udisksctl power-off`:** it turns off the whole card reader, which is then gone until it is plugged in again
- **Not `FMIFS` or `SetupAPI` on Windows:** the first formats drives, and the second removes the whole reader. The project
  owner chose on 2027-01-01 to eject only the card
- **Only the cards of the source** are ejected, and not others in the same reader
