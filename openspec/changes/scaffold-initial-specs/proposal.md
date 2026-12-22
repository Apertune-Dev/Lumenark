# Proposal: Scaffold Initial Specifications

## Why

Apertune is a greenfield project. Before any implementation code is written,
we need a complete, agreed-upon specification baseline covering all major
subsystems. This change establishes that baseline.

## What Changes

This change creates the initial specification suite:

- **12 domain specs** under `openspec/specs/` covering: platform, UI framework,
  image import, tethering, library, develop, layers, masking, AI integration,
  MCP server, export, and presets.
- **Human-readable documentation** under `docs/` covering: vision, feature
  comparison, architecture, UI framework decision, dependencies, and AI design.
- **AGENTS.md** at the repository root for AI coding agent instructions.
- **OpenSpec project configuration** (`openspec/project.md`, `openspec/config.yaml`).

## Scope

This is a **specification-only** change. No implementation code is created.
The `src/` directory and Cargo workspace are intentionally NOT scaffolded yet —
that will be a follow-up change once the UI framework decision is made.

## Decisions

1. **UI framework** — CONFIRMED: `egui`/`eframe`. See `docs/ui-framework-decision.md`.
2. **License** — CONFIRMED: Apache-2.0.
3. **Project name** — CONFIRMED: Apertune.

## Non-Goals

- Writing any Rust code
- Choosing specific AI models (that happens at implementation time per provider)
- Defining the plugin/WASM system in detail (post-v1.0)
