# Tasks

- [x] Add a test that repairs a catalog with a crafted index name, and see it fail while the name is put into statements unescaped
- [x] Quote every name from a schema in the statements of `repair.rs` with one helper that doubles double quotes
- [x] Archive the change with the spec

## Decisions

- All interpolations of schema names go through the helper, also those with names from the fresh
  catalog, so that the invariant is uniform. The issue named only the four places with names from
  the damaged catalog.
- Escaping by doubling double quotes, the way SQLite itself writes quoted names. Bound parameters
  cannot stand for identifiers.

## Proof

- `test_crafted_index_name_is_not_sql` and `test_repair_with_crafted_index_name` failed before the
  fix with the injected `/etc/passwd` in the report, and pass with it.
- Nothing is left to try by hand: the repair runs in the tests against real catalog files.
