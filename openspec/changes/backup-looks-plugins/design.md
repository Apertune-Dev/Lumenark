# Design: Looks and Plugins in Backups

## Storage

A backup stays a single file. It has a table for files of the app already. The new files are in
`looks/` and `plugins/` there, compressed with gzip, because color tables are long texts.

If the list of looks is damaged, a backup is created without them. The catalog is more important.

## Restoring

Settings are only restored if the user wants that. Looks and plugins are always added, because
the restored edits need them. This is safe, since nothing is replaced:

- Looks and camera profiles are found by the hash of their content. One that exists is the same.
  The hash is checked before a file is written, so a damaged file is never used, and names in a
  backup cannot point to another folder
- A plugin with the same ID stays, even if its version differs. The app cannot know which one is
  better. The window after restoring names it
- Plugins are not run while restoring. They have no access to files or the network anyway
  (ADR-031)
- Camera profiles for new photos are a setting, so they are only restored with the settings

## What Is Missing

After restoring, the edits of all photos are compared with the files that are there. Plugins that
are switched off do not count as missing, because that was the choice of the user. This happens on
the thread that restores the backup.
