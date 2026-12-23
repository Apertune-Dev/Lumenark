# Proposal: Catalog Backup and Restore

## Why

- The catalog is one file with the whole library and all edits. If it is damaged, all of that is lost
- If the catalog could not be opened, the app only showed a message

## What Changes

- **When the app closes**, it asks whether to create a backup, if something changed. It can ask every
  time, once a day, once a week, or never. The latest 10 are kept
- **Backups by hand**, which the app never deletes
- There are no backups without asking, except for the one before restoring
- Every backup also contains the **settings and presets** of the app. Restoring them is optional
- **Restoring** from the list or from any file. The current catalog is backed up first
- If the catalog cannot be opened, the app shows the backups. A damaged file is kept
- Settings > Catalog > Backups, with a choice of folder

## Not Included

- Photos, because they are large and are never changed by the app
- Keys for AI services, because they are in the keychain of the system
- Backups in the background while the app is open

## Impact

- `rusqlite` gets its feature `backup`, which is part of the bundled SQLite
