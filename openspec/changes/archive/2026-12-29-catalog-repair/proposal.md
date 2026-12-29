## Summary

If the catalog is damaged, Lumenark asks whether to repair it. If that is not possible, it offers the latest good
backup, and without one an empty library.

## Why

The catalog is one SQLite database with the whole library and all edits. Until now, the app only offered a list of
backups, and only if the damage was at the start of the file. Damage somewhere else showed up later as an error.

## Decisions

- **Ask first, and keep the damaged file.** Nothing is replaced without consent
- **The user decides about a loss.** If something is missing after the repair, the app compares it with the latest backup
- **Only good backups are suggested.** The latest one can have the same damage
- **Shared projects are disconnected after a loss.** Otherwise, lost photos would look as if the user had removed them, and
  would disappear for everyone
- **The whole file is read at each start**, in the background, because damage is easier to repair when it is found early

## Out of scope

- Repairing a file whose first page is destroyed. It has the list of all tables, so the backup is offered instead
- Repairing with the MCP server, which only reports the error
- Merging a repaired catalog with a backup
