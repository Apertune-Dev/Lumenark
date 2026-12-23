# Proposal: Catalog Backup and Restore

## Why

- The catalog is one file with the whole library and all edits. If it is damaged, all of that is lost
- If the catalog could not be opened, the app only showed a message

## What Changes

- **Automatic backups**, every day by default, while the app is open. The latest 10 are kept
- **Backups by hand**, which the app never deletes
- **Restoring** from the list or from any file. The current catalog is backed up first
- A backup is also created before an update of the app changes the format of the catalog
- If the catalog cannot be opened, the app shows the backups. A damaged file is kept
- Settings > Catalog > Backups, with a choice of folder

## Not Included

- Photos, settings, and presets. Photos are large and are never changed by the app
- Backups at a certain time of the day. Weekly and daily intervals are enough for one user

## Impact

- `rusqlite` gets its feature `backup`, which is part of the bundled SQLite
