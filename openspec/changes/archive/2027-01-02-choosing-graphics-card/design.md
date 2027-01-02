# Design: Choosing the Graphics Card

## Review decisions that shape this design

The proposal was reviewed with the user, who settled the scope against the
original whole-desktop draft:

- **Compute only.** The saved choice governs the image-processing device. The
  window always keeps eframe's automatic adapter selection.
- **Headless MCP renderer and ONNX AI runtime stay excluded.** Both keep
  their current device selection.
- **The choice is local to the computer** and excluded from settings profiles
  and `.lumprofile` files.
- **Identical adapters fall back** to automatic selection with a notice
  instead of guessing.
- **The CPU-readback cost is accepted** for displayed previews when the chosen
  card differs from the window's card.

## The current startup and rendering path

- `Startup::load` in `crates/lumenark-app/src/app.rs:136` reads the settings
  before `eframe::run_native` (`main.rs:95`), and `main` moves `startup` into
  `LumenarkApp::new`, so the saved card is available wherever the renderer is
  created without a second settings load.
- `graphics_setup()` in `crates/lumenark-app/src/main.rs:49` configures
  eframe's window device. Its default power preference is
  `wgpu::PowerPreference::from_env()` falling back to `HighPerformance`
  (`vendor/egui-wgpu/src/setup.rs:255`). The window's adapter selection stays
  exactly as it is today; this change never touches it.
- `create_renderer()` in `crates/lumenark-app/src/app.rs:2697` builds the
  image `Renderer` from the window's device and queue
  (`Renderer::for_window`, `crates/lumenark-image/src/renderer.rs:205`). This
  is the selection point for the compute device.
- `RenderState.available_adapters` (`vendor/egui-wgpu/src/lib.rs:120`) holds
  the adapters enumerated with the window instance's backend configuration.
  Settings can use this inventory instead of creating an unrelated instance
  whose choices might differ.
- `GpuRenderer::headless()` (`crates/lumenark-image/src/gpu/mod.rs:93`)
  already creates an independent device synchronously (`pollster::block_on`)
  and is the pattern for an adapter-picking constructor. The MCP server proves
  that `Renderer::gpu(GpuRenderer)` runs on a device of its own
  (`crates/lumenark-mcp/src/render.rs:190`).

## Two rendering modes

The choice produces one of two modes at startup:

**Shared mode** — **Automatic**, or a manual choice whose adapter is the same
physical adapter as the window's. The renderer keeps sharing the window device
(`Renderer::for_window`), and previews are displayed as `Preview::Texture`
without any copy, exactly as today. This is the default and the only mode on
single-GPU computers.

**Split mode** — a manual choice on a different adapter. The app creates a
second, independent `wgpu` device on the chosen adapter and builds the
renderer with `Renderer::gpu`. `wgpu` cannot copy textures between devices,
so everything the user sees crosses through the CPU:

- Displayed previews (main canvas, before/compare, loupe, second window, face
  views, camera JPEG) render on the compute device, read back with the
  existing `copy_to_buffer`/`read_back` utilities
  (`crates/lumenark-image/src/gpu/mod.rs:548,576`), and are uploaded to the
  window device through the `Preview::Image`/`Preview::Bright` paths that
  `PreviewTexture` already implements
  (`crates/lumenark-app/src/develop/preview.rs:322,382`). `render_preview`
  (`crates/lumenark-image/src/renderer.rs:337`) returns a texture only in
  shared mode; in split mode it returns the readback image, so no display code
  in `lumenark-app` changes. A readback waits for the compute GPU, so split
  mode must not render on the UI thread even for simple graphs: `Renderer::
  reads_back_previews()` marks such renderers, and `RenderJob::is_slow`
  (`crates/lumenark-services/src/render_job.rs:40`) sends their previews and
  histogram starts to background threads like CPU renders, with the existing
  draft preview keeping drags responsive. (The first draft of this design
  wrongly assumed all preview renders already ran on background threads; the
  independent review caught it.)
- Exports, histograms, thumbnails, layer thumbnails, and print previews
  already read back to the CPU today; split mode changes only which GPU does
  the work.

The readback costs a full GPU→CPU→GPU round trip per displayed frame, so
interactive preview frame rates on a different-card choice may fall below the
performance targets, which continue to apply to shared mode. The user accepted
this cost in review.

Changing the choice never replaces the device of a running session; a new
choice applies at the next start, and Settings says so.

## Adapter inventory and labels

The General page of Settings lists hardware adapters from
`RenderState::available_adapters`, not software adapters whose `device_type`
is `Cpu`. Each entry shows:

- the adapter name supplied by the driver;
- the backend (`Vulkan`, `Metal`, `Dx12`, or `Gl`), because the same physical
  card can appear once per backend;
- the device type, such as discrete or integrated, and the PCI bus ID when
  available, to distinguish equal or similar names.

The backend is technical information, not a second setting. Selecting an entry
selects that exact card/backend pair for image processing. Unlike the
rejected whole-desktop draft, no window-surface compatibility is required:
the compute device never drives a surface.

## Stable saved identity

A display name alone is not a safe persisted identity: two cards can have the
same name, and a driver update can change the name. The settings value stores
the display name for the UI together with the identity exposed by
`wgpu::AdapterInfo` (wgpu 30.0.2):

- backend, vendor ID, and device ID;
- PCI bus ID (`device_pci_bus_id`) when the backend supplies one — in
  practice only Vulkan fills it, so on Metal, Dx12, and GL the identity rests
  on backend, vendor, device, and name;
- the adapter name as an additional discriminator when no PCI bus ID exists.

Driver name and driver info are deliberately not part of the identity.
Matching requires exactly one adapter. Zero matches means that the card is
unavailable; more than one means that `wgpu` did not expose enough information
to distinguish identical cards. Both cases fall back rather than guessing.
This is a known limit for identical adapters on platforms without a unique bus
or device identifier. Without a PCI bus ID, a driver update that changes the
adapter name also causes a safe fallback rather than a risky match.

Missing settings mean **Automatic**. A damaged graphics-card section also
means **Automatic** without discarding unrelated settings.

## Selection at startup

`create_renderer()` becomes the selection point, because only there are both
the saved choice (from `Startup`) and the window's adapter
(`cc.wgpu_render_state`) known:

1. **Automatic**: keep the existing `Renderer::for_window` path unchanged.
2. **Manual choice**: enumerate the adapters on a new instance with
   `pollster::block_on`, as `GpuRenderer::headless()` does, and match the
   saved identity.
   - Exactly one match, same identity as the window's adapter: shared mode,
     `Renderer::for_window` as today.
   - Exactly one match, different adapter: split mode. A new
     `GpuRenderer` constructor takes the matched adapter and creates the
     device with the existing Lumenark descriptor and limits
     (`from_adapter`, `gpu/mod.rs:103`), plus the device-lost callback that
     `Renderer::for_window` wires to `ctx.request_repaint()` today. If the
     device cannot be created on the matched adapter (an enumerated adapter
     is not necessarily usable for compute), the app falls back like below.
   - No unique match: shared mode (the automatic behavior of today), record
     that the fallback occurred, and keep the saved choice unchanged.

The app reads the selection outcome after window creation and reports a
fallback once through the existing status-message path, with a text that
covers every cause (missing, ambiguous, device creation failed). Startup never
fails because of a saved card. If the card returns, the next restart tries it
again.

## Settings scope and restoration

The choice belongs to the computer. New settings profiles exclude it, and the
profile apply/check paths remove legacy or hand-edited copies from the
settings map before deserializing that map into `Settings`, as they already do
for the local language preference (`LANGUAGE_KEY` in
`crates/lumenark-app/src/settings/profiles.rs:18`). Undo of a profile switch
preserves the current card choice. Profile import and export therefore cannot
move a hardware choice to another computer.

Changing profiles or restoring settings never replaces the device of the
running session in any case. Backup restoration otherwise keeps its existing
settings behavior; a restored but unusable card choice is handled by the same
startup fallback.

## Exclusions

- The headless MCP renderer (`crates/lumenark-mcp/src/render.rs:190`) keeps
  its own high-performance automatic device; the saved choice is not read
  there.
- The ONNX AI runtime keeps its own device selection
  (`crates/lumenark-services/src/ai/onnx/runtime.rs`).

## Documentation

`docs/architecture.md` ("How `lumenark-image` renders") states that the
desktop app passes in the device that draws its window so previews are shown
without copying; it gains the split mode and its readback. The rationales of
ADR-003 and ADR-004 name zero-copy textures as a benefit of the shared stack,
so a new ADR (072) records the two-mode device architecture and when each mode
applies, instead of silently deviating from those rationales.

## Localization and tests

New user text goes into `en.ftl` and `de.ftl` and the typed message registry,
following `docs/translating.md`. Adapter names, backend names, and PCI IDs are
values supplied by the system, not translated fragments.

Unit tests factor identity matching and mode decisions away from real
hardware: old and damaged settings, persistence, equal names on different
backends, driver-information changes, missing PCI IDs, duplicate identities,
missing cards, and the shared-versus-split decision. Profile tests prove that
new and legacy profiles cannot change the choice.

A try-app pass needs a real multi-GPU system: choose each card, restart, and
verify the active compute adapter in Settings and in the graphics log while
rendering a photo, including that a different-card choice still displays
previews correctly through the readback. Also check that a pending choice does
not switch the running session, and disconnect an external card if available
to prove automatic fallback. If that hardware is unavailable, the pull request
must say that multi-GPU behavior was not tried and add the manual check to
`docs/release-checklist.md`.
