# Align the App and Specs with the v2 Designs

## Why

A review against `mockups/v2/` found places where the app broke a spec, where the
data formats could not represent the designs, and where designs and specs disagreed.

## What

- Render with `wgpu` instead of OpenGL (ADR-004)
- Measure exposure in linear light (ADR-012), with a range of -4 to +4 EV
- Edit graph format 2: permanent base, groups, blend modes, masks, color tags
- Catalog schema 2: virtual copies
- Save edits when the user releases the slider, not on every step
- Module switcher with Develop and Export, dark theme by default, real zoom scale
- Resolve the disagreements between designs and specs (see `specs/`)

## Out of Scope

- GPU compute, rendering masks and blend modes (M2)
- Library, Layers, Focus and Settings screens
- Storage format for brush and AI masks
