# Stabilize the Foundation Before M2

## Why

A review after Milestone 1 found four bugs, documentation that contradicted the
code, and application logic living in the UI crate where the planned CLI and MCP
frontends cannot reuse it. M2 builds directly on these patterns.

## What

- Fix: export could overwrite an original (already forbidden by the `export` spec)
- Fix: a failed edit-graph load left the previous image's edits active
- Fix: catalog schema upgrades never recorded the new version
- Fix: every slider change reset canvas zoom and pan
- Add `apertune-services`, a UI-free application layer (ADR-011)
- Remove duplicated row parsing and image format lists
- Enforce coding rules through workspace lints

## Out of Scope

- GPU pipeline and per-layer rendering (M2)
- Async I/O and the background job queue
