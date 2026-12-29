# Design

SQLite has an extension for this (`sqlite3_recover`), but the SQLite of `rusqlite` does not contain it, and it needs another
build option. The catalog is therefore read row by row, which needs no new dependency.

1. Copy the damaged file and its write-ahead log, because even reading can change them. What the drive cannot read
   becomes zeros
2. Create an empty catalog with the same schema version, and without its triggers
3. Copy each table. If a row cannot be read, continue from the other end of the table, and then look for readable rows in
   between. Tables without row numbers are also read through their index
4. Remove what refers to lost rows. Folders and keywords in a lost one move to the top level
5. Upgrade the schema like for any older catalog
6. Remove photos and history steps that the app cannot read. Edits that cannot be read come from the history
7. Compare the number of rows with the indexes of the damaged file, to find out how many are missing
8. Read the result like any catalog. If it has a problem, the repair failed

A repaired catalog waits as `*.repaired` until the user decides. The damaged one becomes `*.damaged-<number>`, as before.

`TABLES` in `repair.rs` lists all tables, so that a test fails for a new one. Columns need no list, because those of the
schema are copied.
