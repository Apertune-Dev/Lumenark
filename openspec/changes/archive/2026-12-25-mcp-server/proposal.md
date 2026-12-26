# Proposal: MCP Server — Phase 1 (headless, read-only library tools)

> **Historical Phase 1 scope.** This change introduced the read-only stdio
> slice. The current server also has a reusable library target and the Phase 2
> write/audit/settings surface; see `openspec/changes/archive/2026-12-25-mcp-server-phase2/` and
> `docs/mcp-server.md` before implementing or reviewing current behavior.

## Summary

First implementation slice of `openspec/specs/mcp-server/spec.md`: a headless
`lumenark-mcp` binary that serves a catalog over stdio with three read-only
library tools. Proves the architecture (rmcp + `lumenark-services`, ADR-009 /
ADR-011) with the simplest transport and no write surface.

## Scope (this change)

- New binary crate `crates/lumenark-mcp` (`lumenark-mcp --catalog <path>`)
- stdio transport (rmcp `transport-async-rw`); no network, no auth needed
- Read-only tools:
  - `library_search` — text query + min rating + limit
  - `library_get_image` — metadata + edit-graph summary (layer count)
  - `library_list_folders` — virtual/smart folders and projects
- New dependency: `rmcp` (Apache-2.0, ADR-009). `schemars` is re-exported by
  rmcp; CLI args parsed manually (no clap).

## Out of scope (follow-up phases)

- Write library tools (create_folder, add_tags, set_rating, set_label, flag)
  + audit trail
- Develop / export / import / AI tools
- MCP resources and prompts
- Embedded server in the desktop app (Settings toggle)
- Streamable HTTP transport + authentication token + operator confirmation
