# OpenSpec Project Context

This file provides project-level context for OpenSpec tooling and AI agents.

## Project

- **Name:** Lumenark
- **Description:** Open-source, cross-platform RAW photo editor and digital asset
  manager written in Rust. Combines Capture One-style layer-based editing with
  Lightroom-style catalog management, plus local-first AI integration and an
  MCP server for automation.
- **Stage:** See `docs/roadmap.md`

## Tech Stack

- **Language:** Rust (edition 2024, latest stable)
- **Platforms:** Linux, macOS, Windows
- **UI framework:** `egui`/`eframe` (confirmed) with `egui_dock` — see
  `docs/ui-framework-decision.md`
- **GPU compute:** `wgpu`
- **Catalog DB:** SQLite (`rusqlite`)
- **RAW decoding:** `flashraw`
- **Camera I/O:** `mtp-rs` (import), libgphoto2 (tethering, not on Windows)
- **AI runtime:** `tract` (local ONNX models), Ollama through `reqwest`. Hosted APIs are planned
- **MCP:** `rmcp` (official Rust MCP SDK)
- **Async:** `tokio`

## Spec Domains

| Domain | Description |
|---|---|
| `platform` | Cross-platform targets, licensing, distribution |
| `ui-framework` | UI toolkit selection and UI/UX requirements |
| `gpu-compute` | GPU-accelerated image processing pipeline (NVIDIA, AMD, Intel, Apple Silicon) |
| `image-import` | File, folder, camera, and watch-folder import |
| `tethering` | Tethered capture from cameras |
| `library` | Catalog, tagging, rating, collections, search, metadata |
| `develop` | Global non-destructive editing operations |
| `layers` | Capture One-style layer stack and layer groups |
| `masking` | Manual and AI-assisted masking tools |
| `ai-integration` | Pluggable AI providers, local + hosted, per-feature routing |
| `mcp-server` | Model Context Protocol server exposing app operations |
| `export` | Export pipeline, formats, presets, watermarking |
| `presets` | Edit presets, profiles, and layer stack templates |
| `plugins` | Effects that users install, in a sandbox |

## Workflow

This project uses the OpenSpec **propose → apply → archive** workflow:

1. Create a change under `openspec/changes/<name>/` with `proposal.md`,
   `design.md`, `tasks.md`, and delta specs.
2. Implement tasks, checking them off in `tasks.md`.
3. Archive as described in [`AGENTS.md`](../AGENTS.md): merge deltas into
   `openspec/specs/`, move change to `openspec/changes/archive/<date>-<name>/`.

## Key Documents (human-readable)

- `docs/roadmap.md` — status, milestones, known gaps
- `docs/vision.md` — project vision and success criteria
- `docs/feature-comparison.md` — competitor feature analysis
- `docs/architecture.md` — technical architecture
- `docs/ui-framework-decision.md` — UI framework evaluation
- `docs/dependencies.md` — open-source library catalog
- `docs/ai-integration.md` — AI provider design

## Constraints

- No implementation code without an approved spec or active change.
- All specs use OpenSpec format: `### Requirement:` / `#### Scenario:` (4 hashtags).
- Original image files are never modified (non-destructive guarantee).
- AI features must support fully local operation.
