# Design: Edit Capture Times

## What changes

Only the catalog. A photo with its own time counts as described by the user, so it gets a sidecar if
writing them is on. Virtual copies are the same shot, so they always move with their photo.

Photos whose files contain no time are sorted by the date of the file. Moving that one makes it a
known time, which exports and sidecars then contain. Opening a photo again does not replace a time
that the user set.

A change is one undo step. The library is sorted again after changing, undoing, and redoing.

## Exports

Other applications often read the EXIF time only. The dates of the original are therefore replaced
in place, which keeps the notes of the manufacturer intact. The time zones in EXIF would be wrong
then, so they are blanked as the standard describes it for unknown values. If the original has no
EXIF time, the exported one is in XMP only.

DNG exports are copies of the original and keep its time.

## USB cameras

Photos on a camera are recognized by name, size, and time. If the time of the library differs, the
one in the imported file is compared as well, so changed photos are not offered as new.
