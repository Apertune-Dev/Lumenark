# Proposal: MCP Server — Phase 2 (headless writes and develop graphs)

## Summary

Extend the merged Phase 1 `rmcp` stdio server into a useful headless automation
frontend. Phase 2 adds the specified library write tools, non-rendering develop
operations, resources and prompts, persistent write auditing, and a small
allowlisted headless settings API. It keeps one owner for the catalog, in-memory
library, and preset stores so writes cannot leave those views inconsistent.

## Scope (this change)

- Keep the headless `lumenark-mcp --catalog <path>` binary and stdio transport;
  continue using `rmcp` (ADR-009), with application workflows in
  `lumenark-services` (ADR-011).
- Library tools: complete the existing search/get/list surface with the filters
  and keyword/project information supported by the current catalog; add
  `library_create_folder`, `library_add_tags`, `library_set_rating`,
  `library_set_label`, and `library_flag`.
- Develop tools: `develop_get_edit_graph`, `develop_apply_preset`,
  `develop_create_layer`, and `develop_set_layer_param`. Closed-catalog changes
  use the same edit-history persistence path as other service workflows.
- Resources: `lumenark://catalog/schema`,
  `lumenark://image/{id}/edit-graph`, and `lumenark://presets`.
- Prompts: `cull-shoot`, `export-web-gallery`, and `batch-retouch` as static,
  honestly scoped workflow templates.
- Add a catalog-backed audit log for MCP write attempts and outcomes, plus a
  read-only `mcp_audit_list` tool. No delete-original or overwrite-original
  tool is introduced.
- Add `settings_list`, `settings_get`, and `settings_set` for headless MCP
  settings only. File-backed policy is operator-controlled; a client may only
  tighten read-only mode for its current session. `audit_limit` is a default
  page size, not a persistent visibility cap. Catalog/preset paths and
  transport are startup configuration.
- Hold advisory locks for the catalog, settings, and preset files before opening
  the catalog, using platform identities for existing files so symlink and
  hard-link aliases converge; use consistent state/settings lock ordering, and
  make audit finalization single-use and retryable after a distinct commit error. Persist settings atomically with per-field provenance.
- Track clean/committed/unknown operation outcomes, reconcile uncertain library
  writes or fail closed, preserve partial results in error data, and recover
  interrupted audit rows as `unknown` after restart.
- Use strict smart-rule/preset loading and validate the MCP-editable graph
  subset, including creative looks, before any history initialization. Raw audit metadata and
  per-request audit pages are bounded.

## Follow-up phases (not implemented here)

- `develop_export_render` and `lumenark://image/{id}/thumbnail`: active in
  [Phase 3](../2026-12-25-mcp-server-phase3/), with an injected renderer, encoded-image
  service API, response limits, and a side-effect-free render workflow.
- Camera/lens search filters and thumbnails in search results: active in
  [Phase 4](../2026-12-25-mcp-server-phase4/), with persisted metadata and bounded inline
  JPEGs. Legacy rows remain unread until opened with a matching hash or
  replaced; search must not simulate missing metadata by decoding every result.
- Export/import job tools and AI provider-routed tools, including shared job
  status and AI consent/routing infrastructure.
- Desktop embedding and its settings UI, shared desktop/MCP state, Streamable
  HTTP, authentication, remote-write confirmation, secret storage, and the
  app-visible audit viewer. Desktop/other writers must also join the ownership
  protocol or gain optimistic concurrency/reload; the Phase 2 sidecar locks
  coordinate headless MCP processes, so non-cooperating writers stay closed.

These exclusions are explicit follow-up work, not placeholder tools that claim
to implement the corresponding requirement.
