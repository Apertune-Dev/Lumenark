# Design

## The problem
`repair.rs` builds statements with `format!`, putting names from the schema of the damaged catalog
between double quotes, for example `INDEXED BY "{name}"`. SQLite allows a double quote inside a
quoted name, written as two double quotes. A crafted catalog can store an index whose name is
`x" WHERE 0 UNION SELECT ... --`. Put between double quotes without escaping, the name closes the
quoting after `x`, and the rest is compiled as SQL. The connection of the damaged copy is read-write
(`open_existing`), so the injected SQL runs with the privileges of the user.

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

## The test
The test builds a catalog, drops the index on `images(path)`, and creates two indexes: a decoy named
`decoy` on `images(width)`, and one on `images(path)` whose name is
`decoy" WHERE 0 UNION SELECT '/etc/passwd' --`. While repairing, the unescaped name would make
`SELECT path FROM images INDEXED BY "decoy" WHERE 0 UNION SELECT '/etc/passwd' --"` run, and the
report would list `/etc/passwd` as a lost file. The test asserts that the report lists no lost files
and that the repair is complete. It fails without the fix and passes with it.
