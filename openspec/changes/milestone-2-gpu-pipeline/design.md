# Design: Milestone 2 — GPU Compute Pipeline

## Measurements behind this design

Taken on the development machine (RTX 5070) with a throwaway test. One pass
multiplies every pixel, reading and writing half-float textures.

| | 2560×1706 | 8192×6144 (50 MP) |
|---|---|---|
| Upload from CPU | 36 ms | 105 ms |
| 1 pass | 0.09 ms | 0.6 ms |
| 10 passes | 0.6 ms | 5 ms |

**Transfers are the bottleneck, not computation.** The design therefore uploads each
photo once. The RTX 5070 is far above the "mid-range" of the spec, and upload times
come from an unoptimized build, so only the proportions should be relied on.

The machine also has an AMD integrated GPU and a software adapter (llvmpipe). All
three support compute.

## 1. Structure

```
apertune-services   ImageSession: renders previews and exports
       │
apertune-image
   ├── plan.rs      EditGraph → list of steps. Rejects unsupported edits
   ├── cpu/         runs a plan on the CPU (fallback and test reference)
   └── gpu/         runs a plan with wgpu
        ├── context.rs    device, queue, pipeline cache
        ├── source.rs     uploaded photo with mipmaps
        ├── render.rs     region + output size → texture
        └── shaders/*.wgsl
```

`apertune-image` gets `wgpu` but never `egui`. The desktop app passes in the device
that `eframe` created, so textures can be shared. Tests, and later the CLI, create
their own.

## 2. Render plan

`plan.rs` flattens the graph into steps: apply a layer, open a group, close a group.
Disabled layers and layers with zero opacity are dropped. Both renderers run the same
plan, so order and grouping rules exist once. Unsupported edits are rejected here,
before anything is drawn.

A layer is evaluated as:

```
adjusted = operation(below)
blended  = blend(below, adjusted, mode)
result   = mix(below, blended, opacity × mask)
```

A group works the same way, with `adjusted` being the result of its children applied
to `below`.

## 3. Textures

| Texture | Format | Lifetime |
|---|---|---|
| Source photo | `rgba8unorm`, sRGB-encoded, with mipmaps | While the photo is open |
| Working | `rgba16float`, linear light | Pooled |
| Preview | `rgba16float`, linear light | Until the next render |

Shaders convert the photo to linear light themselves (ADR-012). Tests showed that the
built-in conversion of sRGB textures is less exact and differs between drivers. `egui`
expects linear values, so it can show the preview directly.

Mipmaps are 8-bit, so a rounding tie can fall differently on the GPU and the CPU. An
edit can amplify that difference to 2/255 in reduced previews. Exports read the full
photo and are not affected.

**Preview:** render only the visible part of the photo, at the number of pixels it
covers on screen. Cost depends on window size, not photo size. Zooming and panning
therefore render again, which the measurements show is cheap.

**Size limit:** `eframe` requests at most 8192 px per side. The app will request the
adapter's own limit, which was 16384 or more on all three adapters here. Photos
beyond the limit are split into several source tiles.

## 4. Blend modes (new ADR-013)

ADR-012 covers Normal and leaves the rest open. Proposal: all other modes work on
sRGB-encoded values clamped to 0–1, using the formulas of the W3C Compositing
specification. Lighter Color and Darker Color, which it does not define, choose the
pixel with the higher or lower luminosity.

- **Why:** Overlay, Soft Light and Hard Light pivot at 50% grey. In linear light that
  pivot lands on a much brighter tone, and presets would not look as users expect
- **Cost:** values above white are clipped by these modes, but not by Normal

## 5. Masks

Masks are calculated per pixel from position or color, without a mask texture.

- Positions are fractions of the full photo, so previews and exports agree
- Shapes combine in order: add = max, subtract = a × (1 − b), intersect = a × b.
  A mask starts empty, so a first shape that is not Add selects nothing
- Range masks read the unedited photo, so they do not shift while a user edits
- Feather widens the soft edge of each shape. Density scales the final mask
- Non-zero edge smoothing is rejected as unsupported

A mask without shapes selects nothing, or everything if inverted.

## 6. Export

Render tiles of up to 2048×2048 px at full resolution, read each back and assemble the
image for the existing encoder. Operations in M2 look only at their own pixel, so
tiles need no overlap. The first filter that reads neighboring pixels must add a margin.
Photos without edits are copied, not rendered, so that every pixel stays the same.

`export_image` and its protection of originals do not change.

## Histogram

Counts a grid of about 1000 pixels along the longer side of the whole photo, whatever
part is visible. The pixels are not averaged, because that would hide small clipped
areas. The percentages are therefore estimates.

A pixel counts as clipped if any channel is 0 or 255 in the 8-bit result. This includes
strong colors such as pure red, whose other channels are 0.

The app asks for the result in each frame and never waits for the GPU. Only one
histogram runs at a time, so a fast drag skips steps.

## 7. Fallback and errors

| Situation | Behavior |
|---|---|
| Only a software adapter is found | Use the CPU renderer and tell the user once |
| Shader or memory error while rendering | Render that frame on the CPU and tell the user |
| Export fails on the GPU | Restart the whole export on the CPU |
| GPU device is lost | Save edits, show a system dialog, exit |

The current spec says a lost device must fall back to the CPU. `eframe` draws the
window with the same device, so the interface is lost as well. Edits are saved each
time a slider is released, and the app saves pending edits when it detects the loss.
`egui` can panic when it draws with a lost device, so the message is a system dialog
and the app then exits. If the panic comes first, pending edits are saved while the app
shuts down, but there is no dialog.

The CPU renderer uses several threads and loops the compiler can vectorize, not
hand-written SIMD. It renders previews at screen size too, which matters more.

## 8. Shaders and tests

Shaders are compiled into the app. In debug builds they are read from disk again when
changed, which covers the hot-reload requirement without a new dependency. A shader
with errors keeps the previous version running and logs the problem.

- **Reference values:** known results such as white at −1 EV = 188, on both renderers
- **Comparison:** every blend mode, mask shape, combination and nesting, GPU against CPU
- **Tiles and regions:** a render in pieces must equal a render in one piece
- **CI:** Mesa's software Vulkan driver on Linux. With `APERTUNE_REQUIRE_GPU=1` a
  missing adapter fails the test. Windows and macOS runners are tried too, but become
  required only if they prove reliable

## Dependencies

| Crate | Use | Note |
|---|---|---|
| `wgpu` 24 | Now also in `apertune-image` | Version must match `eframe` |
| `bytemuck` | Pass settings to shaders | Already in the build through `wgpu` |
| `pollster` | Create a device outside the app | Already in the build through `eframe` |

`bytemuck` and `pollster` are not in `docs/dependencies.md` yet and must be added.

## Alternatives considered

- **Process the full photo on every change:** simpler, and fast enough on this GPU, but
  needs about 390 MB per working texture at 50 MP
- **Combine all layers into one generated shader:** faster, but harder to debug and
  recompiles on each stack change. Not needed at these speeds
- **Storage buffers instead of textures:** no mipmaps, and
  default size limits are below a 50 MP photo
