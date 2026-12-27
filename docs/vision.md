# Lumenark — Project Vision

## What is Lumenark?

Lumenark is a free and open-source RAW photo editor and digital asset manager
(DAM) built in Rust. It is designed for photographers who want professional-grade
tools without subscription fees, vendor lock-in, or privacy compromises.

## Mission

Provide a fast, private, extensible alternative to Capture One and Adobe
Lightroom Classic that runs natively on Linux, macOS, and Windows — with no
compromise on image quality, workflow speed, or user freedom.

## Design Principles

1. **Non-destructive by default.** Original files are never modified. All edits
   live in a catalog database and can be exported to XMP sidecars for portability.
2. **Local-first AI.** Every AI feature works with local models running on the
   user's own hardware. Hosted providers (Mistral, Claude, etc.) are opt-in.
3. **Layer-based editing.** Inspired by Capture One, adjustments are organized
   as stackable, maskable layers rather than a single flat edit stack.
4. **Open standards.** XMP, IPTC, EXIF, ICC profiles, and the Model Context
   Protocol (MCP) are first-class citizens.
5. **Extensible.** An MCP server exposes library and editing operations to
   external AI agents and automation tools. A plugin system allows community
   contributions without forking the core.
6. **Performance.** GPU-accelerated preview and export via `wgpu`. A 50 MP RAW
   file should preview in under 500 ms on mid-range hardware.

## Target Users

- Professional photographers seeking an open-source Capture One alternative
- Enthusiast photographers invested in the open-source ecosystem
- Linux users who currently lack a polished, commercial-grade RAW editor
- Privacy-conscious users who want AI features without cloud uploads, and to share
  photos through a server of their own
- Developers who want to automate photo workflows via MCP

## Competitive Positioning

| Dimension | Capture One | Lightroom Classic | darktable | **Lumenark** |
|---|---|---|---|---|
| Price / license | Subscription / perpetual | Subscription | Free & open source (GPL-3.0-or-later) | **Free & open source (Apache-2.0)** |
| Layers | Yes (best-in-class) | Limited (masks only) | Masks + blending | **Yes (core paradigm)** |
| Tethered capture | Yes (best-in-class) | Limited | Limited | **Yes** |
| Catalog DAM | Yes | Yes (best-in-class) | Yes | **Yes** |
| AI features | Some (cloud) | Many (cloud) | Few | **Local + hosted, user choice** |
| MCP / automation | No | No | Lua scripting | **MCP server + scripting** |
| Cross-platform | Win/macOS/iPad | Win/macOS | Win/macOS/Linux | **Win/macOS/Linux** |
| Privacy | Cloud-dependent | Cloud-dependent | Local | **Local-first** |

## Success Criteria (v1.0)

- Import RAW + JPEG from disk and directly from cameras (USB / PTP)
- Catalog with tags, ratings, color labels, virtual folders, and full-text search
- Non-destructive develop module with layers and masking
- GPU-accelerated preview and export
- Export to JPEG, TIFF, PNG, WebP, AVIF, and DNG
- MCP server exposing read/write library operations
- At least one local AI feature (e.g. AI denoise or AI sharpening) and one
  hosted AI provider integration (e.g. Mistral)
- Runs on Linux, macOS, and Windows from a single codebase
