# Tasks: MCP Server Phase 2

- [x] Proposal + design + tasks and delta spec
- [x] Add catalog audit migration, audit API, and actual schema snapshot API
- [x] Add service-level closed-graph command execution with history persistence
- [x] Refactor MCP state to one synchronized catalog/library/preset owner
- [x] Complete library search/list DTOs and add all Phase 2 library write tools
- [x] Add develop graph, preset, layer-create, and layer-parameter tools
- [x] Add schema, edit-graph, and presets resources plus three prompts
- [x] Add persistent audit listing and allowlisted headless settings tools/CLI
- [x] Add unit and stdio smoke tests for reads, writes, history, audit, safety,
  resources, prompts, and settings
- [x] Update human-readable MCP documentation and roadmap status
- [x] Harden review findings: state/settings lock order, interprocess sidecar
  ownership, single-use audit finalization, and distinct retryable commit errors
- [x] Make settings source explicit and session-only for clients; bound audit
  metadata and make page size request-local
- [x] Add shared graph/preset/mask validation, strict patch keys, operation
  audit details, duplicate/empty-input rejection, and prompt/resource contracts
- [x] Add concurrency, fault-injection, bounds, and real second-process tests
- [x] Address re-review blockers: recursive look validation, validation before
  history initialization, commit-aware outcomes, reconciliation, and partial data
- [x] Address remaining re-review findings: strict smart/preset input, canonical
  alias locks, restart `unknown` recovery, field provenance, error classification,
  created keyword IDs, and requested/changed/failed audit counts
- [x] Address turn-4 review findings: deferred batch errors, hard-link identity
  locks, clean no-op outcomes, bounded recovery details, structured read-only
  errors, and an honestly scoped validation contract
- [x] Address turn-5 review findings: prioritized deferred audit details,
  exact-match recovery from ambiguous audit finalization, repeated settings
  no-ops, and validation rustdoc
- [x] Address turn-6 review findings: independent audit-field budgets,
  required counts/IDs before raw input, and combined oversized-input/reload
  regression coverage
- [x] Run `cargo fmt --all -- --check`,
  `cargo clippy --workspace --all-targets -- -D warnings`, and
  `cargo test --workspace --all-targets`; validate this OpenSpec change.
  Independent turn-7 review reports no findings.

## Explicit follow-up phases

- [ ] Add side-effect-free rendering, thumbnail blobs, and `develop_export_render`
  (active in [Phase 3](../2026-12-25-mcp-server-phase3/))
- [ ] Persist camera/lens metadata and add those search filters/thumbnails
  (active in [Phase 4](../2026-12-25-mcp-server-phase4/))
- [ ] Add export/import job registry and safe job tools
- [ ] Add shared AI routing, consent, providers, and AI tools
- [ ] Add desktop embedding/settings, shared state, HTTP authentication,
  remote-write confirmation, secret storage, and app-visible audit viewer
- [ ] Make desktop/other writers join the identity/path ownership protocol or add
  optimistic concurrency and reload; Phase 2 locks coordinate MCP processes only

## Archived

What is still missing is listed under the known gaps in [`docs/roadmap.md`](../../../../docs/roadmap.md). Checks by hand are in [`docs/release-checklist.md`](../../../../docs/release-checklist.md).
