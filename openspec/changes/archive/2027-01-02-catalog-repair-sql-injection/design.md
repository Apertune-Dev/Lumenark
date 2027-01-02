# Design

## The problem
`repair.rs` builds statements with `format!`, putting names from the schema of the damaged catalog
between double quotes, for example `INDEXED BY "{name}"`. SQLite allows a double quote inside a
quoted name, written as two double quotes. A crafted catalog can store an index whose name is
`x" WHERE 0 UNION SELECT ... --`. Put between double quotes without escaping, the name closes the
quoting after `x`, and the rest is compiled as SQL. The connection of the damaged copy is read-write
(`open_existing`), so the injected SQL runs with the privileges of the user. The same is true for
the name of the first column of an index, which goes into the ORDER BY of the statements that read
a table without a rowid through an index.

Bound parameters cannot be used for identifiers, so the names must be escaped.

## The fix
One helper quotes a name from a schema as an SQL identifier, doubling the double quotes inside it:

```rust
fn quoted(name: &str) -> String {
    format!("\"{}\"", name.replace('"', "\"\""))
}
```

Every place in `repair.rs` that puts a name from a schema into a statement goes through it. This
includes the names that come from the fresh catalog being filled, not only those from the damaged
one: the invariant "every schema name is quoted by this one function" is easy to check, and it keeps
the statements safe if the source of a name ever changes. For a name without double quotes the
statement is byte-identical to before, so nothing else changes.

## The tests
- `test_crafted_index_name_is_not_sql` calls `lost_files` directly with two hand-made connections.
  The source has a decoy index named `decoy` and an index on `path` named
  `decoy" WHERE 0 UNION SELECT '/etc/passwd' --`. Without escaping, the statement becomes
  `SELECT path FROM images INDEXED BY "decoy" WHERE 0 UNION SELECT '/etc/passwd' --"` and the
  report lists `/etc/passwd`. The crafted index is the only one on `path`, so the test does not
  depend on the order of the indexes.
- `test_repair_with_crafted_index_name` repairs a whole catalog file with two crafted indexes on
  `images`: the one above, and one named `decoy", sqlite_schema --`, whose unescaped form turns the
  counted rows into a cross join with `sqlite_schema` and inflates the loss. The crafted indexes
  are created last, and an index created later comes first in `pragma_index_list`, so repairing
  reads their names before those of the schema's own indexes.
- `test_repair_with_crafted_column_name` rebuilds `folder_images` (a table without a rowid) in the
  damaged catalog without its key, with one index on a column named `folder_id" LIMIT 0 --`.
  Without escaping, the ORDER BY becomes `ORDER BY "folder_id" LIMIT 0` and no row is read. The
  crafted index is the only index of the table, so the order of the indexes does not matter.

All three fail without the fix (verified in a worktree with `repair.rs` reverted to `origin/main`:
`/etc/passwd` in the reported files, 44800 instead of 400 photos counted, all 400 links reported
lost) and pass with it.
