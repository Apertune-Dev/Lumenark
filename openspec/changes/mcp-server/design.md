# Design: MCP Server Phase 1

## Crate

`crates/lumenark-mcp` — a binary crate (not a library). It is a *frontend*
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
