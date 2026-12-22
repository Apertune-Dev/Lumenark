# Design: Scaffold Initial Specifications

## Approach

The specification suite is organized into three layers:

1. **`openspec/specs/`** — the source of truth. One directory per domain, each
   with a `spec.md` containing requirements (`### Requirement:`) and scenarios
   (`#### Scenario:` with WHEN/THEN). These are written to be
   implementation-agnostic — they describe WHAT the system shall do, not HOW.

2. **`docs/`** — human-readable design documents that provide the WHY and the
   HOW context: vision, competitive analysis, architecture, dependency choices,
   and the AI integration design. These are prose documents for people, not
   normative specs.

3. **`AGENTS.md`** — instructions for AI coding agents, following the
   agents.md standard. Points agents to the specs, conventions, and constraints.

## Domain decomposition rationale

The 12 spec domains map to natural subsystem boundaries that also match the
planned crate structure:

| Spec domain | Planned crate | Notes |
|---|---|---|
| platform | (workspace-wide) | Cross-cutting concern |
| ui-framework | `apertune-app` | Isolated to frontend crate |
| image-import | `apertune-import` | |
| tethering | `apertune-tether` | |
| library | `apertune-catalog` | |
| develop | `apertune-core` + `apertune-image` | |
| layers | `apertune-core` | Edit graph data model |
| masking | `apertune-core` + `apertune-image` | |
| ai-integration | `apertune-ai` | |
| mcp-server | `apertune-mcp` | |
| export | `apertune-export` | |
| presets | `apertune-core` | |

## Key design decisions embedded in the specs

1. **Layers as the primary editing paradigm** (not masks-on-a-flat-stack like
   Lightroom). Every adjustment is a layer. This is the Capture One model and
   the main differentiator.
2. **AI provider trait with per-capability routing** — no hardcoded AI vendor.
   Local-first with hosted as opt-in.
3. **MCP server as a first-class frontend** — the core is designed headless
   from day one so the MCP server and CLI share everything with the desktop UI.
4. **SQLite catalog** — single-file, portable, versioned with migrations.
5. **Non-destructive guarantee** — stated in every relevant spec. Original
   files are never modified.

## Alternatives considered

- **Single monolithic spec file** — rejected; 12 focused domains are easier to
  navigate, validate, and change independently.
- **Starting with code** — rejected; the whole point of OpenSpec is specs
  before code. The UI framework decision alone has major architectural
  implications that should be spec'd first.
