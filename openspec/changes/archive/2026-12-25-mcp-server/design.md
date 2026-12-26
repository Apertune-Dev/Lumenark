# Design: MCP Server Phase 1

> **Historical Phase 1 design.** Phase 2 replaced the binary-only layout with a
> reusable library plus binary and added writes, resources, prompts, audit, and
> settings. Treat the rest of this document as Phase 1 history, not current
> architecture; see `openspec/changes/archive/2026-12-25-mcp-server-phase2/design.md`.

## Crate

`crates/lumenark-mcp` — initially a binary crate (not yet a library). It is a *frontend*
that calls into `lumenark-services` / `lumenark-catalog` (ADR-011); it holds
no domain logic of its own.

## Runtime model

- `#[tokio::main]` multi-thread runtime (workspace tokio + `io-std`).
- The server struct holds the in-memory `Library` (services) and the
  `Catalog` behind a `std::sync::Mutex` (rusqlite `Connection` is Send but
  not Sync). Tool fns are **sync** (like rmcp's calculator example): queries
  are fast and read-only, so no lock is held across an await.
- stdio transport via `rmcp::transport::stdio()`; `handler.serve(transport)`.

## Tools (read-only)

Input/output types are plain serde + `schemars::JsonSchema` structs,
decoupled from core types (which do not implement JsonSchema). Image ids are
passed as UUID strings and parsed with `Uuid::parse_str`.

| Tool | Input | Output | Data source |
|---|---|---|---|
| `library_search` | `query?`, `min_rating?`, `limit?` | `{ images: [{id, filename, rating, width, height}], total }` | `Library::photos(AllPhotos, filter)` |
| `library_get_image` | `id` | metadata + `layer_count`, `variant` | `Catalog::get_image` (ImageRef + EditGraph) |
| `library_list_folders` | — | `{ folders: [{id, name, parent_id, is_smart, is_project}] }` | `Library::folders()` |

## Safety

Read-only by construction: no write tool exists in Phase 1, satisfying the
"no destructive operations via MCP" requirement for this slice. Write tools
arrive in a later phase together with the audit trail.

## Errors

Tool errors map to `rmcp::ErrorData` (invalid params for a bad UUID / unknown
image, internal error for catalog failures).
