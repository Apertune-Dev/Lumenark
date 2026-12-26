# Design: Keep the Export Queue

## What is kept

A file next to the catalog, `export-queue.json`, contains the photos that have no exported file yet:
their ID, the name of their file once an export was started, and why they failed. Finished photos are
not kept. The queue belongs to this computer and its folders, so it is not part of the catalog or of
backups. Restoring a backup clears it.

The file is written after changes, during an export at most once per second. If the application
crashes, at most the photos of the last second are exported again.

The export settings are kept with the other settings already. The watermark of a project depended on
the folder that is selected in the Library, which is not kept, so the queue remembers its project.

## Names

Photos keep the names of the first export. Numbering the rest again would give them the names of
photos that are finished, and could overwrite their files. This applies to "Export" as well if all
photos of the queue are left over.

## Closing during an export

The user chooses between stopping after the current photo, waiting for the end, and not closing. The
question about a backup comes after it. If the system ends the application without a question, the
export stops after the current photo.

Files are written under a temporary name and renamed when they are complete, now also for copies of
DNG files. An interrupted photo is exported again from the start.

## After a restart

The status bar shows how many photos are left, with buttons to continue and to show them. Nothing
starts by itself, because the destination may be on a disk that is not connected.

The Export tab shows the queue if there is one, and the selected photos otherwise. If photos are left
from the last time, a message says so, because the user may expect the selected ones. Exporting other
photos from the menu replaces them, with a message as well.
