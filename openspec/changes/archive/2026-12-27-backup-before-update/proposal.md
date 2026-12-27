# Back up the catalog before its format changes

## Why

A new version of Lumenark can change the format of the catalog when it opens it. Older versions cannot open it
afterwards, so without a backup nobody can go back after a bad release.

## What Changes

- The app backs up the catalog in the background before it changes the format, and shows that it does
- If this fails, the user can try again, continue without a backup, or close the app
- The MCP server does the same when it opens an older catalog first, and stops if the backup fails
- The latest three of these backups are kept, separate from the limit for other backups. They have the kind
  "Before an update" in the list of backups

## Impact

- `lumenark-catalog`: `needs_update`
- `lumenark-services`: `BackupKind::BeforeUpdate`, `Backups::create_before_update`, `back_up_before_update`
- `lumenark-app`: the start of the app
- `lumenark-mcp`: `LumenarkMcp::open`
- The MCP server does not know the settings of the app. Its backups are in the `backups` folder next to the catalog,
  and contain no settings and presets
