# Design: Watched Folder

## Finding photos

`WatchedFolder` in `lumenark-services` lists the folder every second on a thread of its own (ADR-029).
It imports a file once its size and time have not changed for two seconds. If listing takes long, it
waits longer, so that slow network drives are not busy all the time.

Photos that are there at the start are left out, unless the user chooses otherwise. If the folder
disappears, watching continues, and photos that are known already do not count as new afterwards.

## Importing

Each batch is an `ImportJob` with a selection. Copies are verified, duplicates are skipped, and the
template is applied like in any other import. Files that fail are tried again, first after two seconds
and then less and less often, because a drive or another program can be the reason.

A file that changes after its import is imported again. If it was not copied, this has no effect. If
it was, the complete photo is added next to the incomplete one.

## RAW and JPEG

The two files of a shot arrive one after the other.

- If the RAW file is still being written, the JPEG waits for it.
- If the RAW file was imported before, it is selected again, which makes the JPEG a part of it.
- If the JPEG was imported before, the app combines both photos like the user can. It asks only if
  both have different ratings or texts, or if the JPEG has edits.

## Showing photos

A new photo is shown in the loupe if the Library is open and the photo is visible there. It is not
if the user compares photos, types, holds the mouse button, or has a dialog open. This can be turned
off in the status bar at any time.
