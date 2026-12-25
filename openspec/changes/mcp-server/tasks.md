# Tasks: MCP Server Phase 1

> **Historical Phase 1 tasks.** All items below describe the merged read-only
> slice. Current and follow-up work is tracked in `../mcp-server-phase2/tasks.md`.

- [x] Proposal + design + tasks
- [x] Add `rmcp` to workspace deps + `docs/dependencies.md`
- [x] Create `crates/lumenark-mcp` binary crate (Cargo.toml, main.rs)
- [x] CLI: `--catalog <path>` (manual arg parse), open catalog, load Library
- [x] Server struct + `#[tool_router]` + `impl ServerHandler::get_info`
- [x] Tool `library_search`
- [x] Tool `library_get_image`
- [x] Tool `library_list_folders`
- [x] stdio serve in main
- [x] Tests: tool input/output serde, UUID parsing, filter mapping
- [x] Smoke test: list tools + call a tool over stdio
- [x] `cargo fmt` / `clippy` / `test` clean
- [x] Update roadmap + dependencies
