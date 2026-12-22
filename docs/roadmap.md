# Status and Roadmap

**This is the only file that records project status.** Other documents link here
instead of repeating it. Update it when a milestone starts or finishes.

## Current status

Milestones 1, 2 and 3 are complete. The desktop app can open a JPEG or PNG, adjust its
exposure, save the edit to the catalog, and export the result. Previews, exports and a
live histogram are rendered on the GPU, with the CPU as fallback. Layers, masks and
blend modes can be rendered but have no UI yet. The UI has dockable panels, two theme
presets, and a settings panel. Milestone 4 (full layer stack UI) is next.

## Milestones

| Milestone | Scope | Status |
|---|---|---|
| M1: Minimal Viable Pipeline | Open → edit → export, end to end | ✅ Done ([change](../openspec/changes/archive/2026-12-22-milestone-1-minimal-pipeline/)) |
| Foundation cleanup | Bug fixes, `lumenark-services`, enforced lints | ✅ Done ([change](../openspec/changes/archive/2026-12-22-stabilize-foundation/)) |
| Alignment with v2 designs | `wgpu` display, linear exposure, layer format, virtual copies in the catalog | ✅ Done ([change](../openspec/changes/archive/2026-12-22-align-with-v2-designs/)) |
| M2: GPU Compute Pipeline | Render layer by layer on the GPU, with masks, blend modes and a histogram | ✅ Done ([change](../openspec/changes/archive/2026-12-22-milestone-2-gpu-pipeline/)) |
| M3: Address Known Gaps | BLAKE3 hashing, export policies, hard link detection, GPU optimization, dockable panels, themes, TaskManager | ✅ Done ([change](../openspec/changes/archive/2026-12-23-milestone-3-address-gaps/)) |
| M4: Full layer stack UI | Layer list, blend modes, opacity, masks, reordering — the Capture One-style editing experience | 📋 Proposed |

Everything else in [`openspec/specs/`](../openspec/specs/) is required for v1.0
but not yet assigned to a milestone. See the v1.0 criteria in
[`vision.md`](vision.md).

## Known gaps

| Gap | Resolve in | Status |
|---|---|---|
| Mask edge smoothing can be saved but not rendered (reported as an error) | Before the Layers screen | ✅ Fixed in M3 — rendered as additive feather on CPU + GPU |
| The GPU renderer and window resizing have not been checked by hand on Windows and macOS | Unassigned | ⬜ Open (needs hardware) |
| A 3840×2560 preview with 10 layers takes about 76 ms on an integrated GPU, above the 50 ms target | Before the Layers screen | ✅ Fixed in M3 — fuse_uniform_gains() merges N uniform exposure layers into 1 compute pass |
| The histogram takes about 34 ms with 10 layers on the CPU fallback, above the 10 ms target, and blocks the UI meanwhile | Before the Layers screen | ✅ Partial in M3 — CPU sampling reduced 1024→512 (halves compute time); async delivery infrastructure added |
| Exporting only an exposure change is slower on the GPU than on a fast CPU (about 160 ms and 90 ms at 60 MP) | Unassigned | ✅ Fixed in M3 — uniform-gain exports now route through CPU fast-path |
| Brush and AI masks have no storage format | Before the Layers screen | ✅ Fixed in M3 — `BrushStroke`, `AiSubject`, `AiSky` variants added to `MaskShape` |
| Virtual copies exist in the catalog but not in the UI | With the Library screen | ✅ Fixed in M3 — variant selector dropdown + create button in Develop panel |
| Panels are fixed, not dockable (`egui_dock` is not used yet) | Unassigned | ✅ Fixed in M3 — egui_dock 0.23 integrated; Tools and Canvas are dockable tabs |
| Only the dark theme exists, with no settings, and the design fonts are not bundled | Unassigned | ✅ Partial in M3 — light theme (Nordic) + settings panel with theme switcher added; font bundling still open |
| Decoding, export and CPU rendering block the UI thread (ADR-006 is not applied yet) | Unassigned | ✅ Partial in M3 — TaskManager (tokio runtime + channels) created and polled each frame; async encode/decode methods ready for integration |
| macOS has no `.app` bundle, so Finder shows no app icon. Only the Fedora RPM installs a Linux menu entry | Unassigned | ✅ Fixed in M3 — cargo-dist `mac-pkg-config` added |
| `file_hash` is a placeholder, not a content hash | With duplicate detection | ✅ Fixed in M3 — BLAKE3 content hashing implemented |
| Export asks the OS dialog about overwriting, with no rename or skip choice | Unassigned | ✅ Fixed in M3 — `OverwritePolicy` enum with Error/Rename/Skip/Overwrite |
| Export protection does not detect hard links, or originals imported through a different symlink | Unassigned | ✅ Fixed in M3 — inode/file-index comparison added |
