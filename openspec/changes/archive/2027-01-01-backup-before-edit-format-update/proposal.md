# Proposal: Backup Before the Format of Saved Edits Changes

## Why
A new version backs up the library before it changes the database, so that users can go back to the version before. It does not
when only the format of saved edits is newer. Older versions cannot open photos that were imported or edited after such an
update, and nobody told the user to create a backup by hand first.

## What Changes
- The application and the MCP server also create the backup "Before an update" if the catalog was last used by a version with an
  older format of saved edits
- The catalog remembers the newest format of edits that was used with it, so that there is one backup for each update, and not one
  at each start
- Everything else about these backups stays: the latest three are kept, and if one fails, the user decides
