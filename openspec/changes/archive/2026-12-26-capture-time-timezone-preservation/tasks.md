# Tasks: Capture-Time and Time-Zone Preservation

- [x] Add the versioned capture-time details domain model with serde compatibility and offset parsing/formatting tests.
- [x] Append catalog migration 16 and persist details through image inserts, reads, variants, file refreshes, and metadata replacement.
- [x] Preserve EXIF/XMP local values, offsets, zone names, provenance, and original raw values during import.
- [x] Round-trip effective and original capture-time details through Lumenark XMP sidecars.
- [x] Write effective local time and known offsets to exports without inventing unknown zones; keep copied originals byte-identical.
- [x] Extend capture-time editing, numeric-offset editing, reset, virtual-copy behavior, and undo/redo.
- [x] Show offset, zone, provenance/estimated state, and reset availability in Library and Develop UI.
- [x] Add legacy-catalog, matching-hash refresh, malformed-data, and original-file preservation tests.
- [x] Guard refresh and replacement by file identity, cover every variant, and preserve estimated values through sidecars and exports after independent review.
- [x] Update roadmap/dependencies documentation only as required by the verified change.
- [x] Run focused tests, formatting, workspace Clippy/tests, NOTICE and packaging checks, strict OpenSpec validation, and review the final diff.
- [ ] Check by hand on Windows and macOS, and with photos from real cameras and sidecars.

## Archived

The open checks by hand are in [`docs/release-checklist.md`](../../../../docs/release-checklist.md).
