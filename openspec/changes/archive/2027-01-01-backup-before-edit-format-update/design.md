# Design: Backup Before the Format of Saved Edits Changes

- **The catalog stores the version of the edit format,** and opening it compares that with `EditGraph::CURRENT_VERSION`. Looking at
  the versions of the saved edits instead would not work: they are only upgraded when a photo is edited, so a library that
  nobody edits after an update would be backed up at each start
- **It is in `PRAGMA user_version`,** a number in the header of each SQLite file that nothing used yet. A new column or table would
  be a migration, and older versions could not open the catalog at all any more. Copies and restored backups keep the number.
  Catalogs from before have 0, which is older than any format, so they are backed up once
- **An older version stores its own, lower number.** If a user goes back without restoring a backup, works, and updates again, the
  second update creates a backup of that work, too. Versions from before this change do not know the number and leave it, so
  after going back to one of them, updating to the same format again creates no second backup. If an application and
  an MCP server with different formats take turns on one catalog, each change to the newer one creates a backup
- **It is written when the catalog is opened,** after the migrations, and only if it changes. If that fails, for example because
  something else writes for a long time, the catalog opens anyway, and the next start creates a backup again. One backup too
  many is better than a library that does not open
- **A read-only catalog needs no backup for the edit format,** because no edits can be saved in it. Otherwise, each start would
  create one, and delete the ones from before earlier updates
- **The search for damage still looks only at the version of the schema,** because the tables are the same and can be checked
- **The texts stay.** If the backup fails, the app says that older versions cannot open the library afterwards. After an update of
  only the edit format they can, but not the photos that were imported or edited since. The advice is the same
