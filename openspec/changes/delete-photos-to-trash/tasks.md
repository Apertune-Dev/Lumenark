# Tasks: Delete Photos to the OS Trash

## Specification and architecture

- [x] Add the proposal, design, and library delta specs with explicit decisions
  for trash, sidecars, pairs, virtual copies, missing files, and partial failure
- [x] Add ADR-035 and scope ADR-015, AGENTS.md, and existing active requirements
  so catalog-only removal remains non-destructive while this action is the
  sole confirmed filesystem-move exception
- [x] Update `docs/roadmap.md` and `docs/dependencies.md`, including the
  commercial-output license review and unmaintained-crate risk

## Service workflow

- [x] Add the MIT-licensed `trash` dependency behind a replaceable `TrashMover`
  trait and regenerate dependency notices
- [x] Implement deterministic planning, shared-reference blocks, sidecar and
  companion discovery, and primary-file preflight checks
- [x] Implement per-photo trash execution, transactional catalog removal without
  undo, detailed partial-failure reports, and library undo-history clearing
- [x] Test success, both sidecar naming conventions, RAW+JPEG pairs, multiple
  selections, all/shared virtual copies, missing files, trash failures, catalog
  failures, shared sidecars, and undo invalidation using a fake trash backend

## Desktop UI

- [x] Add a separate warning-triangle right-click action for selected photos;
  leave the Delete shortcut and catalog-only removal unchanged
- [x] Add a destructive confirmation explaining scope, recovery, no app undo,
  and partial failure; cancellation and dismissal must do nothing
- [x] Close removed photos and clean selection/thumbnails after success; show a
  scrollable detailed report for blocked or failed photos
- [x] Add focused UI tests for confirmation copy, status separation, and report
  formatting

## Independent review fixes

- [x] Block symlink, hard-link, case-alias, and cross-directory sidecar owners;
  enumerate every mixed-case sidecar without changing existing `find` behavior
- [x] Guard imports, watched folders, exports, sidecar writers, main/compare/
  read-ahead loads, and thumbnails; revalidate the catalog before moves and commit
- [x] Invalidate queued loads and reject stale variants so they cannot reimport
  removed photos; ignore old thumbnail results for removed entries
- [x] Preserve and display post-move refresh errors while still running app cleanup;
  keep deleted IDs hidden through every stale-grid refresh and failed reloads retryable
- [x] Replan against fresh filesystem state and compare the complete catalog
  file-reference snapshot before every move and inside the commit transaction
- [x] Fail closed on sidecar enumeration/metadata and physical-identity errors,
  compare OS names without lossy Unicode, and reject distinct hard-linked paths
- [x] Add regressions for aliases, identity errors, mixed-case and non-UTF-8
  sidecars, equal-mtime legacy ordering, unreadable discovery, mid-move owners,
  stale opens, removed thumbnails, and repeated stale-grid refreshes
- [x] Independent re-review approved the current source with no high/medium findings

## Verification

- [x] Run `cargo fmt --all -- --check`
- [x] Run `cargo clippy --workspace --all-targets -- -D warnings`
- [x] Run `cargo test --workspace --all-targets`
- [x] Run strict OpenSpec validation for `delete-photos-to-trash` and the
  modified active changes
- [x] Run NOTICE generation/check and all packaging tests
- [x] Run `git diff --check` and review the final diff for destructive-action
  safety and unintended MCP exposure
