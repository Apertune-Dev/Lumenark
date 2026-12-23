# Proposal: Text Watermark on Export

## Summary

Implement the text-watermark portion of the existing "Watermarking"
requirement in `openspec/specs/export/spec.md`. A text watermark (e.g.
"© 2025 Name") is rendered onto the exported image at a configurable
position, scale, and opacity. The original file and the catalog edit are
never modified.

## Motivation

Watermarking is specified but not implemented. Project settings (Phases 1–3)
already store a per-project watermark string; this change makes it real.
Photographers delivering client proofs or social media exports expect
watermarking as a standard feature.

## Scope (this change)

- Text watermarks only (image watermarks deferred)
- One bundled font: Roboto Regular (Apache-2.0), embedded via `include_bytes!`
  for identical rendering on every platform and in CI
- Position: 9-grid (corners, edge midpoints, center)
- Scale: relative to image width; opacity: 0–100%; color: white or black
- Applied on export (single and mass) when the selected library place is
  inside a project that has a watermark configured
- Stored as JSON in the existing `project_settings.watermark` column
  (no new migration)

## Out of scope (deferred)

- Image watermarks (logo overlay)
- Custom offset beyond the 9-grid
- Font selection (system fonts via fontdb)
- A global (non-project) watermark in application settings
- Watermark preview in the Develop canvas
