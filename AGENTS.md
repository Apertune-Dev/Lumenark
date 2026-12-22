# AGENTS.md — Apertune

Instructions for AI coding agents working on this repository.

## Project Overview

**Apertune** is an open-source, cross-platform RAW photo editor and digital asset
manager written in Rust. It aims to combine the best ideas from Capture One
(layer-based non-destructive editing, tethered capture) and Adobe Lightroom Classic
(catalog-based library management, AI-assisted masking) with a modern, extensible
architecture that includes an MCP server and pluggable AI backends.

- **Language:** Rust (latest stable)
- **Platforms:** Linux, macOS, Windows
- **License:** Apache-2.0 (confirmed; see `LICENSE` file)
- **Spec format:** [OpenSpec](https://openspec.dev) — all requirements live in `openspec/`

## Current State: Pre-Implementation

**No code exists yet.** The project is in the specification phase. All design
decisions are made and documented. Implementation starts with
`openspec/changes/milestone-1-minimal-pipeline/`.

**If you are an AI agent new to this project, read
[`docs/ai-onboarding.md`](docs/ai-onboarding.md) first.** It gives you the
exact reading order and tells you where to start.

## Repository Layout

```
apertune/
├── AGENTS.md                  # This file
├── README.md                  # Human-readable project overview
├── LICENSE                    # Apache-2.0
├── docs/                      # Human-readable design documents
│   ├── ai-onboarding.md       # ← START HERE for AI agents
│   ├── vision.md
│   ├── feature-comparison.md
│   ├── architecture.md
│   ├── architecture-decisions.md  # ADRs — binding HOW decisions
│   ├── ui-framework-decision.md
│   ├── dependencies.md
│   └── ai-integration.md
├── mockups/                   # HTML UI mockups (visual reference)
│   ├── index.html             # Gallery — open in browser
│   ├── 01-capture-one-dark.html
│   ├── 02-lightroom-clean.html
│   ├── 03-nordic-light.html
│   ├── 04-studio-pro.html
│   ├── 05-focus-mode.html
│   └── v2/                    # Detailed screens for every module (see its README)
├── assets/logo/               # Logo mark, SVG
├── openspec/
│   ├── project.md             # Project context for OpenSpec tooling
│   ├── config.yaml            # OpenSpec configuration
│   ├── specs/                 # Source-of-truth specs, one folder per domain
│   │   └── <domain>/spec.md
│   └── changes/               # Proposed changes (propose → apply → archive)
│       ├── scaffold-initial-specs/       # ✅ Completed (specs created)
│       └── milestone-1-minimal-pipeline/  # ← NEXT: implementation starts here
│           ├── proposal.md
│           ├── design.md
│           └── tasks.md
└── (crates/ — not yet created; Milestone 1 creates the workspace)
```

## Spec-Driven Workflow (OpenSpec)

This project follows **spec-driven development**. Do not write implementation code
without a corresponding approved spec in `openspec/specs/` or an active change in
`openspec/changes/`.

1. **Propose** — Create `openspec/changes/<change-name>/` with `proposal.md`,
   `design.md`, `tasks.md`, and delta specs under `specs/`.
2. **Apply** — Implement the tasks in `tasks.md`, checking them off as you go.
3. **Archive** — Merge delta specs into `openspec/specs/` and move the change
   folder to `openspec/changes/archive/<date>-<change-name>/`.

### Spec format rules

- Requirements use `### Requirement: <name>` followed by normative text (SHALL/MUST).
- Scenarios use exactly four hashtags: `#### Scenario: <name>` with **WHEN** / **THEN** steps.
- Delta specs in changes use `## ADDED Requirements`, `## MODIFIED Requirements`,
  `## REMOVED Requirements`, `## RENAMED Requirements` headers.

## Coding Conventions (when implementation begins)

- **Rust edition:** 2024
- **Formatting:** `cargo fmt` (rustfmt defaults)
- **Linting:** `cargo clippy -- -D warnings` must pass
- **Testing:** `cargo test` — unit tests near code, integration tests in `tests/`
- **Error handling:** `thiserror` for library errors, `anyhow` in application code
- **Async runtime:** `tokio`
- **Logging:** `tracing` + `tracing-subscriber`
- **No `unwrap()`** in non-test code; use proper error propagation
- **Unsafe code:** only inside well-documented FFI wrappers (e.g. LibRaw, libgphoto2)

## Binding Architecture Decisions

All architectural decisions are recorded as ADRs in
[`docs/architecture-decisions.md`](docs/architecture-decisions.md). These are
**binding** — do not deviate from them without creating a new ADR that
supersedes the old one.

Key ADRs:
- **ADR-001:** Cargo workspace with separated crates
- **ADR-002:** SQLite via rusqlite for catalog
- **ADR-003:** egui/eframe for UI
- **ADR-004:** wgpu for GPU compute
- **ADR-005:** Non-destructive edit graph
- **ADR-006:** tokio for async
- **ADR-007:** Apache-2.0 license

## Key Constraints

- **Cross-platform:** All code must compile and run on Linux, macOS, and Windows.
  Guard platform-specific code with `#[cfg(target_os = ...)]`.
- **Open-source first:** Prefer pure-Rust crates with Apache-2.0-compatible
  licenses (MIT, Apache-2.0, BSD, CC0). C/C++ dependencies (LibRaw,
  libgphoto2) are acceptable behind safe wrapper crates but must be documented
  in `docs/dependencies.md`.
- **Non-destructive:** Original image files must never be modified. Edits are stored
  in a catalog database and/or XMP sidecar files.
- **Privacy:** AI features must support fully local models. No image data leaves the
  machine unless the user explicitly configures a hosted AI provider.
- **GPU-first:** Image operations go through the GPU pipeline (wgpu). CPU fallback
  only when GPU is unavailable. See `openspec/specs/gpu-compute/spec.md`.

## What Not To Do

- Do not scaffold `crates/` or create `Cargo.toml` outside of an approved change
  (start with `milestone-1-minimal-pipeline`).
- Do not add new dependencies without updating `docs/dependencies.md`.
- Do not deviate from ADRs without creating a superseding ADR.
- Do not commit API keys, tokens, or secrets. AI provider credentials are configured
  by the end user at runtime, never hardcoded.
- Do not modify original image files. Ever.
