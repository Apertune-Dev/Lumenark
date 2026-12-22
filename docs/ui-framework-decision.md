# UI Framework Decision

## Status: **DECIDED — `egui` / `eframe`** (confirmed by project owner)

**Project license: Apache-2.0** (confirmed by project owner).

## Design Direction (from mockup review)

Four UI mock-up styles were created in `mockups/` for evaluation:

| # | Style | Status |
|---|---|---|
| 1 | Capture One Dark | ✅ Liked — dense, professional |
| 2 | Lightroom Clean | ✅ Liked — modern, balanced |
| 3 | ~~Minimal Focus~~ | ❌ Rejected by project owner |
| 4 | Nordic Light | ✅ Liked — light theme option |
| 5 | Studio Pro | ✅ Liked — customizable accents |

Detailed screens for every module, built on these styles, are in `mockups/v2/`.

**Key design decisions from review:**

- **Module switcher on top right** (Library / Develop / Layers / Export) —
  confirmed as the preferred navigation pattern. Present in all mockups.
- **Theme customization is a requirement** — users SHALL be able to refine
  themes in settings: base (dark/light), accent color, panel density, canvas
  background, font size. See `openspec/specs/ui-framework/spec.md` for the
  full requirement.
- **Preset themes** will ship as starting points based on the liked mockups,
  and users can modify and save custom themes.

## Requirements for the UI Framework

A professional photo editor places unusual demands on its UI toolkit:

1. **GPU-accelerated image rendering** — smooth zoom/pan of 50+ MP images, real-time
   histogram, before/after sliders. The UI framework must coexist with a `wgpu`-based
   image pipeline.
2. **Complex, dense layouts** — multiple dockable panels (library, develop, layers,
   histogram, metadata), resizable splitters, tabbed tool groups.
3. **Custom widgets** — tone curves, color wheels, histograms, before/after sliders,
   layer stacks with drag-and-drop, mask overlays drawn on the image canvas.
4. **High-frequency updates** — slider drags must update the preview at interactive
   frame rates without dropping frames.
5. **Cross-platform** — Linux, macOS, Windows from a single codebase, with native
   window decorations, file dialogs, and HiDPI support.
6. **Apache-2.0 compatible license.**
7. **Accessibility** — keyboard navigation, screen reader support (professional
   users rely on keyboard shortcuts heavily).
8. **Mature enough for production** — or a clear path to production readiness.

## Candidates Evaluated

### 1. `egui` / `eframe`

- **Model:** Immediate mode GUI — every frame, the UI is described from scratch
- **License:** MIT / Apache-2.0
- **GPU:** Built on `wgpu` — shares the graphics stack with the image pipeline
- **Strengths:**
  - Tight `wgpu` integration — render image textures directly in the UI with
    zero-copy efficiency
  - Excellent performance for custom drawing (histograms, curves, image canvas)
  - Lightweight, fast compilation, minimal boilerplate, gentle learning curve
  - Proven in production tools (Rerun, grep.app, many game dev tools)
  - `egui_dock` provides dockable panels; `egui_extras` adds table/date widgets
  - Large community, frequent releases, extensive third-party widget ecosystem
- **Weaknesses:**
  - Immediate mode re-renders everything each frame — can degrade as UI complexity
    grows (mitigated by good module discipline and egui's built-in caching)
  - CPU-bound layout pass; very dense UIs with thousands of widgets can see
    frame drops
  - Accessibility (screen reader) support is improving but not yet best-in-class
  - Default look is utilitarian; custom theming needed for a polished pro app

### 2. `GPUI` (from Zed Industries)

- **Model:** Hybrid immediate + retained mode, GPU-accelerated scene batching
- **License:** Apache-2.0 (spun out of Zed into a standalone repo, Dec 2026)
- **GPU:** Fully GPU-accelerated rendering pipeline, targets 120 FPS
- **Strengths:**
  - **Best-in-class performance scaling** — retained-mode scene graph only
    re-renders what changes; stays fast as UI complexity grows (proven by Zed,
    one of the most demanding desktop apps in the Rust ecosystem)
  - GPU-batched rendering with explicit state updates — minimal CPU overhead
  - Flexbox layout + Tailwind-like styling — familiar to web developers
  - Plain Rust structs for state with `cx.notify()` reactivity — no VDOM
  - Cross-platform: macOS, Windows, Linux, FreeBSD, plus WebAssembly target
  - Apache-2.0 — matches project license exactly
  - Backed by Zed Industries with a dedicated team; production-proven at scale
- **Weaknesses:**
  - **Pre-1.0 and rapidly evolving** — breaking changes between releases are
    expected; adopting it means tracking upstream closely
  - **Steeper learning curve** — more boilerplate, less documentation than egui
  - **Smaller ecosystem** — fewer third-party widgets; dockable panel systems
    and specialized widgets (color wheels, tone curves) would need to be built
    in-house
  - Less battle-tested outside the Zed/Delta ecosystem compared to egui
  - Custom `wgpu` image pipeline integration is less documented than egui's
    (though GPUI exposes lower-level GPU access that makes it possible)

### 3. `iced`

- **Model:** Elm-inspired Model-View-Update (MVU)
- **License:** MIT / Apache-2.0
- **GPU:** Uses `wgpu` via `iced_wgpu`
- **Strengths:**
  - Clean, testable architecture (unidirectional data flow)
  - Native look and feel; used in System76's COSMIC desktop
  - Good widget set, strong typing
- **Weaknesses:**
  - Smaller ecosystem; fewer third-party widgets for specialized needs
  - 0.x versioning means breaking changes between releases
  - Custom drawing (histograms, curves) requires more low-level work than egui
  - Docking panel layouts require community crates of varying maturity

### 4. `Tauri` (webview-based)

- **Model:** HTML/CSS/JS frontend in a Rust native shell
- **License:** MIT / Apache-2.0
- **Strengths:**
  - Enormous web ecosystem (React, etc.) for UI development
  - Easy to find developers; fast UI iteration
- **Weaknesses:**
  - **Poor fit for image rendering** — passing large image buffers across the
    webview boundary (Rust → JS) adds latency and complexity
  - Webview overhead on Linux (WebKitGTK) can be significant
  - Binary size and memory footprint larger than native Rust UIs
  - Not ideal for the high-frequency, GPU-bound canvas a photo editor needs

### 5. `Slint`

- **Model:** Declarative DSL
- **License:** GPLv3 or proprietary commercial — **incompatible** with Apache-2.0
  project license. Using Slint under GPLv3 would force the entire application
  to be GPLv3.
- **Strengths:** Designer-friendly, good tooling, native look
- **Weaknesses:** License incompatibility; smaller community

### 6. `Dioxus`

- **Model:** React-style components
- **License:** MIT / Apache-2.0
- **Strengths:** Familiar for React developers, cross-platform including mobile
- **Weaknesses:** Less mature for complex desktop apps; smaller track record in
  production tool-grade applications; image rendering story less proven

## GPUI vs egui — Detailed Comparison

Since these are the two strongest candidates, here is a direct comparison:

| Dimension | egui | GPUI |
|---|---|---|
| **Rendering model** | Immediate mode — full UI rebuild each frame | Hybrid immediate + retained — only changed scenes re-render |
| **Performance at scale** | Good for simple/medium UIs; can degrade with thousands of widgets | Excellent — designed for Zed's dense, complex UI; scales linearly |
| **GPU utilization** | Uses wgpu but layout/paint is CPU-bound | Fully GPU-batched scenes; minimal CPU involvement |
| **Frame rate target** | 60 FPS typical | 120 FPS target on supported hardware |
| **wgpu image pipeline integration** | Seamless — same wgpu instance, zero-copy textures | Possible via low-level GPU access, but less documented |
| **Custom canvas drawing** | Excellent — immediate-mode painter API is ideal for histograms, curves | Good — custom `Scene` painting, but more boilerplate |
| **Dockable panels** | `egui_dock` — mature, ready to use | No equivalent — would need to build in-house |
| **Widget ecosystem** | Large — many third-party crates | Small — most widgets built in-house |
| **Learning curve** | Gentle — productive in days | Steep — productive in weeks; more boilerplate |
| **Documentation** | Extensive, many examples | Improving but still limited |
| **Maturity/stability** | 0.x but very stable API; widely deployed | Pre-1.0, rapid breaking changes expected |
| **Backing** | Community-driven, broad adoption | Zed Industries — dedicated team, single patron |
| **License** | MIT / Apache-2.0 | Apache-2.0 |
| **Production proof** | Rerun, grep.app, many tools | Zed editor, Delta — extremely demanding apps |
| **Accessibility** | Improving, not best-in-class | Basic; keyboard-first (Zed heritage) |

### When to choose egui:
- You want to move fast and iterate on UI quickly
- You need dockable panels and specialized widgets off-the-shelf
- You want a large community and extensive documentation
- You are comfortable with immediate-mode trade-offs at very high complexity

### When to choose GPUI:
- You are building a very complex, dense UI that must stay fast at scale
- You want the best possible rendering performance (120 FPS GPU-batched)
- You are willing to build custom widgets and panel systems in-house
- You are comfortable tracking a pre-1.0 framework with breaking changes
- You value Apache-2.0 license alignment and Zed Industries backing

## Comparison Matrix (All Candidates)

| Criterion | egui | GPUI | iced | Tauri | Slint | Dioxus |
|---|---|---|---|---|---|---|
| GPU integration | ⭐⭐⭐ | ⭐⭐⭐ | ⭐⭐⭐ | ⭐ | ⭐⭐ | ⭐⭐ |
| Performance at scale | ⭐⭐ | ⭐⭐⭐ | ⭐⭐⭐ | ⭐ | ⭐⭐ | ⭐⭐ |
| Custom canvas drawing | ⭐⭐⭐ | ⭐⭐ | ⭐⭐ | ⭐⭐ | ⭐⭐ | ⭐⭐ |
| Panel layouts (ready-made) | ⭐⭐⭐ | ⭐ | ⭐⭐ | ⭐⭐⭐ | ⭐⭐⭐ | ⭐⭐ |
| Widget ecosystem | ⭐⭐⭐ | ⭐ | ⭐⭐ | ⭐⭐⭐ | ⭐⭐ | ⭐⭐ |
| License (Apache-2.0 compat) | ⭐⭐⭐ | ⭐⭐⭐ | ⭐⭐⭐ | ⭐⭐⭐ | ⭐ | ⭐⭐⭐ |
| Documentation | ⭐⭐⭐ | ⭐⭐ | ⭐⭐ | ⭐⭐⭐ | ⭐⭐ | ⭐⭐ |
| Stability / maturity | ⭐⭐⭐ | ⭐⭐ | ⭐⭐⭐ | ⭐⭐⭐ | ⭐⭐ | ⭐⭐ |
| Learning curve | Low | High | Medium | Low | Medium | Medium |

## Recommendation

**`egui` + `eframe`** — **SELECTED** by the project owner.

**Rationale:**

1. **Time to market.** A photo editor needs many specialized widgets (histogram,
   tone curve, color wheels, layer stack, before/after slider, mask overlay).
   egui's ecosystem and simple painter API let you build these quickly. With
   GPUI, most of these would be ground-up custom work.
2. **Dockable panels solved.** `egui_dock` gives you the Lightroom-style
   workspace immediately. GPUI has no equivalent.
3. **wgpu integration is proven.** egui's wgpu backend is tightly integrated
   and well-documented for embedding custom GPU rendering.
4. **Community and documentation.** When you hit a UI problem at 2am, egui has
   answers. GPUI's documentation is still maturing.
5. **Risk.** GPUI is pre-1.0 with expected breaking changes. For a project that
   already has significant technical risk (RAW processing, GPU pipeline, AI
   integration), adding framework instability is a multiplier.

**When GPUI would be the better choice:** if the project owner prioritizes
maximum rendering performance and long-term UI scalability over development
speed, and is prepared to invest in building a custom widget library and
tracking GPUI's rapid evolution. GPUI is the technically superior rendering
architecture — egui wins on ecosystem and velocity.

## Decision

- [x] **egui** — **SELECTED** (project owner confirmed)
- [ ] GPUI
- [ ] iced
- [ ] Tauri
- [ ] Other

**Supporting crates confirmed:**

| Need | Crate |
|---|---|
| Application shell / windowing | `eframe` |
| Dockable panel layouts | `egui_dock` |
| Extra widgets (tables, spinners) | `egui_extras` |
| File dialogs | `rfd` (native dialogs) |
| Image texture rendering | `egui` built-in with `wgpu` textures |
| Theming | `egui` built-in + custom `Visuals` |

*The UI framework is no longer framework-agnostic — `egui`/`eframe` is the
chosen toolkit. The `openspec/specs/ui-framework/spec.md` has been updated
accordingly. The core crates remain UI-agnostic by design; only `apertune-app`
depends on egui.*
