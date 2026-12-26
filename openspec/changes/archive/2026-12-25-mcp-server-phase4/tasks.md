- [x] Create and strictly validate the Phase 4 proposal, design, tasks, and delta specification
- [x] Add core `CameraInfo`, nullable `ImageRef.camera`, catalog migration 15, row/insert/update/replace persistence, and migration/round-trip tests
- [x] Expose existing `Shot` through `PhotoInfo` and persist camera metadata in bulk import, single-photo open, legacy refresh, and file replacement with tests
- [x] Add camera/lens fields to `PhotoFilter`, AND/OR matching, query parsing, structured MCP filters, and compatibility tests
- [x] Extend MCP camera/search DTOs and `library_get_image`, preserving unread versus missing-value semantics
- [x] Add bounded async inline search thumbnails using strict `PreviewJob`, the shared renderer/permit, per-item errors, and response counts
- [x] Apply the 8 MiB frame budget to typed and raw `library_search` requests and add aggregate-limit tests
- [x] Add unit and real stdio coverage for filters, thumbnails, read-only integrity, lock release, failures, and bounds
- [x] Update MCP guide, tool descriptions/instructions, roadmap, and active Phase 2/3 follow-up links
- [x] Address independent review findings for changed-hash metadata integrity, numeric thumbnail validation/schema, and actual encoded-byte verification
- [x] Run formatting, Clippy, all workspace tests, strict OpenSpec validation, NOTICE/packaging checks, diff checks, and independent read-only review

## Explicit follow-up phases

- [ ] Add export/import job registry and safe job tools
- [ ] Add shared AI routing, consent, providers, and AI tools
- [ ] Add desktop embedding/settings, shared state and ownership, HTTP authentication,
  remote-write confirmation, secret storage, and app-visible audit viewer
- [ ] Consider an explicit cancellable legacy camera/lens metadata backfill outside search

## Archived

What is still missing is listed under the known gaps in [`docs/roadmap.md`](../../../../docs/roadmap.md). Checks by hand are in [`docs/release-checklist.md`](../../../../docs/release-checklist.md).
