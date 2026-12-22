# Tasks: Milestone 2 — GPU Compute Pipeline

Each phase ends with passing checks and leaves the app usable.

## Phase 1: Plan and CPU reference

- [x] Write ADR-013 (blend mode values)
- [x] Build render plans from edit graphs, rejecting unsupported edits
- [x] CPU: operations, opacity, groups and all blend modes, with reference values
- [x] CPU: four mask shapes, combining, inversion, feather and density
- [x] CPU: render a region at a given output size, on several threads

## Phase 2: GPU renderer

- [ ] Add `wgpu`, `bytemuck` and `pollster` to `apertune-image` and `dependencies.md`
- [ ] Create a context from an existing device or a new one
- [ ] Upload photos with mipmaps, split when above the size limit
- [ ] Shaders for exposure, blend modes and masks
- [ ] Run plans with pooled textures
- [ ] Tests comparing GPU with CPU
- [ ] CI: software Vulkan driver, `APERTUNE_REQUIRE_GPU=1`

## Phase 3: Preview

- [ ] Request the adapter's texture size limit
- [ ] Render the visible region and show the texture without readback
- [ ] Render again on zoom, pan and window resize
- [ ] Remove the display downscaling from `canvas.rs`
- [ ] Measure slider latency on the integrated GPU and record it here

## Phase 4: Export and fallback

- [ ] Tiled export, with a test against an untiled render
- [ ] CPU fallback for software adapters, render errors and exports
- [ ] Save edits and inform the user when the device is lost
- [ ] Reload shaders from disk in debug builds

## Phase 5: Histogram

- [ ] Compute RGB and luminosity histograms on the GPU and CPU
- [ ] Read results back without blocking the UI
- [ ] Draw the histogram with clipping percentages, as in `mockups/v2/`

## Finish

- [ ] Check the app by hand on Linux, and on Windows and macOS if available
- [ ] Update `docs/architecture.md` and `docs/roadmap.md`
- [ ] Merge delta specs and archive this change
