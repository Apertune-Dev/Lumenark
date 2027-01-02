# Tasks

- [x] Add tests that extend a `Pause` and wait in `listen()` with a `Busy` delay near `u64::MAX` seconds, and see them fail without the clamp
- [x] Move `MAX_BUSY` (15 minutes) to `hub.rs` and use it in `gallery.rs`, `Pause::extend`, and `listen()`
- [x] Clamp the asked delay to `MAX_BUSY` in `Pause::extend` and `listen()`
- [x] Archive the change with the spec

## Decisions

- The clamp sits at the use sites in `project_watch.rs`, as the issue suggests, and not in
  `retry_after()` of `lumenark-hub`: the parsed value stays intact for every consumer, and the
  bound is a decision of the waiting code, as in `gallery.rs`.
- `MAX_BUSY` moves from `gallery.rs` to `hub.rs` so that both files share one definition of how
  long a Hub can make the application wait. The issue named only the two places in
  `project_watch.rs`; sharing the constant keeps the bound identical everywhere.
- No lower bound is added in `project_watch.rs`: the wait is at least the first retry delay,
  which is never small enough to matter. `gallery.rs` keeps its lower bound of 1 second.
- `Pause::extend` and `listen()` computed the same wait (growing delay, raised to the asked
  one), so both go through one helper `wait_after`, which the tests target directly.

## Proof

- `test_huge_retry_after_does_not_stop_syncing` failed before the fix with
  `overflow when adding duration to instant` at `project_watch.rs:312` (the panic of the issue),
  and passes with it.
- `test_retry_after_is_clamped_to_the_maximum` proves the bound in both directions: a `Busy`
  delay above `MAX_BUSY` is clamped to it, one below it is kept as asked, and other errors keep
  the growing wait as before. It covers `listen()` through the shared helper `wait_after`.
- All 16 tests of `project_watch` and all 13 of `gallery` pass, among them
  `test_busy_hub_and_lost_answers_do_not_fail_photos` in `gallery`, which answers 429 with a
  `Retry-After` header.
- The review-change agent reverted the clamp in a copy and saw both new tests fail there (the
  overflow panic, and `left: 3600s, right: 900s`), and pass on the committed state. It also
  found that the thread for shared files calls the same `Pause::extend`, so the clamp covers it
  too.
- Not tried by hand in the running app: making a Hub answer 429 with a huge `Retry-After`
  needs a manipulated server, and the wait that follows would be 15 minutes long. The tests
  run the real code of `Pause::extend` and `wait_after` against the real `HubError`.
