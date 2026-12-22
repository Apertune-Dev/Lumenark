# AI Agent Onboarding Guide

**Read this first if you are an AI coding agent new to the Apertune project.**

This guide tells you exactly what to read, in what order, and what to do first.

## Project State: Pre-Implementation

**No code exists yet.** This is a specification-phase project. All design
decisions have been made and documented. Your job is to implement according
to the specs — not to redesign them.

## Reading Order

Read these files **in this exact order** before writing any code:

### Phase 1: Understanding (required)

| # | File | What you'll learn |
|---|------|-------------------|
| 1 | [`AGENTS.md`](../AGENTS.md) | Project rules, conventions, constraints |
| 2 | [`docs/vision.md`](vision.md) | Why this project exists, design principles |
| 3 | [`docs/architecture.md`](architecture.md) | System architecture, crate layout |
| 4 | [`docs/architecture-decisions.md`](architecture-decisions.md) | **HOW** decisions (ADRs) — read carefully |

### Phase 2: Specifications (required)

| # | File | What you'll learn |
|---|------|-------------------|
| 5 | [`openspec/project.md`](../openspec/project.md) | Spec domains overview |
| 6 | [`openspec/specs/platform/spec.md`](../openspec/specs/platform/spec.md) | Cross-platform, licensing |
| 7 | [`openspec/specs/gpu-compute/spec.md`](../openspec/specs/gpu-compute/spec.md) | GPU pipeline requirements |
| 8 | [`openspec/specs/ui-framework/spec.md`](../openspec/specs/ui-framework/spec.md) | UI requirements (egui confirmed) |

### Phase 3: Your Task (depends on assignment)

Read the spec domain(s) relevant to your assigned task, plus:

| Domain | Spec | Depends on |
|---|---|---|
| Image import | [`image-import/spec.md`](../openspec/specs/image-import/spec.md) | platform, gpu-compute |
| Library/catalog | [`library/spec.md`](../openspec/specs/library/spec.md) | platform |
| Develop/editing | [`develop/spec.md`](../openspec/specs/develop/spec.md) | gpu-compute |
| Layers | [`layers/spec.md`](../openspec/specs/layers/spec.md) | develop, gpu-compute |
| Masking | [`masking/spec.md`](../openspec/specs/masking/spec.md) | layers, ai-integration |
| AI integration | [`ai-integration/spec.md`](../openspec/specs/ai-integration/spec.md) | gpu-compute |
| MCP server | [`mcp-server/spec.md`](../openspec/specs/mcp-server/spec.md) | library, develop |
| Export | [`export/spec.md`](../openspec/specs/export/spec.md) | develop, gpu-compute |
| Tethering | [`tethering/spec.md`](../openspec/specs/tethering/spec.md) | image-import |
| Presets | [`presets/spec.md`](../openspec/specs/presets/spec.md) | develop, layers |

### Phase 4: Reference (as needed)

| File | When to read |
|---|---|
| [`docs/dependencies.md`](dependencies.md) | Before adding any dependency |
| [`docs/ai-integration.md`](ai-integration.md) | When working on AI features |
| [`docs/feature-comparison.md`](feature-comparison.md) | When unsure about expected behavior |
| [`docs/ui-framework-decision.md`](ui-framework-decision.md) | When working on UI |
| [`mockups/](../mockups/) | When implementing UI — visual reference; the detailed screens are in `mockups/v2/` |

## Where to Start

**If you have no specific assignment**, start with the vertical slice:

→ [`openspec/changes/milestone-1-minimal-pipeline/`](../openspec/changes/milestone-1-minimal-pipeline/)

This is a small, end-to-end implementation task: import a JPEG, display it,
apply one adjustment, export it. It touches every layer of the architecture
and establishes patterns for all future work.

## Rules for AI Agents

1. **Do not redesign.** The specs are the source of truth. If something seems
   wrong, flag it — don't silently change the approach.
2. **Do not add dependencies** without updating `docs/dependencies.md`.
3. **Do not skip the ADRs.** Architecture decisions in
   `docs/architecture-decisions.md` are binding.
4. **Follow the crate layout** in `docs/architecture.md`. Don't invent new
   crates or move things between crates.
5. **Non-destructive is sacred.** Never modify original image files. Ever.
6. **GPU-first.** Image operations go through the GPU pipeline. CPU fallback
   only when GPU is unavailable.
7. **Test as you go.** Every task in `tasks.md` should have corresponding tests.
8. **Update tasks.md.** Check off tasks as you complete them. Add notes about
   decisions made during implementation.

## Getting Help

- **Spec ambiguity?** Re-read the relevant spec's scenarios. If still unclear,
  document the ambiguity in your task notes rather than guessing.
- **Architecture question?** Check the ADRs first, then `docs/architecture.md`.
- **Dependency question?** Check `docs/dependencies.md` for the approved list.
- **UI question?** Look at the mockups in `mockups/` for visual reference.
