# Design: Catalog Backup and Restore

## Backups

A backup is a complete catalog, created with `VACUUM INTO`. That works while the catalog is in use.
Every backup is read completely before it counts.

The file name contains the time in UTC and the reason, so there is no list that could be wrong.
Files with other names in the folder are ignored and never deleted.

## When the App Closes

The app asks "Back up the catalog before closing?" and closes when the backup is finished. The user
can also close without a backup, cancel, or change how often the question appears. If the backup
fails, the app stays open and shows the reason, with the choice to try again or close anyway.

The first version created backups in the background without asking. This was changed on request: the
user decides about each backup.

The app does not ask:

- if nothing changed since the last backup
- if the catalog is empty, because it may have taken the place of one that was lost
- if the last backup is more recent than the chosen interval

Old backups are deleted only after a new one was created and read successfully.

## Restoring

The content of the catalog is replaced with the backup functions of SQLite, in one transaction. If
something fails, the catalog stays as it was, and other connections see the new content.

This is not possible with a damaged catalog. It is renamed, together with its journal, and the backup
takes its place. If the catalog is only in use or not accessible, nothing changes.

The app closes all photos first, and has no catalog until restoring is finished.
