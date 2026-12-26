# Architecture Decision Records (ADRs)

This document records **binding** architectural decisions for Lumenark. Each ADR
describes not just WHAT was decided but WHY, and what alternatives were
considered. AI agents and human developers MUST follow these decisions unless
a new ADR explicitly supersedes them.

---

## ADR-001: Cargo Workspace with Separated Crates

**Status:** Accepted, amended by ADR-011 (the crate list below is the original
one; `docs/architecture.md` has the current list)
**Date:** 2025-01 (spec phase)

### Context
A photo editor has distinct subsystems (catalog, image processing, UI, AI, MCP)
that need to evolve independently and be testable in isolation.

### Decision
Use a Cargo workspace with separate crates per subsystem:

```
crates/
├── lumenark-core/      # Domain types, edit graph (no I/O, no UI)
├── lumenark-image/     # Image decode, process, encode
├── lumenark-catalog/   # SQLite storage
├── lumenark-import/    # File and camera import
├── lumenark-ai/        # AI provider abstraction
├── lumenark-export/    # Export pipeline
├── lumenark-mcp/       # MCP server
├── lumenark-cli/       # Headless CLI
└── lumenark-app/       # egui desktop app (only crate with UI deps)
```

### Rationale
- **Testability:** Core logic testable without UI or GPU
- **Dependency isolation:** UI framework only in `lumenark-app`
- **Multiple frontends:** CLI and MCP server share core crates
- **Compile times:** Changes to UI don't rebuild image processing

### Alternatives Considered
- **Single crate:** Rejected — too tightly coupled, slow compiles
- **Feature flags in one crate:** Rejected — doesn't enforce boundaries

### Consequences
- More upfront setup cost
- Need to manage inter-crate dependencies carefully
- `lumenark-core` must have zero I/O dependencies (pure types)

---

## ADR-002: SQLite via rusqlite for Catalog

**Status:** Accepted
**Date:** 2025-01 (spec phase)

### Context
Need a local database for image metadata, edit graphs, collections, and
settings. Must be cross-platform, zero-configuration, and handle millions
of rows.

### Decision
Use SQLite via `rusqlite` with the `bundled` feature (compiles SQLite from
source, no system dependency).

### Rationale
- **Single file:** Catalog is one `.lumcat` file — easy backup, move, share
- **Zero config:** No database server to install or configure
- **Battle-tested:** Lightroom, Photoshop, and countless apps use SQLite
- **SQL queries:** Smart collections are saved SQL queries
- **ACID:** Edit data is safe even on crash
- **Bundled:** No system SQLite version conflicts

### Alternatives Considered
- **PostgreSQL/MySQL:** Rejected — requires server, overkill for local app
- **Redb/sled (Rust-native):** Rejected — less mature, no SQL, smaller ecosystem
- **sqlx:** Considered — async-friendly but adds complexity; rusqlite is simpler
  for M1. May revisit for async-heavy workloads.

### Consequences
- Catalog access is synchronous (acceptable — SQLite is fast for local files)
- Need to manage schema migrations manually (use `schema_version` table)
- Large BLOBs (thumbnails) should be stored as files, not in DB

---

## ADR-003: egui/eframe for Desktop UI

**Status:** Accepted (confirmed by project owner)
**Date:** 2025-01 (spec phase)

### Context
Need a cross-platform UI framework for a complex photo editing application
with custom widgets (histograms, curves, layer stacks) and GPU-rendered
image canvas.

### Decision
Use `egui` with `eframe` as the application shell, `egui_dock` for dockable
panels, and `egui_extras` for extended widgets.

### Rationale
- **wgpu integration:** Shares GPU stack with image pipeline (zero-copy textures)
- **Custom drawing:** Immediate-mode painter API ideal for histograms, curves
- **Dockable panels:** `egui_dock` provides Lightroom-style workspace
- **Ecosystem:** Large community, many third-party widgets
- **License:** MIT/Apache-2.0 (compatible with Apache-2.0 project)
- **Proven:** Rerun, grep.app, and many production tools use egui

### Alternatives Considered
- **GPUI:** Technically superior rendering but pre-1.0, no dock system,
  small widget ecosystem. Rejected for velocity.
- **iced:** Clean MVU architecture but smaller ecosystem, more manual work
  for custom widgets.
- **Tauri:** Webview boundary adds latency for image rendering. Rejected.
- **Slint:** GPLv3 license incompatible with Apache-2.0. Rejected.

### Consequences
- Immediate mode requires discipline to avoid unnecessary re-renders
- Accessibility (screen reader) support is improving but not best-in-class
- Need to invest in keyboard shortcuts (photo editor requirement)
- UI code isolated to `lumenark-app` crate

---

## ADR-004: wgpu for GPU Compute and Rendering

**Status:** Accepted
**Date:** 2025-01 (spec phase)

### Context
Image processing must be GPU-accelerated across NVIDIA, AMD, Intel, and
Apple Silicon on Linux, macOS, and Windows.

### Decision
Use `wgpu` as the GPU abstraction layer. All image operations implemented
as WGSL compute shaders.

### Rationale
- **Cross-vendor:** Single API across Vulkan, Metal, DirectX 12, OpenGL ES
- **Cross-platform:** Works on all target platforms
- **Modern:** WebGPU-standard API, well-designed, safe
- **egui compatibility:** egui already uses wgpu — shared context
- **Rust-native:** Pure Rust, no C dependencies
- **Community:** Active development, good documentation

### Alternatives Considered
- **CUDA:** NVIDIA-only. Rejected.
- **OpenCL:** Declining support, especially on macOS. Rejected.
- **Vulkan directly:** Too low-level, massive boilerplate. Rejected.
- **Metal only:** Apple-only. Rejected.
- **DirectX 12 only:** Windows-only. Rejected.

### Consequences
- WGSL shaders need to be written and maintained
- Some vendor-specific optimizations may not be accessible
- Need CPU fallback (SIMD) for systems without compatible GPUs
- Shader compilation adds to build time

---

## ADR-005: Non-Destructive Edit Graph

**Status:** Accepted, amended by ADR-027 (conflict rule for catalog vs XMP)
**Date:** 2025-01 (spec phase)

### Context
Original image files must never be modified. All edits must be reversible,
layerable, and portable.

### Decision
Store all edits as a serialized edit graph (JSON in SQLite, optional XMP
sidecar). The graph is a list of layers, each with an operation type,
parameters, optional mask, opacity, and blend mode. Rendering evaluates
the graph on-demand.

### Rationale:
- **Non-destructive guarantee:** Originals are byte-identical forever
- **Reversibility:** Any edit can be undone by removing a layer
- **Layerability:** Capture One-style layer stack as core paradigm
- **Portability:** Edit graph can be exported to XMP sidecar
- **Small storage:** Edit parameters are tiny compared to pixel data

### Alternatives Considered
- **Destructive editing:** Rejected — violates core principle
- **Pixel-level history states:** Rejected — too much storage
- **XMP-only (no database):** Rejected — too limited for catalog features

### Consequences:
- Rendering must re-evaluate the graph on every preview update
- Need efficient graph evaluation (GPU pipeline essential)
- Edit graph format must be versioned for forward compatibility
- XMP export/import needs careful mapping of Lumenark-specific operations

---

## ADR-006: tokio for Async Runtime

**Status:** Accepted
**Date:** 2025-01 (spec phase)

### Context
Need async I/O for file operations, network requests (AI providers, MCP),
and background job processing without blocking the UI thread.

### Decision
Use `tokio` as the async runtime with `tokio-util` for cancellation tokens.

### Rationale:
- **Ecosystem standard:** Most Rust async crates target tokio
- **Mature:** Battle-tested, extensive documentation
- **Compatible:** Works with `reqwest`, `rmcp`, `sqlx` (if needed), etc.
- **Cancellation:** `CancellationToken` for clean async operation cancellation

### Alternatives Considered:
- **async-std:** Rejected — smaller ecosystem
- **smol:** Rejected — less suitable for large applications
- **No async (threads only):** Rejected — harder to compose, no cancellation

### Consequences:
- UI thread must never `block_on` — use channels to communicate
- Need careful boundary between async (I/O) and sync (CPU/GPU compute)
- `egui` is synchronous — need to bridge async results back to UI thread

---

## ADR-007: Apache-2.0 License

**Status:** Accepted (confirmed by project owner)
**Date:** 2025-01 (spec phase)

### Context
Need an open-source license that is permissive, well-understood, and
compatible with the dependency ecosystem.

### Decision
Release under Apache License 2.0.

### Rationale:
- **Permissive:** Allows commercial use, modification, distribution
- **Patent grant:** Explicit patent protection for contributors and users
- **Compatible:** All planned dependencies are Apache-2.0 compatible
- **Enterprise-friendly:** Many companies require Apache-2.0 or MIT
- **Clear:** Well-understood, standard license text

### Alternatives Considered:
- **MIT:** Also viable, but no explicit patent grant
- **MIT OR Apache-2.0:** Dual licensing adds complexity without clear benefit
- **GPLv3:** Copyleft — would restrict dependency choices (e.g. Slint)

### Consequences:
- LGPL dependencies (LibRaw, libgphoto2) must be dynamically linked
- GPL dependencies (Slint) are excluded
- Need to include license text and attribution in distributions

---

## ADR-008: rawloader as Primary RAW Decoder

**Status:** Superseded by ADR-016
**Date:** 2025-01 (spec phase)

### Context
Need to decode RAW files from many camera manufacturers. Preference for
pure-Rust solutions.

### Decision
Use `rawloader` (pure Rust) as the primary RAW decoder, with LibRaw bindings
(`rawlib`/`rsraw`) as fallback for unsupported cameras.

### Rationale:
- **Pure Rust:** No C dependencies for the common case
- **Active:** Maintained by the darktable-rs community
- **Broad support:** Covers major camera manufacturers
- **License:** MIT/Apache-2.0 (compatible)
- **Fallback:** LibRaw (LGPL, dynamic linking) for edge cases

### Alternatives Considered:
- **LibRaw only:** Rejected — C++ dependency, LGPL license complexity
- **libopenraw:** Considered — less mature Rust integration
- **dcraw:** Rejected — unmaintained

### Consequences:
- Need to test RAW decoding across many camera models
- LibRaw fallback adds a C dependency for some cameras
- RAW decoding errors need graceful handling

---

## ADR-009: rmcp for MCP Server

**Status:** Accepted
**Date:** 2025-01 (spec phase)

### Context
Need to expose Lumenark's functionality via the Model Context Protocol
for AI agent integration.

### Decision
Use `rmcp` (the official Rust SDK for MCP) for the MCP server implementation.

### Rationale:
- **Official:** Maintained by the Model Context Protocol organization
- **Rust-native:** Idiomatic Rust API with procedural macros
- **Transport support:** stdio and Streamable HTTP
- **Feature complete:** Tools, resources, prompts, sampling

### Alternatives Considered:
- **Custom implementation:** Rejected — protocol complexity, maintenance burden
- **TypeScript SDK via sidecar:** Rejected — adds Node.js dependency

### Consequences:
- MCP server runs embedded in the desktop app or as standalone binary
- Tool definitions use `rmcp` macros
- Need to handle MCP protocol versioning

---

## ADR-010: AI Provider Trait Abstraction

**Status:** Accepted
**Date:** 2025-01 (spec phase)

### Context
AI features (denoise, masking, tagging) need to support multiple backends:
local models (candle, ONNX) and hosted APIs (Mistral, Claude, OpenAI).
Users must be able to route each capability to their preferred provider.

### Decision
Define an `AiProvider` async trait. All AI features route through this
trait. Providers register themselves with capabilities they support.
Per-capability routing is stored in user settings.

### Rationale:
- **Extensible:** New providers implement one trait
- **User choice:** Per-capability routing (denoise→local, tagging→cloud)
- **Local-first:** Every capability must have a local option
- **Testable:** Mock providers for testing

### Alternatives Considered:
- **Hardcoded providers:** Rejected — inflexible, vendor lock-in
- **Plugin system for AI:** Deferred — trait approach is simpler for v1

### Consequences:
- Need to design the trait carefully (it's a core abstraction)
- Provider configuration (API keys, model paths) needs secure storage
- Error handling must distinguish provider errors from feature errors

---

## ADR-011: Application Layer in `lumenark-services`

**Status:** Accepted
**Date:** 2026-12
**Amends:** ADR-001

### Context
The architecture shows an application layer shared by all frontends, but no crate
was assigned to it. `lumenark-core` cannot hold it because core must have no I/O.
In M1 the import, edit, and export logic therefore ended up in `lumenark-app`,
where the CLI and MCP server could not reuse it.

### Decision
Add `lumenark-services`. It combines the catalog, image, and later capability
crates into complete workflows. Frontends call it and contain only presentation.
`lumenark-import` and `lumenark-export` remain planned as capability crates that
services build on.

### Rationale
- **One behavior:** Safety checks such as protecting originals apply everywhere
- **Testability:** Whole workflows are tested without a window
- **Core stays pure:** No I/O dependencies move into `lumenark-core`

### Alternatives Considered
- **Put it in `lumenark-core`:** Rejected, violates the no-I/O rule of ADR-001
- **Keep it in `lumenark-app`:** Rejected, each frontend would reimplement it
- **One crate per service:** Rejected for now, too much overhead at this size

### Consequences
- Adding a workflow touches services and a frontend
- `lumenark-services` must never depend on a UI crate
- Operations are synchronous until background jobs are introduced (ADR-006)

---

## ADR-012: Tonal Adjustments in Linear Light

**Status:** Accepted, extended by ADR-018
**Date:** 2026-12

### Context
No document defined the values that adjustments work on. M1 multiplied sRGB
values directly, so +1 EV brightened by much more than one stop. M2 moves
these calculations into shaders, which need a fixed definition.

### Decision
Exposure, opacity, and Normal blending are calculated in linear light: decode sRGB,
adjust, then encode again for display or export. Layers are not clipped between
steps.

### Rationale
- **Correct units:** One stop doubles the light, as in a camera
- **RAW-ready:** RAW sensor data is already linear

### Alternatives Considered
- **Work on sRGB values:** Rejected, EV would have no real meaning
- **Choose a wide-gamut working space now:** Deferred until RAW and color
  management are implemented. Until then colors use sRGB primaries

### Consequences
- Exposure edits saved before this change look less extreme than before
- Controls that should feel perceptually even, such as contrast, need their own curve
- Other blend modes must state whether they use linear or encoded values

---

## ADR-013: Blend Modes Use Encoded Values

**Status:** Accepted (confirmed by project owner), changed by ADR-019: no clipping above white
**Date:** 2026-12

### Context
ADR-012 defines linear light for exposure, opacity and Normal blending, and leaves
the other blend modes open.

### Decision
All blend modes except Normal use sRGB-encoded values clipped to 0-1, with the
formulas of the W3C Compositing specification. Lighter Color and Darker Color, which
it does not define, choose the color with the higher or lower luminosity. The result
is converted back to linear light before opacity and mask are applied.

### Rationale
- **Familiar results:** Overlay, Soft Light and Hard Light pivot at 50% grey. In
  linear light that pivot is a much brighter tone
- **Documented formulas:** Results can be checked against a public standard

### Alternatives Considered
- **Linear light for all modes:** Rejected, results would differ from other editors

### Consequences
- These modes clip values brighter than white. Normal does not
- Every blended layer needs two conversions per pixel

---

## ADR-014: Order and Values of Adjustments

**Status:** Accepted, changed by ADR-019: curves do not clip above white
**Date:** 2026-12

### Context
ADR-012 defines exposure in linear light and leaves controls that should feel even
open. The layers spec allowed one operation per layer.

### Decision
A layer has any number of different adjustments, always applied in the same order:

1. White balance and exposure multiply linear light
2. Brightness, contrast, shadows, highlights, whites, blacks, and curves change the
   sRGB-encoded value of each channel
3. Vibrance and saturation change the distance from grey, also on encoded values

Encoded values can be above 1, so light above white is kept. Curves are the exception:
they are defined from black to white, and clip.

### Rationale
- **Familiar results:** Middle grey is in the middle of a curve, as in other editors
- **One mask:** Everything done to an area belongs to one layer
- **Fast:** All of step 2 is a single lookup

### Alternatives Considered
- **One operation per layer:** Rejected, masks would have to be copied
- **Free order within a layer:** Rejected, results would depend on the order of clicks.
  Several layers allow any order
- **Change only the brightness, not each channel:** Rejected for now. It keeps hues
  more exact, but looks flat with strong contrast

### Consequences
- Strong contrast or curves also change saturation
- New adjustments need a fixed place in this order

---

## ADR-015: Files on Disk and Virtual Folders

**Status:** Superseded by ADR-036 only for the blanket post-import file-move prohibition
(virtual-folder decisions remain accepted; decided by project owner)
**Date:** 2026-12

### Context
Photos need a place on disk and an organization in the library. If both are the same
folder tree, a photo can only be in one place, and organizing means moving files.

### Decision
- **Files:** A photo is stored in one folder on disk. It is chosen when importing.
  Afterwards, the application does not move the file
- **Virtual folders:** All organization happens in the catalog. Moving a photo to a
  folder in the application only records that it is shown there. A photo
  can be in any number of folders

### Rationale
- **Safe:** Organizing photos cannot lose or overwrite a file
- **Flexible:** The same photo can be in a trip, a portfolio, and a client folder

### Alternatives Considered
- **Show the folders on disk and move files:** Rejected by the project owner
- **Folders on disk plus collections:** Rejected, two similar trees are confusing

### Consequences
- Virtual folders are not visible in other programs
- Files moved by other programs must be located again
- Smart collections and projects are special virtual folders

---

## ADR-016: flashraw as RAW Decoder

**Status:** Accepted
**Date:** 2026-12
**Supersedes:** ADR-008

### Context
ADR-008 chose `rawloader`, because it was thought to be under MIT/Apache-2.0. It is
under LGPL-2.1, like its successor `rawler`. ADR-007 allows LGPL libraries only if they
are linked dynamically, which is not practical for Rust crates.

### Decision
Use `flashraw` (MIT OR Apache-2.0, pure Rust). Only `raw.rs` in `lumenark-image` knows
it, so it can be replaced.

### Rationale
- **License:** Fits ADR-007 without exceptions
- **Cameras:** Supports all formats required for import, also CR3
- **Complete:** Develops the photo as well, with white balance and camera colors
- **No C++:** Builds on all platforms without other tools

### Alternatives Considered
- **`rawloader`, `rawler`, `quickraw`, LibRaw, `libopenraw`:** Rejected for now, LGPL
- **`rawshift-image`:** Not chosen, MPL-2.0
- **`zenraw`:** Rejected, AGPL or commercial
- **Only the preview in the RAW file:** Rejected, it is a finished JPEG

### Consequences
- The crate is young and has one author. A failure in it is reported as a damaged file and
  does not close the application. Updates must be checked with real photos
  (`LUMENARK_RAW_FILES`, see `raw.rs`)
- Its results are cut off at white. ADR-018 describes how highlights are kept
  until the pipeline has more bits
- An update of `flashraw` can change how a photo looks

---

## ADR-017: mtp-rs for Import by USB

**Status:** Accepted
**Date:** 2026-12

### Context
Many cameras and all newer phones do not appear as a drive. They send files with PTP or
MTP. libgphoto2 was planned for this, but it is a C library under the LGPL that is hard
to build and ship for Windows.

### Decision
Use `mtp-rs` (MIT OR Apache-2.0, pure Rust) to import photos. Only `usb_camera.rs` in
`lumenark-services` knows it. Tethered capture is not decided here (see ADR-030), since it needs commands of
each manufacturer.

A photo is downloaded to a temporary folder next to its destination and then
imported like any other file. If photos are to be removed from the camera, each one
is read a second time and compared before it is deleted.

### Rationale
- **All platforms:** Uses the USB interface of the system, and WPD on Windows
- **Testable:** It can simulate a camera, so imports are tested without hardware

### Alternatives Considered
- **`gphoto2` (libgphoto2):** Rejected for importing, LGPL and a C library
- **Trust the transfer and delete without reading again:** Rejected. It is faster, but a
  damaged photo could not be recovered

### Consequences
- On macOS, the system claims cameras for itself. The import then reports that another
  program uses the camera
- On Linux, users need permission for USB cameras. Most desktop systems give it
- Finding duplicates needs the content, so photos are downloaded again to compare them

---

## ADR-018: 16-bit Floating Point and the Look of RAW Photos

**Status:** Accepted
**Date:** 2026-12

### Context
Photos were stored with 8 bits per channel before editing. Strong edits showed steps
between tones, and light above white was lost. RAW files have 12 to 14 bits, and their
highlights are the main reason to use them.

### Decision
1. **Photos and all steps between use linear light with 16-bit floating point numbers per
   channel.** White is 1. Brighter light and colors outside of sRGB are kept.
2. **RAW photos are edited as the light of the scene.** The curve that gives them a
   normal brightness and contrast (their look) is applied after all edits. JPEG and PNG
   photos have no look.
3. **Highlights are taken from a second decoding without white balance.** `flashraw` cuts all
   channels at the limit of the first one, usually green. Red and blue often have
   one more stop. A channel at its own limit is estimated from the other two, and becomes
   white if all are at their limit.
4. **PNG exports have 16 bits per channel by default**, or 8 if the user chooses it.

### Rationale
- **Precision:** 1024 steps for each stop, also in the darkest tones. This is finer than the
  noise of a sensor in highlights, and many times finer than 8 bits
- **Range:** Up to 15 stops above white
- **Native on graphics cards:** No conversion, and every card can use it

### Alternatives Considered
- **32-bit floating point:** Rejected. Twice the memory, for differences below the noise
- **16-bit integers:** Rejected, no light above white and few steps in dark tones
- **Decode once without white balance:** Rejected. Interpolation gets visibly worse
- **Highlight modes of `flashraw`:** Rejected, they squeeze highlights below white
- **Apply the look before edits:** Rejected, it turns highlights white first

### Consequences
- Photos need twice as much memory: 8 bytes per pixel, and a third more on the
  graphics card
- Opening a RAW file takes about twice as long if it has highlights near white
- Edits of RAW photos made before this change look different
- Range masks count light above white as white
- Blend modes, curves, and the colors of files and screens followed with ADR-019

---

## ADR-019: Color Management and Light above White

**Status:** Accepted
**Date:** 2026-12

### Context
All colors were treated as sRGB. Photos in Adobe RGB or Display P3 looked too pale, and
the most saturated colors of RAW photos were lost. Curves and most blend modes
cut off light above white, which ADR-018 keeps everywhere else.

### Decision
1. **Photos are stored in linear light with the primaries of sRGB, but without limits.**
   More saturated colors have negative values.
2. **Tone, white balance, and blend modes are calculated with the primaries of Rec. 2020.**
   Almost all real colors are positive there, so changing single channels does
   not cut them off.
3. **Profiles are applied when opening, exporting, and displaying.** Every export contains
   the profile of its color space: sRGB (default), Display P3, Adobe RGB, Rec. 2020, or
   ProPhoto RGB. The user can also choose an ICC file. Its tables are looked up directly,
   because the conversion of `moxcms` is not exact enough and has no black point
   compensation. This also works for CMYK.
   The user chooses the color space of the screen or its ICC profile.
4. **Curves continue above white in their direction at white.** A curve that is flat there
   still cuts off light, because the user asked for it.
5. **Blend modes keep light above white.** Their results up to white do not change. Where a
   formula would get darker again (Screen and what is based on it), the brighter
   value wins.
6. **`moxcms` reads and writes ICC profiles, and `tiff` writes TIFF files.** Both are pure Rust.

### Rationale
- **Exact:** Photos in sRGB are stored without any loss. Storing Rec. 2020 with 16 bits
  changed dark channels of saturated colors by up to 2 of 255
- **Safe default:** sRGB exports look right in every app

### Alternatives Considered
- **`lcms2`:** Rejected, a C library
- **ProPhoto RGB for calculations:** Rejected. Two of its primaries are not real colors, which
  changes hues more when single channels are edited
- **Keep the profile of the original for exports:** Rejected. Surprising for photos on
  the web, and RAW files have none

### Consequences
- White balance, curves, saturation, and blend modes look slightly different for
  saturated colors than before. Grey is the same
- The two renderers can differ by up to 3 of 255 in nearly black channels of bright,
  saturated colors, because the GPU stores results between steps with 16 bits
- The histogram and its clipping warnings show sRGB, whatever the export uses
- Profiles of screens need a matrix. Those with tables only are refused
- The rest of the user interface is not color managed

---

## ADR-020: Crop, Layers with All Adjustments, and Subjects without AI

**Status:** Accepted (requested by project owner)
**Date:** 2026-12

### Context
The project owner asked for tools to crop and straighten, for layers that are areas with all
adjustments instead of single adjustments, and for selecting a subject. AI providers
do not exist yet.

### Decision
1. **The crop is part of the edit graph and applies to the result.** Masks and brush
   strokes keep their positions on the uncropped photo.
2. **Straightening and cropping take one step.** Renderers look up the position in the photo
   for each pixel of the result. Pixels are never rotated twice.
3. **A layer has all adjustments.** This replaces adding and removing single kinds, which came
   with Milestone 7. Neutral ones cost no time.
4. **Subjects are selected with GrabCut**, by the colors in and around a box. The mask is
   saved as a small picture.

### Rationale
- **Local and small:** GrabCut needs no model, no download, and no new dependency
- **Repeatable:** A saved mask looks the same with every later version

### Alternatives Considered
- **A segmentation model:** Better results, but it needs a runtime, a model with a
  suitable license, and the AI provider system. It stays planned
- **OpenCV:** Rejected, a large C++ library for one function
- **Mask positions relative to the crop:** Rejected. Masks would move when the crop changes

### Consequences
- The edit graph has version 4. Older versions of the app cannot read it
- Straightened photos are interpolated between four pixels, which softens them slightly.
  (Since ADR-021, 16 pixels are used.)
  Crops and turns by 90° stay exact
- Subjects with colors similar to their surroundings are found incompletely. Users can add
  more boxes or use the brush

---

## ADR-021: Lens Correction with the Data of Lensfun, but Not Its Library

**Status:** Accepted
**Date:** 2026-12

### Context
Lens correction needs measured data for each lens. The only large open collection is the
database of Lensfun. Its data is licensed under CC BY-SA 3.0, its library under LGPLv3.

### Decision
1. **The database is built into the app**, as a separate file with its own license and a
   notice. The formulas are implemented in `lumenark-image`.
2. **The lens is corrected first**, in the same sampling step as crop and rotation. Masks
   belong to the corrected photo.
3. **The values of a profile are saved with the edits**, not only the name of the lens.
4. **A profile is never applied without the user**, and never offered if it is unclear
   which lens was used.

### Rationale
- **One step:** Pixels are interpolated once, which keeps photos sharp and is fast
- **Repeatable:** A newer database does not change finished photos
- **No surprise:** Many cameras correct JPEG photos themselves. A second correction
  would bend them in the other direction

### Alternatives Considered
- **The Lensfun library, or its port to Rust:** Rejected. The LGPL is not accepted for Rust
  crates, see the dependency policy
- **Masks in positions of the file:** Would keep them in place when the correction changes, but
  gradients would be bent on the screen

### Consequences
- The edit graph has version 5. Older versions of the app cannot read it
- Masks have to move when the correction changes, see ADR-038
- The database has to be updated with `assets/lensfun/update.sh`

---

## ADR-022: Sharpening and Noise Reduction in Every Layer

**Status:** Accepted
**Date:** 2026-12

### Context
All steps so far changed each pixel on its own. Sharpening and noise reduction need the pixels
around it. Other apps apply them once to the whole photo, or in layers.

### Decision
1. **Both are adjustments of the background and of every layer**, like all others (ADR-020).
2. **Order in a layer:** noise reduction, then all other adjustments, then sharpening. This
   extends ADR-014.
3. **Both work on encoded values**, where noise is about equally strong in all tones.
4. **Lengths are measured in photo pixels.** Reduced views show what a reduced export would.
   Enlarged views show the result at 100%, enlarged.
5. **New photos start without both**, RAW photos too.

### Rationale
- **Masks:** Sharpening eyes or smoothing a sky needs no special tools
- **Honest previews:** An effect that is only visible at 100% does not appear stronger elsewhere

### Alternatives Considered
- **Once, before all edits:** Could be kept for all later renders, but masks could not limit it,
  and it would need twice the graphics memory for a photo
- **Non-local means, BM3D:** Better for repeated patterns, but many times slower
- **Changing the photo for previews to look sharper:** Would not match exports

### Consequences
- The edit graph has version 6. Older versions of the app cannot read it
- Each layer with noise reduction costs about 17 passes on the GPU
- The histogram leaves both out, because it reads single pixels

---

## ADR-023: Color Mixer and Color Grading

**Status:** Accepted
**Date:** 2026-12

### Context
Changing single colors needs a definition of hue. Coloring tones needs a definition of shadows,
midtones, and highlights. Both need a place in the fixed order of ADR-014.

### Decision
1. **Order:** tone, color mixer, vibrance and saturation, color grading. This extends ADR-014.
2. **Hue is that of Oklab.** The mixer also calculates in Oklab, starting from linear light.
3. **Colors that cannot be stored get less saturated**, and keep their hue and lightness.
4. **Grading adds a color to encoded values** by brightness, and does not change the brightness.
5. **Both are adjustments of the background and of every layer** (ADR-020).

### Rationale
- **Hue:** In HSL, blue turns purple when its saturation changes, and yellow is much brighter
  than blue at the same lightness
- **Black and white:** The mixer sets the brightness of each color, and grading adds a tone

### Alternatives Considered
- **HSL:** Simpler and known from other apps, but see above
- **A 3D lookup table:** One step for everything, but loses light above white and precision
- **Lift, gamma, gain:** Usual for video. The ranges overlap completely, which makes it harder
  to change only the shadows

### Consequences
- The edit graph has version 7. Older versions of the app cannot read it
- Values of other apps cannot be copied, as their hues and ranges differ

---

## ADR-024: Repairs of the Photo below All Layers

**Status:** Accepted
**Date:** 2026-12

### Context
The first designs had a layer type for clone and heal. A repair copies pixels from elsewhere in
the photo, while all other steps change each pixel on its own or with close ones.

### Decision
1. **Repairs belong to the photo, not to layers.** They come before the lens correction and
   everything else.
2. **Positions refer to the original photo**, so repairs stay in place when the lens correction
   changes.
3. **The CPU calculates patches**, and both renderers put them into their copy of the photo.
4. **The source is chosen once and saved.**

### Rationale
- **Below everything:** Dust is in the photo itself. Copied pixels get the same adjustments as
  their new surroundings
- **Patches:** The same result on every device, and no cost for rendering after a repair is done

### Alternatives Considered
- **A layer:** Allows opacity and blend modes. But adjustments below it would have to be rendered
  for the source as well, and masks by brightness would still see the dust
- **A step on the GPU:** Smoothing over large areas needs many passes, and every preview would
  repeat them

### Consequences
- The edit graph has version 8. Older versions of the app cannot read it
- Without a graphics card, photos with repairs need twice as much memory
- Subject selection, color pickers, and layer thumbnails read the photo with repairs. Small views
  only need a repaired copy of one smaller size, so they need little memory
- Copied repairs refer to the sensor, since dust stays there however the camera is held. Every
  photo gets its own sources

---

## ADR-025: Perspective as a Turn of the Camera

**Status:** Accepted
**Date:** 2026-12

### Context
Lines of buildings converge if the camera was not level. Correcting them moves every pixel, like
the crop and the angle do. Masks, repairs, and the tools on the photo must follow.

### Decision
1. **Perspective is part of the geometry of the edit graph**, with a vertical and a horizontal
   value. Together with the angle they can describe every way to turn a camera.
2. **It is calculated as a turn of the camera**, not as separate stretching of width and height.
3. **The focal length is assumed** to be 28 mm for all photos (in terms of 35 mm film).
4. **One solver makes lines straight**, for lines that the user drew and for those that are found.

### Rationale
- **One mapping:** The frame of the geometry already mapped the result to the photo. Now it also
  divides by a weight, so that everything which uses it follows
- **A turn:** The result looks as if the camera had been held level, with natural proportions
- **Assumed focal length:** Many photos do not have it, and edits can be copied between photos.
  Lines become straight with any value. Only proportions change slightly

### Alternatives Considered
- **Four free corners:** Can also correct photos of paper, but proportions are easily wrong, and
  three sliders for the same thing are not possible
- **A layer or filter:** The photo would be resampled twice, and masks would not follow

### Consequences
- The edit graph has version 9. Older versions of the app cannot read it
- The photo is no longer a rectangle. The crop is limited to the shape that is left
- Sharpness is chosen once for a whole view, so strongly compressed parts can look slightly rough

---

## ADR-026: Black and White, Vignette, and Grain as Adjustments

**Status:** Accepted
**Date:** 2026-12

### Context
Black and white needs a brightness for each color. Vignette and grain depend on the crop and not
only on the color of a pixel, which all other adjustments without filters do.

### Decision
1. **All three are adjustments** of the background and of every layer (ADR-020).
2. **Black and white takes the place of the color mixer**, with its hues and its transitions.
   Color grading comes after it.
3. **Vignette and grain come last**, after sharpening. The vignette multiplies linear light, and
   grain changes encoded values.
4. **Grain is calculated from positions in the crop**, by the same whole numbers on every device.
   Its size is relative to the photo.

### Rationale
- **Adjustments:** Presets, copying, masks, and undo work without anything new
- **The mixer:** No additional step, and toning (sepia, split toning) already exists as grading
- **After sharpening:** Otherwise, grain would be sharpened
- **Relative size:** Photos of different cameras look alike in the same print. Reduced pictures
  show an average of several grains, so previews and small exports look the same

### Alternatives Considered
- **Effects of the whole photo, like the crop:** Simpler, but presets would need a second part,
  and layers could not have them
- **A picture of real grain:** More authentic, but repeats, and needs data with a license

### Consequences
- The edit graph has version 10. Older versions of the app cannot read it
- The settings of the color mixer are kept, but have no effect in black and white
- With other adjustments in the same layer, effects need a group, which costs an additional step

---

## ADR-027: Hybrid Metadata — the Catalog Wins, XMP at the Edges

**Status:** Accepted, amended by ADR-047 (versioned foreign develop mappings)
**Date:** 2026-12
**Amends:** ADR-005 (the edit-graph storage decision is unchanged; this adds the conflict rule)

### Context
ADR-005 chose "edit graph as JSON in SQLite, optional XMP sidecar" and rejected
XMP-only, but left unspecified how the catalog and sidecars interact when both
exist. Two writable stores would diverge: orphaned sidecars after renames, no
transactions, and unpredictable timestamp merges. Users migrating from
Lightroom/darktable also need their flat metadata to survive the move.

### Decision
1. **The SQLite catalog is the single system of record** for all image state
   during a session. XMP files are projections read or written at defined
   edges, never a concurrent master.
2. **Three XMP touchpoints:**
   - **Read on import** (one-way, into the catalog): flat metadata and any
     `lumenark:` edit graph are ingested when a file enters the catalog.
   - **Write on export** (embedded in the exported file): current flat metadata
     travels with shared images, governed by Metadata Control.
   - **Optional sidecar write-back** (Settings toggle, default off): a
     `<filename>.xmp` projection written after a successful catalog save.
     Users can also write it for selected photos while this is off.
3. **Conflict rule — the database wins:**
   - During a session the catalog is authoritative; sidecars are never read to
     override catalog state.
   - Sidecars are read only at import.
   - No timestamp-based auto-merge; a newer foreign sidecar never silently
     overrides the catalog.
   - Changing existing catalog state from a sidecar requires an explicit
     per-image user action ("Re-import metadata from sidecar").
4. **Two fidelity tiers:** flat metadata (rating, label, keywords, caption,
   copyright, creator, GPS, capture time) round-trips through standard
   XMP/IPTC fields with other apps; the edit graph round-trips only through
   the custom `lumenark:` namespace (Lumenark-only fidelity). Foreign develop
   settings (`crs:`, `lr:`) are handled only through the versioned, explicit
   mapping subsets and conflict rules in ADR-047; unsupported settings are
   reported and preserved, never silently applied or written.
5. **Virtual copies:** sidecar write-back writes the base variant only;
   additional variants are catalog-only.

### Rationale
- **One master:** a single authoritative store cannot diverge from itself;
  projections cannot corrupt it
- **Predictability:** no automatic merge means no silent loss of catalog work
- **Migration:** reading flat metadata on import preserves users' existing
  ratings/keywords when they switch to Lumenark
- **Portability:** optional sidecar write-back lets originals + sidecars
  survive catalog loss and move between the user's own machines
- **Honest interop:** claiming full edit portability via XMP would be false —
  layer graphs do not map to other apps' develop models

### Alternatives Considered
- **Timestamp-based auto-merge:** Rejected — unpredictable, can silently
  discard the newer edit, and cannot merge layer graphs meaningfully
- **Sidecar as a second live master (two-way sync):** Rejected — two writable
  stores diverge (orphans after renames, no transactions, partial writes)
- **Writing XMP into original RAW files:** Rejected — violates the
  non-destructive guarantee
- **XMP-only (no database):** Rejected in ADR-005 — too limited for catalog
  features; reaffirmed here

### Consequences
- The full specification lives in `openspec/changes/archive/2026-12-24-hybrid-xmp/` (proposal,
  design, delta specs for the library and export domains)
- Implementation requires a pure-Rust XMP reader/writer dependency, to be
  added to `docs/dependencies.md` through that change
- Sidecar write-back of virtual copies is limited to the base variant
- The edit graph keeps its versioned JSON format in SQLite (ADR-005);
  `CURRENT_VERSION` rules are unchanged

---

## ADR-028: The JPEG of a RAW Photo Is a Companion File

**Status:** Accepted
**Date:** 2026-12

### Context
Cameras can save a RAW and a JPEG file for each shot. Users see them as one photo, with one rating
and one set of edits. The catalog had one entry for each file.

### Decision
The catalog has an entry for the RAW file only. The table `companions` stores the JPEG for the path
of the RAW file. The JPEG has no metadata and no edits of its own.

### Rationale
- Everything that works with photos, such as filters, folders, counts, and exports, needs no
  exception for pairs
- The table belongs to the file and not to an entry, so virtual copies share the JPEG

### Alternatives Considered
- **Two entries with a link:** Keeps the edits of both, but every list, count, and change would have
  to skip or repeat one of them
- **Only hiding one of the photos in the grid:** Simple, but ratings and keywords would differ
  without the user noticing

### Consequences
- Combining photos can delete edits of the JPEG, so the user is asked first
- The JPEG cannot be shown or exported while it is a part of a pair

---

## ADR-029: Look into Watched Folders Regularly

**Status:** Accepted
**Date:** 2026-12

### Context
Photos should be imported as soon as they appear in a folder. `notify` was planned for this, which
uses events of the operating system.

### Decision
List the folder every second instead, on a thread of its own. If this takes long, wait four times
as long before the next time.

### Consequences
- It works in the same way everywhere, including network drives, which often send no events
- No new dependency
- Events do not tell when a file is complete, so the app would have to look at it repeatedly anyway
- Very large folders are read again and again while they are watched

---

## ADR-030: Load libgphoto2 for Tethering, but not on Windows

**Status:** Accepted
**Date:** 2026-12

### Context
Taking photos, live view, and most settings need commands that differ between manufacturers, and often
between models. ADR-017 left open how to do this. `mtp-rs` can send any command, but knows none of them.

### Decision
Use libgphoto2, which supports these commands for hundreds of cameras. Load it with `libloading` when
the user opens tethering, instead of linking it. Only the crate `lumenark-tether` knows it.

Leave tethering out of the build for Windows. A watched folder is the alternative there. Importing
photos from cameras stays with `mtp-rs` on all systems.

### Alternatives Considered
- **Own commands with `mtp-rs`:** They would work on more systems and need no C library. But the commands
  of Canon, Nikon, Sony, and others are not documented officially, and cannot be tested without a camera
  of each kind
- **`gphoto2` (gphoto2-rs):** Links the library, so the app could not start without it, and every
  computer that builds the app would need it
- **Shipping libgphoto2 for Windows:** There is no official version. It would have to be built and
  maintained here with its many drivers, and users would have to replace the driver of their camera
  with another tool, after which other software cannot use it

### Consequences
- Users of Linux and macOS install libgphoto2 themselves. The RPM package recommends it
- The app starts without it, and its license (LGPL) does not extend to the app
- `lumenark-tether` contains `unsafe` code. Every block says why it is correct
- Windows has no tethering until somebody solves the driver problem

---

## ADR-031: Plugins Are WebAssembly without Access to the Computer

**Status:** Accepted
**Date:** 2026-12

### Context
Others should be able to add effects. Users install plugins from people they do not know, and photos are often
private. A plugin must work on all systems, and must not take the app down with it.

### Decision
A plugin is one WebAssembly file, with its description in a custom section. `wasmtime` runs it, and only the
crate `lumenark-plugin` knows it. Plugins get no functions from the app: a file with any import is refused. Memory
and time are limited, and every call starts from the beginning.

`lumenark-image` has a list of effects for the whole process, and does not know where they come from. Photos with
effects are rendered on the CPU.

### Alternatives Considered
- **Native libraries:** Faster, but they can do everything the user can, can crash the app, and need a file for
  each system
- **A scripting language (Lua, Rhai):** Easier to write, but far too slow for millions of pixels
- **Shaders (WGSL):** Fast, but a mistake can stop the graphics card for the whole system, and there would be no
  way to run them where Lumenark works without one
- **The WebAssembly component model (WIT):** Describes interfaces better, but needs more tools for authors, and
  much more code here. The interface has two functions
- **`wasmi`:** A smaller interpreter, but many times slower
- **A ZIP file with the manifest next to the code:** More to unpack and to check, without an advantage

### Consequences
- Plugins need no permissions, because there is nothing to permit. Export formats and AI providers will need
  some, in a later version of the interface (`api`)
- Photos with effects are slower to render than others, especially with a good graphics card
- `wasmtime` compiles plugins to machine code while the app runs. If the app for macOS is ever signed with the
  hardened runtime, it needs the entitlement for that (`com.apple.security.cs.allow-jit`)
- The edit graph has version 12. Older versions of the app cannot read it

---

## ADR-032: Camera Profiles before and Looks after All Edits

**Status:** Accepted
**Date:** 2026-12

### Context
Photographers want to start with the colors of their camera, and to give photos a style, such as film or black
and white. Both exist as files that other applications can read: camera profiles of the DNG format (`.dcp`) and
color tables (`.cube`).

### Decision
A camera profile consists of two parts, as the DNG specification describes. Its matrix and hue table come before
all edits, and its look table and curve come after them, where the curve of the decoder (ADR-018) was. The
renderer applies them, not the decoder: the colors of the decoder depend on those of the camera only by a matrix,
which is reversed first.

A look comes after everything else, also after that curve, so that it changes RAW photos and JPEGs in the same
way. Built-in looks are ordinary adjustments, whose values are saved with the photo. Color tables work on
encoded sRGB, which most of them are made for.

Imported files are copied to a folder of the user. Photos refer to them by the hash of their content.

### Alternatives Considered
- **Let `flashraw` apply profiles:** Much less code, but it cuts off highlights above white before, and the photo
  would have to be decoded again for every change
- **Turn profiles into color tables:** Only one kind of table to render, but it would lose light above white and
  precision in the shadows
- **Looks as layers:** Would allow masks and several looks, but layers are below the curve of RAW photos, so the
  same look would be too strong there
- **Save color tables with the photo:** Nothing could be missing, but every photo would need up to 3 MB
- **Names of film brands:** They are trademarks, and the looks are not measured from real films

### Consequences
- A test compares profiles with the results of `flashraw`
- If a file is missing, previews leave it out with a warning, and exports fail, as with plugins (ADR-031)
- Light above white is lost where a color table is used
- The edit graph has version 13. Older versions of the app cannot read it

---

## ADR-033: Starting Values and Hot Pixels of RAW Photos

**Status:** Accepted
**Date:** 2026-12

### Context
RAW photos looked worse than the JPEG photos of the same camera until somebody edited them. They were soft and
noisy, and had colored dots from hot pixels. Purple and green fringes, which no lens profile describes, could not
be removed.

### Decision
New RAW photos start with sharpening and noise reduction. These are ordinary adjustments of the background that
the user can see and change. The edit graph also stores what they were at the start, so that the app can reset to
them, and knows that they are not an edit.

Hot pixels are part of decoding, not of the edits. They are found in the values of the sensor, where they differ
clearly from small lights, and repaired after interpolation, because `flashraw` cannot develop changed values.

Fringes are removed by a filter (ADR-022) before all other steps. It removes color, and only near strong edges.

### Alternatives Considered
- **Strength by the ISO value inside of the renderer:** Nothing to store, but the sliders would show 0 for a photo
  that is changed, and a later version with other values would change finished photos
- **An import preset with these values:** Exists already, but nobody would find it, and it is the same for all ISO
  values
- **Noise reduction of `flashraw`:** Measures the noise, but every change would need decoding again
- **Find hot pixels after interpolation:** No additional reading of the sensor, but they look like stars there
- **Interpolate again with own code:** Would leave no trace of a hot pixel, but replaces the most difficult part of
  the decoder

### Consequences
- All RAW photos in the library lose their hot pixels, also those that are finished. Everything else stays the same
- There is no switch for hot pixels. A star that is smaller than one pixel could be removed
- Without a graphics card, RAW photos are slower to show and export, because both filters are always used
- The edit graph has version 14. Older versions of the app cannot read it

---

## ADR-034: sRGB While the System Converts Colors

**Status:** Accepted, amended by ADR-035
**Date:** 2026-12

### Context
The user chooses the color space or the ICC profile of the screen (ADR-019). This is only right if
the system passes colors on unchanged. macOS always converts colors, because `wgpu` marks windows
as sRGB. Windows does it if HDR or automatic color management is on. Colors were then converted
twice.

### Decision
1. **The app asks the system who converts colors, and uses sRGB if the system does.** The choice
   of the user is kept.
2. **The crate `lumenark-screen` asks Windows with `windows-sys`.** Only this crate contains
   the `unsafe` code for it.
3. **On Linux, the settings explain when to choose sRGB.** Desktops have no common way to ask.

### Rationale
- **Nothing to set up:** Most users do not know which programs convert colors
- **Safe:** sRGB is never wrong while the system converts, only less saturated than possible

### Alternatives Considered
- **Windows with a larger color space, or 16 bits for HDR:** Better, but `egui` chooses the format
  of the window and offers no other. Possible later
- **Only explain it in the settings:** Rejected. HDR is turned on and off often

### Consequences
- Photos are limited to sRGB on Macs, and on Windows with HDR
- An own ICC profile has no effect there. The profile that is set in the system is used

---

## ADR-035: Colors of Each Screen from the System

**Status:** Accepted
**Date:** 2026-12

### Context
The user had to choose the colors of the screen, and there was one choice for all screens. Most
people do not know what to choose, and the second window is meant for another screen. Macs were
limited to sRGB, because `wgpu` marks windows as sRGB (ADR-034).

### Decision
1. **The app uses the ICC profile that is set in the system** for the screen that shows the middle
   of a window. Each window has its own. The user can choose something else for each screen.
2. **Windows are Display P3 on macOS.** The app sets the color space of the layer of `wgpu` itself
   for every frame, because `egui` has no option for it.
3. **On Wayland, the app uses sRGB,** which desktops expect. They do not tell where a window is.
4. **All of it is in `lumenark-screen`,** with `windows-sys`, `x11rb`, and `objc2`. Others already
   use them.

### Rationale
- **Nothing to set up:** Calibration programs and vendors set the profile in the system
- **Same colors as in other apps,** because these use the same profile

### Alternatives Considered
- **Convert to the profile of each screen on macOS:** Rejected. macOS already does that, also for
  windows on two screens
- **An own version of `egui` that sets the color space:** Rejected, because it has to be kept up to
  date. An option in `egui` would be best
- **The color management protocol of Wayland:** Needs access to the surface of the window, and only
  some desktops support it. Possible later

### Consequences
- Setting the color space on macOS depends on how `wgpu` creates its layer. If that changes, the app
  falls back to sRGB
- Buttons are slightly more saturated on macOS
- Photos are still limited to sRGB on Windows with HDR, and on Wayland

---

## ADR-036: Explicit OS Trash Is the Only Post-Import File Move

**Status:** Accepted
**Date:** 2026-12
**Supersedes:** ADR-015 (only its blanket prohibition on moving files; virtual folders are unchanged)

### Context
Users need a way to discard selected photos completely, not only remove their
catalog entries. ADR-015 said that the application never moves a file after
import. A blanket exception would make virtual-folder organization unsafe, while
permanent erasure would make a mistake unrecoverable.

### Decision
1. **Virtual organization remains non-destructive.** Folders, keywords,
   projects, ratings, and catalog-only removal never move or delete files.
2. **One explicit exception:** a separate warning-marked right-click action,
   confirmed by the user, moves selected originals, existing XMP sidecars, and
   stored RAW+JPEG companions to the OS trash/recycle bin. It never falls back
   to permanent erasure and is not exposed through MCP.
3. **Shared files are protected.** Every virtual copy/reference must be selected;
   missing primaries and ambiguous sidecars block their unit before any move.
4. **Failures are visible.** Each original/pair is independent. Files move before
   their catalog rows are deleted in a separate transaction. Partial moves and
   catalog failures are reported with already-moved paths.
5. **No application undo:** successful filesystem moves clear library undo/redo
   history. Recovery is through the OS followed by reimport; restoring files does
   not restore deleted catalog edit graphs or metadata.
6. The OS backend sits behind `TrashMover` in `lumenark-services`, so the
   currently unmaintained MIT-licensed `trash` crate can be replaced without
   changing the safety workflow.
7. Active imports, watched folders, exports, sidecar writers, and photo/thumbnail
   loads must finish before deletion. Catalog revalidation, fail-closed
   physical-alias checks, and stale-load invalidation protect against concurrent
   changes.

### Rationale
- **Recoverable:** the OS trash is safer than permanent erasure
- **Explicit:** no organizing, editing, import, export, or MCP operation can move
  an original implicitly
- **Honest:** filesystem and SQLite operations cannot be atomic, so partial
  success is reported rather than hidden

### Alternatives Considered
- **Permanent deletion:** Rejected; a mistaken click could not be recovered
- **Only catalog removal:** Rejected; it does not let users discard files
- **Infer RAW+JPEG pairs from names:** Rejected; an unselected catalog photo
  could lose its file. Only stored companions are included
- **A background delete in this change:** Rejected initially; a stale preflight
  could race catalog changes. A future implementation must revalidate and
  exclude concurrent writers

### Consequences
- Originals can leave their imported folder only through the confirmed trash
  action; their contents are still never edited destructively
- OS restoration does not restore catalog state, so users must reimport
- The trash backend needs hand testing on Linux, macOS, and Windows and a
  maintained replacement or sustained ownership before release
- No catalog migration is needed; existing catalog-only removal and undo stay
  unchanged

---

## ADR-037: High Dynamic Range with a Changed Copy of egui-wgpu

**Status:** Accepted
**Date:** 2026-12

### Context
RAW photos contain highlights that are brighter than white (ADR-019). HDR screens can show them, and
`wgpu` supports windows for them on Linux, Windows, and macOS. But `egui-wgpu` always chooses an
ordinary window with 8 bits, and has no option for others. Files also cut these highlights off.

### Decision
1. **HDR is a property of the screen or the file,** like a color space. Edits stay the same, and so
   does their format. Only the last step differs: instead of getting closer to white, the curve of a
   photo goes on above it, up to what the screen can show.
2. **`vendor/egui-wgpu` is a copy with small changes.** `egui` draws into a texture with floating
   point numbers, and a last pass turns it into what the window expects: HDR10 on Linux, and linear
   light on Windows and macOS. All changes are marked with "Lumenark". The change that adds the
   copy is separate, so a comparison shows the rest.
3. **The desktop tells whether HDR is on,** through the color management protocol of Wayland. The
   graphics driver does not: it offers HDR on every screen. `lumenark-screen` has its own connection
   for this, without `unsafe` code. On Windows and macOS, `wgpu` knows it.
4. **HDR is off until the user turns it on,** because it has not been tried on real screens.
5. **JPEG files contain the usual photo and a gain map** (Ultra HDR and ISO 21496-1). **AVIF files
   contain HDR10** with 10 bits. Highlights in files are up to about five times as bright as white
   (1000 cd/m²).

### Rationale
- **HDR10 on Linux:** GNOME and KDE both support it, and its brightness has a clear meaning
- **Gain maps:** One file looks right everywhere, and browsers and phones know it

### Alternatives Considered
- **Wait for `egui`:** There is no plan for HDR in it
- **An own window only for photos:** Would lose zooming, brushes, and overlays on the photo
- **The surface of the window for asking the desktop:** Needs `unsafe` code. The size of the screen
  is enough to find it
- **HDR10 in PNG, or JPEG XL:** Few apps show them right

### Consequences
- The copy has to be updated together with `egui`
- GNOME does not tell how bright a screen gets. Highlights are four times as bright as white then,
  unless the user chooses the brightness of the screen
- With two screens of the same size on Wayland, HDR is used if one of them has it. The desktop
  converts the window for the other one
- HDR needs GNOME 48 or KDE Plasma 6.3, and Mesa 25.1: Fedora 42 and Ubuntu 25.10 or later

---

## ADR-038: Move Masks When the Lens Correction Changes

**Status:** Accepted
**Date:** 2026-12

### Context
Masks belong to the photo with a corrected lens (ADR-021). If the correction changed after a mask
was drawn, the photo moved below it, and the mask no longer covered what the user had selected.

### Decision
1. **Changing the correction moves the masks** of all layers, so that they stay on the same part
   of the photo. The positions are saved with the edits as before.
2. **Every change begins with the masks from before the first one**, as long as the user does
   nothing else in between.
3. **Shapes keep their kind.** Only their points, sizes, and rotation change.

### Rationale
- **Straight gradients:** Masks still belong to the photo that the user sees
- **No new format:** Older versions of the app can read the edits, and rendering is as fast as before
- **From the start:** A slider makes many small changes. Pictures of subjects would become blurry,
  and small errors would add up

### Alternatives Considered
- **Masks in positions of the file:** Rejected in ADR-021, because gradients would be bent
- **Save the correction that each mask was drawn with, and convert it for rendering:** Exact for
  any order of changes, but needs a new version of the edit graph and conversions in every tool

### Consequences
- An ellipse stays an ellipse, and a brush stroke has one width, so edges can differ slightly after
  strong corrections
- Long straight parts of brush strokes get more points
- Points of masks can be outside of the photo. Commands of the MCP server accept that for masks
  that exist, but not for new ones
- Masks that shifted in older versions of the app stay where they are

---

## ADR-039: Apply the Gain Map of a Photo after All Edits

**Status:** Accepted
**Date:** 2026-12

### Context
HDR photos of phones are ordinary JPEG photos with a gain map: a second, smaller image that tells how
much brighter each part is on an HDR screen. The app shows and exports highlights brighter than white
since ADR-037, but only RAW photos had them.

### Decision
1. **The ordinary photo stays what is edited.** The gain map is kept next to it, and multiplies the
   result after all edits, only for HDR screens and HDR files.
2. **It is read at the same positions as the photo,** so it follows the crop and the lens. Repairs are
   applied to it as well.
3. **Edits that give a photo other colors** (black and white, creative looks) get one factor for all
   channels.
4. **The reader is our own code** (`gain_map.rs`). It knows Ultra HDR, ISO 21496-1, and the format of
   iPhones.
5. **The histogram continues above white** while HDR is on. Its highlight warning is about what the
   screen cannot show.

### Rationale
- Edits made before this change, and everything without HDR, give exactly the same result
- The format is made for this: editors that only know the ordinary photo keep a map that fits

### Alternatives Considered
- **Multiply before the edits,** as if it were a RAW photo: Curves, looks, and noise reduction are made
  for the ordinary photo, and would change what it looks like without HDR
- **libultrahdr:** A C++ library, and it does not know the format of iPhones

### Consequences
- Making a photo darker also makes its brighter highlights darker, but does not bring back details
  that the ordinary photo lost
- HEIC and AVIF photos cannot be opened at all, so iPhone photos need the setting "Most Compatible"

---

## ADR-040: HEIC with the Decoder of the System, AVIF with Our Own

**Status:** Accepted
**Date:** 2026-12

### Context
iPhones save HEIC photos by default, and Canon, Sony, and others offer them. HEIC and AVIF files have the
same structure (HEIF), but different compression: HEVC, which is covered by patents that need a paid
license in many countries, and AV1, which is free. Fedora leaves out HEVC for this reason.

### Decision
1. **The app contains no decoder for HEVC.** It uses the one of the system: ImageIO on macOS, the
   extensions of the Microsoft Store on Windows, and libheif on Linux, which is loaded when it is needed
   like libgphoto2 (ADR-030). Without a decoder, a message says what to install
2. **AVIF pictures are decoded with `rav1d`,** so they open everywhere
3. **Our own code reads the structure of the files:** size, rotation, metadata, colors, and gain maps.
   Decoders get a small file with only one picture, without rotation and colors
4. All of this is in the crate `lumenark-heif`
5. **Photos in HDR10 or HLG open like RAW photos:** light above white is kept, and can be recovered by
   making the photo darker. Gain maps work as in JPEG files (ADR-039)

### Rationale
- Systems differ in whether they turn photos, convert colors, or find gain maps. This way, a photo looks
  the same everywhere, and most code can be tested on any system
- Importing already fails without a decoder. Otherwise, users would find gray photos in the library later

### Alternatives Considered
- **A decoder for HEVC in Rust:** Several exist, but shipping one needs a patent license, no matter which
  license its code has
- **`libheif-rs`:** Links the library, so the app could not start without it
- **libheif for AVIF as well:** Users would have to install it for a format without patents
- **`avif-decode`:** Needs a newer Rust than the build machines have, and does not read gain maps
- **The assembler code of `rav1d`:** Twice as fast, but needs `nasm` for building. A photo with 24
  megapixels takes less than a second without it

### Consequences
- HEIC photos do not open on Fedora without RPM Fusion
- `lumenark-heif` contains `unsafe` code for four interfaces. Every block says why it is correct
- Only the part for Linux can be tested automatically everywhere. The runner for macOS tests ImageIO

---

## ADR-041: Videos Are in the Library, but Other Programs Play Them

**Status:** Accepted
**Date:** 2026-12

### Context
Cameras and phones store videos next to photos. Users who empty a memory card want to have both in one place.

### Decision
1. **A video is an entry of the catalog like a photo,** with the format `video`. Ratings, labels, keywords,
   folders, sidecars, and the trash work the same
2. **The app does not decode videos.** Opening one starts the default program of the system, with the crate
   `open`. Only files with the extension of a video are opened this way, because the system would run others
3. Everything about the look of photos leaves videos out: Develop, the loupe, comparing, exports, and AI
4. `lumenark-image` reads the size, time, and location of MP4 and MOV files. Other formats have none
5. Videos of a folder are compared with the library by name, size, and time, like photos on a USB camera.
   The import itself still compares the content

### Alternatives Considered
- **A player in the app:** Needs decoders for H.264 and HEVC, which are patented (ADR-040), sound, and
  much work, while each system has a good player
- **Copying videos without adding them to the library:** They could not be found again there

### Consequences
- Versions before this one cannot read a catalog that contains videos
- Videos have no picture in the library, only a sign for playing

---

## ADR-042: Lens Correction from the Photo Itself

**Status:** Accepted
**Date:** 2026-12

### Context
New lenses are missing in the Lensfun database (ADR-021) until volunteers have measured them. Many RAW
photos contain what the manufacturer measured, for the focal length, aperture, and distance of this
photo. `flashraw` reads it for Sony, Panasonic, Leica, Olympus, OM System, Fujifilm, Nikon Z, and DNG
files.

### Decision
1. **These values are brought into the formulas of a lens profile,** by least squares. Rendering, masks,
   amounts, and saved edits work the same for both sources
2. **Formulas that do not fit are not used:** more than 0.1% of half the diagonal for distortion, 0.012%
   for color fringes, and 2% for brightness. This includes lenses with another center
3. **Only what `flashraw` confirmed is used.** Dark corners of Sony cameras are left out. In two photos
   of an ILCE-7M5, the JPEG files of the camera had 0.02 stops where the table said 0.14
4. **The database comes first** if it or an imported profile knows the lens, because it often also has dark corners. The user
   can choose between both
5. **A setting lets new RAW photos start with a corrected lens.** It is off at first. What a photo
   started with is saved, so that this is no edit, and resetting returns to it
6. DNG files can require a correction. Decoding does it, so that these photos have no profile

### Alternatives Considered
- **Let `flashraw` correct the pixels:** Would interpolate twice, and nothing could be adjusted
- **Tables instead of formulas:** Exact, but would need another shader, and more space in every edit
- **Always use what the photo contains:** Would change the look of photos without asking

### Consequences
- The edit graph has version 15. Older versions of the app cannot read it
- Camera JPEG files are never corrected by the setting, because cameras often did it already

---

## ADR Index

| ADR | Title | Status |
|-----|-------|--------|
| 001 | Cargo Workspace with Separated Crates | Accepted, amended by 011 |
| 002 | SQLite via rusqlite for Catalog | Accepted |
| 003 | egui/eframe for Desktop UI | Accepted |
| 004 | wgpu for GPU Compute and Rendering | Accepted |
| 005 | Non-Destructive Edit Graph | Accepted, amended by 027 |
| 006 | tokio for Async Runtime | Accepted |
| 007 | Apache-2.0 License | Accepted |
| 008 | rawloader as Primary RAW Decoder | Superseded by 016 |
| 009 | rmcp for MCP Server | Accepted |
| 010 | AI Provider Trait Abstraction | Accepted |
| 011 | Application Layer in `lumenark-services` | Accepted |
| 012 | Tonal Adjustments in Linear Light | Accepted |
| 013 | Blend Modes Use Encoded Values | Accepted |
| 014 | Order and Values of Adjustments | Accepted |
| 015 | Files on Disk and Virtual Folders | Superseded by 036 for post-import moves; virtual folders unchanged |
| 016 | flashraw as RAW Decoder | Accepted |
| 017 | mtp-rs for Import by USB | Accepted |
| 018 | 16-bit Floating Point and the Look of RAW Photos | Accepted |
| 019 | Color Management and Light above White | Accepted, amended by 034 |
| 020 | Crop, Layers with All Adjustments, and Subjects without AI | Accepted |
| 021 | Lens Correction with the Data of Lensfun, but Not Its Library | Accepted, amended by 038 and 042 |
| 022 | Sharpening and Noise Reduction in Every Layer | Accepted |
| 023 | Color Mixer and Color Grading | Accepted |
| 024 | Repairs of the Photo below All Layers | Accepted |
| 025 | Perspective as a Turn of the Camera | Accepted |
| 026 | Black and White, Vignette, and Grain as Adjustments | Accepted |
| 027 | Hybrid Metadata — the Catalog Wins, XMP at the Edges | Accepted |
| 028 | The JPEG of a RAW Photo Is a Companion File | Accepted |
| 029 | Look into Watched Folders Regularly | Accepted |
| 030 | Load libgphoto2 for Tethering, but not on Windows | Accepted |
| 031 | Plugins Are WebAssembly without Access to the Computer | Accepted |
| 032 | Camera Profiles before and Looks after All Edits | Accepted |
| 033 | Starting Values and Hot Pixels of RAW Photos | Accepted |
| 034 | sRGB While the System Converts Colors | Accepted, amended by 035 |
| 035 | Colors of Each Screen from the System | Accepted, amended by 037 |
| 036 | Explicit OS Trash Is the Only Post-Import File Move | Accepted; supersedes 015 only for that exception |
| 037 | High Dynamic Range with a Changed Copy of egui-wgpu | Accepted |
| 038 | Move Masks When the Lens Correction Changes | Accepted |
| 039 | Apply the Gain Map of a Photo after All Edits | Accepted |
| 040 | HEIC with the Decoder of the System, AVIF with Our Own | Accepted |
| 041 | Videos Are in the Library, but Other Programs Play Them | Accepted |
| 042 | Lens Correction from the Photo Itself | Accepted |

## Amending ADRs

To change an architectural decision:
1. Create a new ADR with a higher number
2. Mark the old ADR as "Superseded by ADR-XXX"
3. Update `docs/architecture.md` and relevant specs
4. Document the migration path in the new ADR

---

## ADR-043: Pens Are Read Next to the Window Library

**Status:** Accepted
**Date:** 2026-12

### Context
Desktops on Wayland send the pen of a drawing tablet only to programs that ask for tablets. `winit` 0.30
does not, so a pen moved the cursor in Lumenark, but could not click. KWin stopped to imitate a mouse,
and Mutter never did. On other systems, a pen works like a mouse, but without pressure.

### Decision
1. **An own crate reads pens:** `lumenark-pen`. It shares the connection of `winit` to the desktop,
   because positions are only sent to the connection of the window. It has an own queue and thread
2. **An `egui` plugin turns pens into a mouse** for each window. All tools and widgets work unchanged
3. **The lower button is the middle mouse button,** which moves the photo everywhere. The upper one is
   the right button, and the eraser removes from masks
4. **The thread ends before the window library closes the connection,** when `egui` announces the end

### Alternatives Considered
- **`winit` 0.31:** Supports pens on Wayland and Windows, but is a beta, and `eframe` needs 0.30
- **`octotablet`:** Has one release with older dependencies, and no mouse for the rest of the app
- **X11 through Xwayland:** Works with pens, but gives up HDR and sharp text at fractional scales

### Consequences
- `smithay-client-toolkit` must have the same version as in `winit`. Otherwise, title bars are mistaken
  for the second window
- When `eframe` uses `winit` 0.31, the module for Wayland can be removed

---

## ADR-044: Strokes Store What Pressure Did

**Status:** Accepted
**Date:** 2026-12

### Context
Pressing a pen harder shall change the size or the strength of the brush. Users can choose which, and how
hard they have to press. Photos have to look the same later, in exports, and on other computers.

### Decision
1. **Each point of a stroke can have a part of the size and of the strength,** from 0 to 1. This is
   the result after applying the settings, not the pressure
2. **Strokes without pressure have empty lists,** which are not saved. They are rendered as before
3. **Between points, both change evenly.** The points themselves are drawn as well, because a large
   round end can reach further than the closest part of the path

### Alternatives Considered
- **Storing the pressure and the settings:** Allows changing finished strokes, but every renderer and
  every copy of a mask would need the settings
- **Many short strokes:** Needs no new format, but the strengths of strokes do not blend evenly, and
  thousands of strokes are slow

### Consequences
- The edit graph has version 16. Older versions of the app cannot read it
- Changing the pressure settings does not change finished strokes

---

## ADR-045: Small Models Find People, and Are Part of the App

**Status:** Accepted
**Date:** 2026-12

### Context
The project owner asked for masks of eyes, heads, hair, and skin. The subject tool goes by color and cannot
tell them apart (ADR-020). Runtimes for models exist (`tract`), but the app had no model, and downloading
models is not ready for users.

### Decision
1. **Three models of MediaPipe:** one finds faces, one their eyes and mouth, and one tells hair, skin, and
   clothes apart. All have the Apache-2.0 license
2. **They are part of the app,** converted to ONNX, with 11.7 MB. Nothing is downloaded or configured, and photos
   never leave the computer. This is why there is no choice of a provider for it
3. **An own crate, `lumenark-people`,** has the models and turns their results into masks. It runs on the processor.
   One search takes one to three seconds, and its result is kept while the photo is open
4. **The models look several times:** at the whole photo, at each upper body, and at each head. Edges then follow
   the photo with the same filter as for subjects
5. **The mask is saved as a picture** with the parts and people that were chosen. It looks the same with later models

### Alternatives Considered
- **Face parsing networks:** Find more parts, but were trained with photos that only allow research, or have
  50 MB and more
- **Segment Anything:** Very exact, but large, slow without a graphics card, and does not know what hair is
- **Downloading on first use:** Keeps the app smaller, but fails offline, and needs consent and a server
- **ONNX Runtime:** Faster, but a large C++ library (see also ADR-010)

### Consequences
- The edit graph has version 17. Older versions of the app cannot read it
- The repository and each download grow by about 11 MB
- Single hairs are not exact, because the models see 256 × 256 pixels at a time. Users can improve a mask with
  the brush
- The app finds people, but never recognizes who they are

---

## ADR-046: Similar Photos Are Found by the Signs of Waves

**Status:** Accepted
**Date:** 2026-12

### Context
The library shall find photos that look the same in different files. BLAKE3 (`file_hash`) only finds identical
files. Several simple perceptual hashes exist, and their usual limits are rules of thumb.

### Decision
1. **A hash with 255 bits:** the signs of 16 × 16 waves of the brightness (a variant of pHash). It was the best of
   nine candidates in an [evaluation](../openspec/changes/archive/2026-12-26-similar-photos/evaluation.md) with 4,100 public photos
2. **Up to 72 different bits are similar,** and up to 40 for turned or mirrored photos. The hashes of all orientations
   follow from the stored one
3. **It only suggests.** Identical files are still recognized by BLAKE3, and only users decide to skip, replace, or
   delete similar photos
4. **It has a version.** Hashes of other versions are never compared, but calculated again
5. **Our own code.** The calculation is short, and exact integers give the same hash on all computers

### Alternatives Considered
- **aHash and dHash:** Even simpler, but dHash finds fewer JPEG files of RAW photos, and aHash is useless for large
  libraries
- **pHash with 64 bits:** Finds clearly fewer slightly cropped photos and JPEG files of RAW photos
- **A crate for image hashes:** One more dependency for about 40 lines of code, and an update could change the hashes
  in catalogs
- **Neural networks:** Also find crops and other views of a subject, but need a model and much more time

### Consequences
- Strong crops are not found
- Photos of a burst are as similar as copies, so the application must not call similar photos duplicates
- Photos that show nearly nothing have no hash

---

## ADR-047: Versioned Foreign Develop Mappings Are Explicit and Catalog-Safe

**Status:** Accepted
**Date:** 2026-12
**Amends:** ADR-027 (only its rule that foreign develop settings are never applied)

### Context
Users moving from Lightroom or Camera Raw need their basic global develop settings, but ADR-027
correctly prohibited silently replacing catalog work or destroying foreign XMP. A blanket
“never apply” rule leaves those users without a migration path, while a blanket importer could
misinterpret process versions, local corrections, or unknown future properties.

### Decision
1. **A versioned subset:** mapping version 1 supports only the documented Process-2012 global
   exposure, tone, white-balance, color, sharpening, and noise-reduction fields in
   `openspec/changes/third-party-develop-import/design.md`. Unknown process versions fail closed.
2. **Catalog wins:** native `lumenark:` graphs and existing catalog edits are never overwritten
   implicitly. Initial import maps foreign fields only when no native graph exists; duplicate
   imports leave catalog entries unchanged.
3. **Explicit confirmed re-import:** a preview lists mapped before/after values and every
   unsupported or invalid property. Confirmation is bound to the sidecar content hash and current
   catalog graph and standard/custom metadata; stale previews are rejected before writes. Confirmed
   mappings merge only their corresponding global controls and enter the existing history.
4. **Honest reports:** source, mapping version, process/application versions, and assumptions are
   reported. Invalid, duplicate, out-of-range, and unsupported fields are skipped per field and
   remain in the source XMP. Parameter mapping does not claim pixel-identical rendering.
5. **Preservation:** mapping never writes Adobe properties. Original images and source sidecars
   remain unchanged during import, and later Lumenark writes preserve unsupported properties,
   structured foreign XML, and unknown namespaces. Virtual-copy sidecar rules are unchanged.

### Rationale
- **Useful migration without silent loss:** common adjustments survive, while catalog work and
  unsupported foreign data remain protected.
- **Explicit semantics:** process versions and field-level reports make the limits visible instead
  of presenting an approximate conversion as full compatibility.
- **Small increments:** geometry, local masks, curves, additional color mappings, named WB presets,
  and darktable history have different semantics and require separate review.

### Alternatives Considered
- **Apply every recognizable `crs:` property:** Rejected — unknown process versions and approximate
  scales could silently change the meaning of a photo.
- **Replace the whole graph on re-import:** Rejected — unrelated layers and catalog work would be
  lost; only confirmed corresponding global fields may change.
- **Timestamp-based automatic merging:** Rejected — reaffirms ADR-027's predictable catalog-wins
  rule.
- **Write mapped values back to `crs:`/`lr:`:** Rejected — Lumenark does not claim Adobe
  compatibility and must not destroy foreign data.

### Consequences
- ADR-027's catalog, sidecar, and virtual-copy rules remain in force; only its foreign-develop
  prohibition is amended.
- The first mapping is intentionally incomplete and reports unsupported fields per property.
- Real Lightroom/Camera Raw fixtures and cross-platform hand testing remain required before broad
  compatibility claims. Geometry, local adjustments, additional color/curve mappings, and
  darktable require later ADRs or amendments and separate OpenSpec increments.

---
