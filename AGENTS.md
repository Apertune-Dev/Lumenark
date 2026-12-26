# AGENTS.md — Lumenark

Instructions for AI coding agents working on this repository.

## Project Overview

**Lumenark** is an open-source, cross-platform RAW photo editor and digital asset
manager written in Rust. It aims to combine the best ideas from Capture One
(layer-based non-destructive editing, tethered capture) and Adobe Lightroom Classic
(catalog-based library management, AI-assisted masking) with a modern, extensible
architecture that includes an MCP server and pluggable AI backends.

- **Language:** Rust (latest stable)
- **Platforms:** Linux, macOS, Windows
- **License:** Apache-2.0 (confirmed; see `LICENSE` file)
- **Spec format:** [OpenSpec](https://openspec.dev) — all requirements live in `openspec/`

## Current State

See [`docs/roadmap.md`](docs/roadmap.md) for what works, what is next, and known
gaps. New to the project? Read [`docs/ai-onboarding.md`](docs/ai-onboarding.md).

## Commands

Run all three before calling a change done. CI runs the same checks
on Linux and Windows. macOS is only checked after merging, because GitHub has few runners.

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --all-targets
```

Run the app with `cargo run -p lumenark-app`. Set `RUST_LOG=debug` for more logs.

## Repository Layout

| Path | Contents |
|---|---|
| `crates/` | Rust workspace. [`docs/architecture.md`](docs/architecture.md) has the crate list |
| `docs/` | Design documents, ADRs, roadmap |
| `openspec/specs/<domain>/spec.md` | Source-of-truth requirements |
| `openspec/changes/<name>/` | Unfinished changes |
| `openspec/changes/archive/` | Finished changes (history, do not edit) |
| `mockups/` | HTML UI mockups, open `index.html` in a browser. Detailed screens for every module are in `mockups/v2/` (see its README) |
| `assets/lensfun/` | Lens database, CC BY-SA 3.0 (see its README) |
| `assets/logo/` | Logo mark, SVG |
| `assets/icons/` | App icons for each platform and their SVG masters (see its README) |

### Where code goes

- **Domain types without I/O:** `lumenark-core`
- **SQL and schema:** `lumenark-catalog`. Append a step to `MIGRATIONS`, never edit one
- **Saved edit format:** `edit_graph.rs`. Increase `CURRENT_VERSION` for any change and
  upgrade the previous version
- **Pixels and codecs:** `lumenark-image`
- **Workflows that combine these:** `lumenark-services`
- **Widgets, dialogs, status messages only:** `lumenark-app`

## Spec-Driven Workflow (OpenSpec)

This project follows **spec-driven development**. Do not write implementation code
without a corresponding approved spec in `openspec/specs/` or an active change in
`openspec/changes/`.

1. **Propose** — Create `openspec/changes/<change-name>/` with `proposal.md`,
   `design.md`, `tasks.md`, and delta specs under `specs/`.
2. **Apply** — Implement the tasks in `tasks.md`, checking them off as you go.
3. **Archive** — Merge delta specs into `openspec/specs/` and move the change
   folder to `openspec/changes/archive/<date>-<change-name>/`. Do this in the pull
   request that finishes the implementation, without waiting for checks by hand.
   Move those to `docs/release-checklist.md`, and what is missing on purpose to the
   known gaps in `docs/roadmap.md`. `openspec/changes/` only contains unfinished work.

`openspec/specs/` describes the application without phases or words like "this
change". It also contains requirements that are not implemented yet, so check the known
gaps in the roadmap and the code before you rely on one.

### Spec format rules

- Requirements use `### Requirement: <name>` followed by normative text (SHALL/MUST).
- Scenarios use exactly four hashtags: `#### Scenario: <name>` with **WHEN** / **THEN** steps.
- Delta specs in changes use `## ADDED Requirements`, `## MODIFIED Requirements`,
  `## REMOVED Requirements`, `## RENAMED Requirements` headers.

## Branch Naming

All changes reach upstream through a pull request from a dedicated branch;
never commit directly to `main`. Branch names use the
[Conventional Commits](https://www.conventionalcommits.org/) type prefixes
followed by a short kebab-case description: `<type>/<description>`.

| Prefix | Use for | Example |
|---|---|---|
| `feat/` | A new feature | `feat/color-grading-wheels` |
| `fix/` | A bug fix | `fix/windows-path-separator-test` |
| `docs/` | Documentation only | `docs/branch-naming-guidance` |
| `refactor/` | Restructuring without behavior change | `refactor/import-job-cleanup` |
| `perf/` | A performance improvement | `perf/thumbnail-generation` |
| `test/` | Adding or fixing tests only | `test/catalog-path-lookup` |
| `chore/` | Maintenance: dependencies, tooling, CI, builds | `chore/bump-egui` |
| `spec/` | OpenSpec proposals and changes | `spec/color-grading-wheels` |

Guidelines:

- Use lowercase kebab-case for the description; a few words is enough.
- When the work implements an OpenSpec change, reuse the change's directory
  name (`openspec/changes/<name>/`) as the description.
- One branch per pull request, branched from an up-to-date `main`. Delete the
  branch once the PR is merged.
- Older branches with `claude/` or `propose-` prefixes predate this
  convention; use the table above for new branches.

## Coding Conventions

- **Rust edition:** 2024
- **Formatting:** `cargo fmt` (rustfmt defaults)
- **Linting:** `cargo clippy -- -D warnings` must pass
- **Testing:** `cargo test` — unit tests near code, integration tests in `tests/`
- **Error handling:** `thiserror` for library errors, `anyhow` in application code
- **Async runtime:** `tokio`
- **Logging:** `tracing` + `tracing-subscriber`
- **No `unwrap()`** in non-test code (enforced by clippy); propagate errors
- **Lints:** set in `Cargo.toml` under `[workspace.lints]`. New crates need `[lints] workspace = true`
- **Unsafe code:** only inside well-documented FFI wrappers (e.g. libgphoto2, libheif)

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
- **ADR-011:** Application logic lives in `lumenark-services`, not in frontends
- **ADR-012:** Exposure, opacity and Normal blending are calculated in linear light
- **ADR-014:** Fixed order of adjustments. Tone and color work on encoded values
- **ADR-015:** Folders in the app are virtual. Only the import puts files on disk
- **ADR-016:** RAW files are decoded with `flashraw`, not with LGPL libraries
- **ADR-017:** Imports from USB cameras use `mtp-rs`
- **ADR-018:** Photos are 16-bit floating point in linear light. The look of RAW photos
  comes after all edits
- **ADR-019:** Pixels are linear sRGB without limits, tone and blend modes use Rec. 2020.
  Profiles are applied when opening, exporting, and displaying
- **ADR-020:** The crop applies to the result, masks keep their position on the photo.
  Every layer has all adjustments
- **ADR-021:** Lens correction uses the data of Lensfun, not its library. It comes before all
  other edits, in the same sampling step as the crop
- **ADR-022:** Every layer can reduce noise (first) and sharpen (last). Lengths are in photo
  pixels
- **ADR-023:** The color mixer uses hues of Oklab. Order: tone, mixer, saturation, grading
- **ADR-024:** Repairs (heal, clone) are patches in the photo, below the lens correction and layers
- **ADR-025:** Perspective is a turn of the camera, saved with the crop
- **ADR-026:** Black and white uses the color mixer, vignette and grain are adjustments
- **ADR-036:** Only the explicit, confirmed OS-trash workflow moves originals after import;
  virtual folders and catalog-only removal remain file-safe

## Key Constraints

- **Cross-platform:** All code must compile and run on Linux, macOS, and Windows.
  Guard platform-specific code with `#[cfg(target_os = ...)]`.
- **Open-source first:** Prefer pure-Rust crates with Apache-2.0-compatible
  licenses (MIT, Apache-2.0, BSD, CC0). C/C++ dependencies (LibRaw,
  libgphoto2) are acceptable behind safe wrapper crates but must be documented
  in `docs/dependencies.md`.
- **Commercial use of user works:** Every third-party library and other component
  bundled or automatically downloaded by Lumenark (including AI model weights,
  fonts, and data assets) MUST allow works created, edited, or exported with it
  to be used and sold commercially. Licenses restricting commercial use of the
  resulting works are prohibited. This does not itself require commercial
  redistribution rights for the software; that remains a separate policy check.
  See `docs/dependencies.md`.
- **Non-destructive:** Original image contents must never be modified. Edits are stored
  in a catalog database and/or XMP sidecar files. The only exception to keeping files
  in place is the explicit, confirmed OS-trash workflow in ADR-036; it never permanently
  erases files and is not exposed through MCP.
- **Privacy:** AI features must support fully local models. No image data leaves the
  machine unless the user explicitly configures a hosted AI provider.
- **GPU-first:** Image operations go through the GPU pipeline (wgpu). CPU fallback
  only when GPU is unavailable. See `openspec/specs/gpu-compute/spec.md`.

## Licensing and Distribution Notices

- Review commercial use of user works and software redistribution separately for
  every dependency and bundled asset. Record the authoritative source, license,
  attribution, and redistribution obligations in `docs/dependencies.md`.
- Preserve upstream NOTICE, patent, copyright, font, and other attribution notices.
  Apache-2.0 does not make these optional; check each component instead of assuming
  that no NOTICE is needed. The generator collects standard crate notice files,
  explicit `[[crate_files]]` entries, and every validated `cargo-about` source path;
  it rejects symlink escapes and external/ambiguous source ownership, and requires
  reviewed encoding/provenance for legacy or canonical fallback texts.
- After changing dependencies, features, release targets, bundled assets, or notice
  generator inputs, run `python3 packaging/generate_notices.py`, review the generated
  root `NOTICE`, and include it in the change. Never edit the generated file manually.
  Canonical SPDX fallbacks in `packaging/notices.toml` must pin the exact text hash
  and reviewed crate set: the complete set for sourceless variants, or the exact
  unsourced subset for mixed variants. A new fallback crate must fail generation
  until reviewed. External fetched-source paths are rejected pending explicit review.
- Keep `about.toml`, `packaging/notices.toml`, the cargo-dist target list, and the CI
  tool version aligned. Missing or unclear license information requires a reviewed
  clarification; never silently omit a component.
- Before releasing, run `python3 packaging/generate_notices.py --check`, the notice
  unit tests, `dist plan`, and the package-content checks. Every release package and
  enabled installer must include or install readable copies of the root `LICENSE`
  and `NOTICE`: cargo-dist/source/npm archives, macOS resources, RPM and SRPM
  source packages, Homebrew pkgshare, and shell/PowerShell `share/doc/lumenark`.
- After `dist build --artifacts=global`, run
  `python3 packaging/customize_installers.py`; use `--check` to verify the pinned
  installer customizations and global archives without writing. Complete customized
  blocks must occur exactly once, with no mixed original markers. Check every
  application archive independently at its exact, canonical expected path.
- Build-time code embedding, native libraries, and licenses with source, share-alike,
  font, patent, or data obligations require human review. Automation does not replace it.

## What Not To Do

- Do not commit directly to `main`; contribute through a named branch and a
  pull request.

- Do not add crates outside of an approved change.
- Do not put workflow logic in `lumenark-app`. Other frontends cannot reuse it.
- Do not record project status outside `docs/roadmap.md`.
- Do not add new dependencies without updating `docs/dependencies.md`.
- Do not add a library or bundled component whose license prevents users from
  selling works created, edited, or exported with it.
- Do not deviate from ADRs without creating a superseding ADR.
- Do not commit API keys, tokens, or secrets. AI provider credentials are configured
  by the end user at runtime, never hardcoded.
- Do not modify original image contents. Ever. Do not move or delete originals except
  through the explicit, confirmed OS-trash workflow specified in ADR-036.
