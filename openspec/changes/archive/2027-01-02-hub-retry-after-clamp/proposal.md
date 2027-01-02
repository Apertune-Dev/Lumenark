# Hub Can Stop Syncing With an Unclamped Retry-After Header

## Why
The Hub answers 429 (too many requests) with a `Retry-After` header, and the application waits
that long before it asks again. The header is parsed as seconds without an upper bound
(`retry_after` in `lumenark-hub`). `Pause::extend` and `listen()` in `project_watch.rs` use the
asked duration as it comes: with a value near `u64::MAX` seconds the addition to `Instant::now()`
overflows and panics, killing the threads for shared projects and shared files; smaller huge
values pause syncing effectively forever (CWE-400, issue #404). A malicious or misbehaving Hub can
so stop all shared-project syncing and file transfer until the app is restarted, or silently
disable push events for the whole session.

## What Changes
- The delay that the Hub asks for with `Retry-After` is clamped to at most 15 minutes
  (`MAX_BUSY`, the guard that `gallery.rs` already uses) in `Pause::extend` and in `listen()`
- Tests prove that a huge `Retry-After` neither panics nor pauses syncing longer than 15 minutes

## Impact
- Specs: `library`
- Code: `lumenark-services` (`hub/project_watch.rs`)
- Dependencies: none
