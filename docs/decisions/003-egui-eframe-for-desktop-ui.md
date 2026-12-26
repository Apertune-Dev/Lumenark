# ADR-003: egui/eframe for Desktop UI

**Status:** Accepted (confirmed by project owner)
**Date:** 2025-01 (spec phase)

## Context
Need a cross-platform UI framework for a complex photo editing application
with custom widgets (histograms, curves, layer stacks) and GPU-rendered
image canvas.

## Decision
Use `egui` with `eframe` as the application shell, `egui_dock` for dockable
panels, and `egui_extras` for extended widgets.

## Rationale
- **wgpu integration:** Shares GPU stack with image pipeline (zero-copy textures)
- **Custom drawing:** Immediate-mode painter API ideal for histograms, curves
- **Dockable panels:** `egui_dock` provides Lightroom-style workspace
- **Ecosystem:** Large community, many third-party widgets
- **License:** MIT/Apache-2.0 (compatible with Apache-2.0 project)
- **Proven:** Rerun, grep.app, and many production tools use egui

## Alternatives Considered
- **GPUI:** Technically superior rendering but pre-1.0, no dock system,
  small widget ecosystem. Rejected for velocity.
- **iced:** Clean MVU architecture but smaller ecosystem, more manual work
  for custom widgets.
- **Tauri:** Webview boundary adds latency for image rendering. Rejected.
- **Slint:** GPLv3 license incompatible with Apache-2.0. Rejected.

## Consequences
- Immediate mode requires discipline to avoid unnecessary re-renders
- Accessibility (screen reader) support is improving but not best-in-class
- Need to invest in keyboard shortcuts (photo editor requirement)
- UI code isolated to `lumenark-app` crate
