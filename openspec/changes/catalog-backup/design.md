# Design: Catalog Backup and Restore

## Backups

A backup is a complete catalog, created with `VACUUM INTO`. That works while the catalog is in use.
Every backup is read completely before it counts.

The file name contains the time in UTC and the reason, so there is no list that could be wrong.
Files with other names in the folder are ignored and never deleted.

## Automatic Backups

They are created in the background a few seconds after the start, and then checked every hour. The
spec suggested backups on exit, but closing the app would then take longer, and there would be none
after a crash.

There is no backup:

- if nothing changed, because copies of the same state would replace older ones
- if the catalog is empty, because it may have taken the place of one that was lost

Old backups are deleted only after a new one was created and read successfully.

## Restoring

The content of the catalog is replaced with the backup functions of SQLite, in one transaction. If
something fails, the catalog stays as it was, and other connections see the new content.

This is not possible with a damaged catalog. It is renamed, together with its journal, and the backup
takes its place. If the catalog is only in use or not accessible, nothing changes.

The app closes all photos first, and has no catalog until restoring is finished.
