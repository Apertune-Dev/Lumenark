# Status and Roadmap

**This is the only file that records project status.** Other documents link here
instead of repeating it. Update it when a milestone starts or finishes.

## Current status

Milestone 1 is complete: the desktop app can open a JPEG or PNG, adjust its
exposure, save the edit to the catalog, and export the result. Processing runs on
the CPU, and `wgpu` displays the result. The next step is to propose M2.

## Milestones

| Milestone | Scope | Status |
|---|---|---|
| M1: Minimal Viable Pipeline | Open → edit → export, end to end | ✅ Done ([change](../openspec/changes/archive/2026-12-22-milestone-1-minimal-pipeline/)) |
| Foundation cleanup | Bug fixes, `apertune-services`, enforced lints | ✅ Done ([change](../openspec/changes/archive/2026-12-22-stabilize-foundation/)) |
| Alignment with v2 designs | `wgpu` display, linear exposure, layer format, virtual copies in the catalog | ✅ Done ([change](../openspec/changes/archive/2026-12-22-align-with-v2-designs/)) |
| M2: GPU Compute Pipeline | Move processing to `wgpu`, render layer by layer | Next, not yet proposed |
| M3 | Not defined yet | — |
| M4: Full layer stack | Multiple layers per image | Planned |

Everything else in [`openspec/specs/`](../openspec/specs/) is required for v1.0
but not yet assigned to a milestone. See the v1.0 criteria in
[`vision.md`](vision.md).

## Known gaps

| Gap | Resolve in |
|---|---|
| Masks and blend modes can be saved but not rendered (reported as an error) | M2 |
| Slider updates miss the speed target on large photos: exposure alone takes about 85 ms at 50 MP | M2 |
| Brush and AI masks have no storage format | Before the Layers screen |
| Virtual copies exist in the catalog but not in the UI | With the Library screen |
| Panels are fixed, not dockable (`egui_dock` is not used yet) | Unassigned |
| Only the dark theme exists, with no settings, and the design fonts are not bundled | Unassigned |
| macOS has no `.app` bundle, so Finder shows no app icon. Only the Fedora RPM installs a Linux menu entry | Unassigned |
| Decoding, rendering and export block the UI thread (ADR-006 is not applied yet) | Unassigned |
| `file_hash` is a placeholder, not a content hash | With duplicate detection |
| Export asks the OS dialog about overwriting, with no rename or skip choice | Unassigned |
| Export protection does not detect hard links, or originals imported through a different symlink | Unassigned |
