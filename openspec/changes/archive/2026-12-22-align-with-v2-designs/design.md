# Design: Align with the v2 Designs

## Edit graph format 2

The designs show a permanent "Background" holding whole-image adjustments, with
layers and groups above it. The graph therefore has `base` plus a layer tree.

Version 1 graphs are upgraded when read: their combined exposure becomes the base
exposure. They are written back as version 2 on the next save. The number in an
old edit is kept, but it now looks different because exposure is measured in light.

The renderer returns an error for masks and blend modes until M2 supports them,
so an edit is never silently ignored.

## Virtual copies

Every copy is a row in `images` with its own ID, edits, and later its own rating.
`(path, variant)` is unique, and variant 0 is the first entry of a file.

## Oversized images

`egui` limits textures to 8192 pixels per side with `wgpu`. Larger images are
scaled down for display only. Export uses the full resolution.
