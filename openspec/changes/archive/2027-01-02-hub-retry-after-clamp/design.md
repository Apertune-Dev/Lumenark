# Design

## The problem
`lumenark-hub` parses the `Retry-After` header of a 429 answer as `u64` seconds into a
`Duration`, without an upper bound, and puts it into `HubError::Busy`. Two places in
`project_watch.rs` wait for that duration as the Hub asks:

- `Pause::extend` does `self.until = Some(Instant::now() + wait)` with
  `wait = wait.max(*asked)`. With `Retry-After` near `u64::MAX` seconds the addition overflows
  and panics in the thread for shared projects, which also stops the thread for shared files.
  With smaller huge values `Pause::is_active()` stays true effectively forever, and no sync or
  file transfer runs until the app is restarted.
- `listen()` sleeps `wait.max(*asked)` before connecting for push events again. A huge value
  disables push events for the whole session; the 60-second polling still syncs projects, so the
  damage is smaller here.

`gallery.rs` already guards against the same header: it clamps the asked delay to
`MAX_BUSY = 15 minutes` (and at least 1 second) before waiting.

## The fix
Clamp the asked delay to `MAX_BUSY` (15 minutes) at both places in `project_watch.rs`, the same
bound that `gallery.rs` uses. The constant moves to `hub.rs`, the module root, so that both
files share one definition of how long a Hub can make the application wait.

- `Pause::extend`: `HubError::Busy(asked) => wait.max(asked.min(MAX_BUSY))`
- `listen()`: `wait = wait.max(asked.min(MAX_BUSY))`

With the clamp, `Instant::now() + wait` can no longer overflow, and a malicious Hub can pause
syncing for at most 15 minutes at a time. A lower bound is not needed here: `wait` is at least
the first retry delay of `Times`, which is never below the tick.

Clamping at the use sites, as the issue suggests, instead of in `retry_after()` of
`lumenark-hub`, keeps the parsed value intact for every consumer and follows the existing
pattern of `gallery.rs`, where the bound is a decision of the waiting code.

## The tests
- A unit test extends a `Pause` with `HubError::Busy` of near-`u64::MAX` seconds and asserts
  that the pause ends within `MAX_BUSY`; without the clamp the addition overflows and the test
  panics.
- A unit test asserts that a `Busy` delay above `MAX_BUSY` is clamped and one below it is kept
  as asked.
- The existing tests of `project_watch` and `gallery` keep passing. Among them
  `test_busy_hub_and_lost_answers_do_not_fail_photos` in `gallery`, which answers 429 with a
  `Retry-After` header; no test of `project_watch` answers 429.
