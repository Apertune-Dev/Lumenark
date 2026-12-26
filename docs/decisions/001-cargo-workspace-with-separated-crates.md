# ADR-001: Cargo Workspace with Separated Crates

**Status:** Accepted, amended by ADR-011 (the crate list below is the original
one; `docs/architecture.md` has the current list)
**Date:** 2025-01 (spec phase)

## Context
A photo editor has distinct subsystems (catalog, image processing, UI, AI, MCP)
that need to evolve independently and be testable in isolation.

## Decision
Use a Cargo workspace with separate crates per subsystem:

```
crates/
├── lumenark-core/      # Domain types, edit graph (no I/O, no UI)
├── lumenark-image/     # Image decode, process, encode
├── lumenark-catalog/   # SQLite storage
├── lumenark-import/    # File and camera import
├── lumenark-ai/        # AI provider abstraction
├── lumenark-export/    # Export pipeline
├── lumenark-mcp/       # MCP server
├── lumenark-cli/       # Headless CLI
└── lumenark-app/       # egui desktop app (only crate with UI deps)
```

## Rationale
- **Testability:** Core logic testable without UI or GPU
- **Dependency isolation:** UI framework only in `lumenark-app`
- **Multiple frontends:** CLI and MCP server share core crates
- **Compile times:** Changes to UI don't rebuild image processing

## Alternatives Considered
- **Single crate:** Rejected — too tightly coupled, slow compiles
- **Feature flags in one crate:** Rejected — doesn't enforce boundaries

## Consequences
- More upfront setup cost
- Need to manage inter-crate dependencies carefully
- `lumenark-core` must have zero I/O dependencies (pure types)
