# Tasks

- [x] Add a test that repairs a catalog with a crafted index name, and see it fail while the name is put into statements unescaped
- [x] Quote every name from a schema in the statements of `repair.rs` with one helper that doubles double quotes
- [x] Archive the change with the spec
- [x] After the review: prove the count and the column-name sites as well, and correct the design

## Decisions

- All interpolations of schema names go through the helper, also those with names from the fresh
  catalog, so that the invariant is uniform. The issue named only the four places with names from
  the damaged catalog.
- Escaping by doubling double quotes, the way SQLite itself writes quoted names. Bound parameters
  cannot stand for identifiers.
- The review suggested dropping `idx_images_path` in the test to remove the dependence on the order
  of `pragma_index_list`. That index exists only in the first version of the schema; the current
  one has no index on `path` but the automatic index of the UNIQUE constraint, which cannot be
  dropped. The test for the column name rebuilds its table instead, so that the crafted index is
  the only one, and the unit test of `lost_files` hand-makes connections where it is the only index
  on `path`. The whole-catalog test keeps the ordering of `pragma_index_list` (newest first), which
  is stable in the bundled SQLite, and says so in a comment.

## Proof

- `test_crafted_index_name_is_not_sql`, `test_repair_with_crafted_index_name`, and
  `test_repair_with_crafted_column_name` failed before the fix (injected `/etc/passwd` in the
  reported files, 44800 counted photos instead of 400, all 400 links reported lost) and pass with
  it. The statements of `RowReader::new` are exercised by the same runs; what they do with an
  injected value is bounded by their fallbacks and is not separately observable.
- The app was tried by an independent reviewer with the skill `try-app`: a crafted catalog repaired
  through the app's own dialog reported the real lost photo and not the injected path, and the
  normal repair flow, cancelling, and an intact catalog all behaved as before.
- Not tried: Windows and macOS (CI runs the tests there), and a crafted name in a table or column
  that the repair only reads from the fresh catalog, which cannot reach a statement.
