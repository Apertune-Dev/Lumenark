<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/logo/lumenark-on-dark.svg">
  <img src="assets/logo/lumenark-on-light.svg" alt="Lumenark logo" width="96">
</picture>

# Lumenark

[![CI](https://github.com/Apertune-Dev/Lumenark/actions/workflows/ci.yml/badge.svg)](https://github.com/Apertune-Dev/Lumenark/actions/workflows/ci.yml)
[![macOS](https://github.com/Apertune-Dev/Lumenark/actions/workflows/macos.yml/badge.svg)](https://github.com/Apertune-Dev/Lumenark/actions/workflows/macos.yml)
[![Release](https://img.shields.io/github/v/release/Apertune-Dev/Lumenark?include_prereleases&sort=semver&label=release)](https://github.com/Apertune-Dev/Lumenark/releases)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-2024%20edition-orange.svg)](https://www.rust-lang.org/)

**Open-source, cross-platform RAW photo editor and digital asset manager — built in Rust.**

Lumenark combines the best ideas from **Capture One** (layer-based
non-destructive editing, tethered capture) and **Adobe Lightroom Classic**
(catalog-based library management, AI-assisted masking) with a modern,
extensible architecture featuring local-first AI and an MCP server for
automation.

> **Status:** Alpha, for testing. The core workflow and many advanced features
> are implemented. Some v1.0 features are still missing, and many implemented
> features still need hand testing on real hardware and on Windows and macOS.
> Keep a copy of your library and photos. See the [roadmap](docs/roadmap.md) for
> the authoritative current status and known gaps.

## Implemented highlights

- **Layer-based editing** — Capture One-style stackable, maskable adjustment
  layers as the core editing paradigm, not an afterthought
- **Catalog DAM** — Lightroom-style library with ratings, color labels,
  hierarchical keywords, virtual folders, smart folders, and full-text search
- **Tethered capture** — control your camera from the app, with live view and
  auto-import (Linux and macOS, needs libgphoto2)
- **AI assistance** — keyword suggestions with Ollama, noise removal,
  enlargement, and masks of people and the sky run on *your* hardware. Hosted keyword suggestions from Mistral, Claude, and
  OpenAI-compatible providers are opt-in and configured per feature
- **MCP server** — catalog, library, import, develop, and AI tools for AI
  agents and automation via the Model Context Protocol, with read-only mode
  and audited writes
- **Lumenark Hub** — connect computers, publish photos to galleries, and share
  projects through your own [Hub server](https://github.com/Apertune-Dev/Lumenark-Hub)
- **Photos of phones** — opens HEIC, AVIF, and Apple ProRAW, with their HDR
  highlights (HEIC needs libheif with an HEVC decoder on Linux, and extensions
  from the Microsoft Store on Windows)
- **More formats with system codecs** — WebP and standalone JPEG XL open through
  the libraries installed on your computer (libwebp, libwebpmux, libjxl); AVIF
  export prefers the system encoder. What opens depends on what is installed —
  Settings → Codecs shows every format, its provider, and installation guidance
- **Cross-platform** — Linux, macOS, and Windows from a single Rust codebase
- **Non-destructive** — your original files are never modified. Period.
- **Open source** — Apache-2.0, community-driven

## Build and Run

```bash
cargo run -p lumenark-app
```

This is a development build. It has its own library and settings, in folders named
`lumenark-dev`, so it cannot damage those of an installed Lumenark. Builds with
`--release` use the real ones.

Linux needs a few system packages, listed in
[`.github/workflows/ci.yml`](.github/workflows/ci.yml).

JPEG, PNG, TIFF, and RAW photos (including Apple ProRAW) always work. See the
[list of tested cameras](docs/cameras.md). HEIC,
AVIF, WebP, and standalone JPEG XL additionally use codec libraries installed
on the system: libheif, libwebp/libwebpmux, and libjxl. If a codec is missing,
Lumenark shows a dedicated icon with installation guidance instead of the
photo, and the Settings → Codecs page lists what is available. Codec libraries
are not bundled with the app.

## Contributing

We welcome testing, code, documentation, design, and community support. Read the
[contribution guide](.github/CONTRIBUTING.md) for issue and discussion channels,
the pull-request workflow, the Apache-2.0 contribution license grant, and how
project decisions are made.

## Documentation

| Document | Description |
|---|---|
| [`docs/roadmap.md`](docs/roadmap.md) | **Current status**, milestones, known gaps |
| [`SECURITY.md`](SECURITY.md) | Supported versions, private vulnerability reporting, and disclosure process |
| [`docs/feature-map.md`](docs/feature-map.md) | What users do with the app, and what to try after a change |
| [`docs/release-checklist.md`](docs/release-checklist.md) | Trying a build by hand before a release |
| [`docs/vision.md`](docs/vision.md) | Project vision, principles, success criteria |
| [`docs/feature-comparison.md`](docs/feature-comparison.md) | Feature analysis of Capture One, Lightroom, darktable, RawTherapee |
| [`docs/architecture.md`](docs/architecture.md) | Technical architecture and crate layout |
| [`docs/photo-comments.md`](docs/photo-comments.md) | Photo discussion threads, Collaboration identity, XMP merging, and export behavior |
| [`docs/decisions/`](docs/decisions/README.md) | **ADRs** — binding architectural decisions, with an index |
| [`docs/ui-framework-decision.md`](docs/ui-framework-decision.md) | UI framework evaluation (egui confirmed) |
| [`docs/dependencies.md`](docs/dependencies.md) | Open-source libraries and license analysis |
| [`docs/licensing.md`](docs/licensing.md) | License rules, and how notices get into every download |
| [`docs/ai-integration.md`](docs/ai-integration.md) | AI provider system design |
| [`docs/hub.md`](docs/hub.md) | Connecting computers with a Lumenark Hub, publishing photos to galleries, and sharing projects |
| [Lumenark-Hub](https://github.com/Apertune-Dev/Lumenark-Hub) | The Hub server repository — run your own to connect computers and share |
| [`docs/plugins.md`](docs/plugins.md) | How to write plugins |
| [`docs/translating.md`](docs/translating.md) | How to translate the app, without programming |
| [`AGENTS.md`](AGENTS.md) | **Start here for AI agents** — rules, and what to read for each task |
| [`mockups/`](mockups/) | HTML UI mockups — open `index.html` in browser |

## Specifications (OpenSpec)

This project uses [OpenSpec](https://openspec.dev) for spec-driven development.
All normative requirements live in [`openspec/specs/`](openspec/specs/):

| Domain | Spec |
|---|---|
| Platform & licensing | [`platform`](openspec/specs/platform/spec.md) |
| UI framework & UX | [`ui-framework`](openspec/specs/ui-framework/spec.md) |
| GPU compute pipeline | [`gpu-compute`](openspec/specs/gpu-compute/spec.md) |
| Image import | [`image-import`](openspec/specs/image-import/spec.md) |
| Tethered capture | [`tethering`](openspec/specs/tethering/spec.md) |
| Library / DAM | [`library`](openspec/specs/library/spec.md) |
| Develop module | [`develop`](openspec/specs/develop/spec.md) |
| Layers | [`layers`](openspec/specs/layers/spec.md) |
| Masking | [`masking`](openspec/specs/masking/spec.md) |
| AI integration | [`ai-integration`](openspec/specs/ai-integration/spec.md) |
| MCP server | [`mcp-server`](openspec/specs/mcp-server/spec.md) |
| Export | [`export`](openspec/specs/export/spec.md) |
| Presets | [`presets`](openspec/specs/presets/spec.md) |
| Plugins | [`plugins`](openspec/specs/plugins/spec.md) |

For the headless `rmcp` server, its tools, safety model, and current phase
boundaries, see the [MCP server guide](docs/mcp-server.md).

Workflow: **propose → apply → archive**. See [`openspec/project.md`](openspec/project.md).

## Tech Stack

- **Language:** Rust (edition 2024)
- **UI:** `egui`/`eframe` with `egui_dock` for panels — see
  [`docs/ui-framework-decision.md`](docs/ui-framework-decision.md)
- **GPU:** `wgpu` for image pipeline — NVIDIA, AMD, Intel, Apple Silicon
  (Vulkan / Metal / DirectX 12 / OpenGL ES) — see
  [`openspec/specs/gpu-compute/`](openspec/specs/gpu-compute/spec.md)
- **Catalog:** SQLite (`rusqlite`)
- **RAW:** `flashraw`
- **Camera:** `mtp-rs` for USB imports and `libgphoto2` for tethering on Linux
  and macOS
- **AI:** `tract-onnx` and `tract-wgpu` for the local ONNX foundation,
  `reqwest` for Ollama, hosted providers, and explicit model downloads
- **MCP:** `rmcp` (official Rust SDK)

Full list with license analysis: [`docs/dependencies.md`](docs/dependencies.md)

## Decisions

| Decision | Status |
|---|---|
| License | ✅ Apache-2.0 (confirmed) |
| Project name | ✅ Lumenark (confirmed) |
| UI framework | ✅ egui/eframe (confirmed) |

## License

Apache-2.0. See [`docs/dependencies.md`](docs/dependencies.md)
for dependency license compatibility analysis.

The models that find people in [`assets/people/`](assets/people/README.md) are by Google and
licensed under Apache-2.0.

The model that finds the sky in [`assets/sky/`](assets/sky/README.md) was made for this project, with
freely licensed photos and annotations of [COCO](https://cocodataset.org).

The networks that remove noise in [`assets/denoise/`](assets/denoise/README.md) and enlarge photos in
[`assets/enlarge/`](assets/enlarge/README.md) were made for this project, with photos of [Open Images](https://storage.googleapis.com/openimages/web/index.html).

The lens database in [`assets/lensfun/`](assets/lensfun/README.md) comes from the
[Lensfun project](https://lensfun.github.io/) and is licensed under CC BY-SA 3.0.
