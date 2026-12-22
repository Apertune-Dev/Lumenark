# Tasks: Milestone 2 — GPU Compute Pipeline

Each phase ends with passing checks and leaves the app usable.

## Phase 1: Plan and CPU reference

- [x] Write ADR-013 (blend mode values)
- [x] Build render plans from edit graphs, rejecting unsupported edits
- [x] CPU: operations, opacity, groups and all blend modes, with reference values
- [x] CPU: four mask shapes, combining, inversion, feather and density
- [x] CPU: render a region at a given output size, on several threads

## Phase 2: GPU renderer

- [x] Add `wgpu`, `bytemuck` and `pollster` to `apertune-image` and `dependencies.md`
- [x] Create a context from an existing device or a new one
- [x] Upload photos with mipmaps, split when above the size limit
- [x] Shaders for exposure, blend modes and masks
- [x] Run plans with pooled textures
- [x] Tests comparing GPU with CPU
- [x] CI: software Vulkan driver, `APERTUNE_REQUIRE_GPU=1`

## Phase 3: Preview

- [x] Request the adapter's texture size limit
- [x] Render the visible region and show the texture without readback
- [x] Render again on zoom, pan and window resize
- [x] Remove the display downscaling from `canvas.rs`
- [x] Measure slider latency on the integrated GPU and record it here

Measured on 2026-12-22 with a 60 MP photo, release build. "Integrated" is the AMD GPU of
a Ryzen 7 9850X3D, rendering without a window because the desktop runs on the other GPU.
The other rows are from slider change to finished frame in the app, without vsync.

| Renderer | Preview size | Exposure | Exposure and 10 layers |
|---|---|---|---|
| Integrated | 1307×871 | 2.6 ms | 9.5 ms |
| Integrated | 2560×1707 | 8.3 ms | 33 ms |
| Integrated | 3840×2560 | 18 ms | 76 ms |
| RTX 5070, in the app | 1307×871 | 0.3 ms | not measured |
| CPU fallback, in the app | 1307×871 | 8.7 ms | not measured |

## Phase 4: Export and fallback

- [x] Tiled export, with a test against an untiled render
- [x] CPU fallback for software adapters, render errors and exports
- [x] Save edits and inform the user when the device is lost
- [x] Reload shaders from disk in debug builds

## Phase 5: Histogram

- [x] Compute RGB and luminosity histograms on the GPU and CPU
- [x] Read results back without blocking the UI
- [x] Draw the histogram with clipping percentages, as in `mockups/v2/`

Measured on 2026-12-22 with a 60 MP photo, release build, from start to result. The
requirement is less than 10 ms.

| Renderer | Exposure | Exposure and 10 layers |
|---|---|---|
| RTX 5070 | 0.7 ms | 0.9 ms |
| Integrated AMD GPU | 5.1 ms | 9.2 ms |
| CPU fallback | 6.5 ms | 34 ms |

## Finish

- [x] Check the app by hand on Linux. Windows and macOS were not available
- [x] Fix lag when resizing the window on Linux and when zooming, found by hand
- [x] Update `docs/architecture.md` and `docs/roadmap.md`
- [x] Merge delta specs and archive this change
