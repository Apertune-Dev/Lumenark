# Tasks: Hybrid Metadata Model

This change is **specification only**. The ADR (027) and delta specs are the
deliverable. The tasks below are the implementation breakdown to be executed
as follow-up change(s) after this spec is approved.

## Specification (this change)

- [x] Proposal: hybrid model, three XMP touchpoints, database-wins rule
- [x] Design: system of record, touchpoints, conflict rule, metadata mapping,
  virtual-copy handling, crate placement
- [x] Delta spec `library`: MODIFIED "XMP Sidecar Support", ADDED "Metadata
  Conflict Resolution"
- [x] Delta spec `export`: MODIFIED "Metadata Control" (embedded metadata)
- [x] ADR-027 recorded; ADR-005 marked amended; ADR index updated
- [x] Roadmap updated

## Implementation (follow-up changes, not this one)

### Phase A — Read flat metadata on import
- [x] Choose and approve a pure-Rust XMP reader; add to `docs/dependencies.md`
- [x] XMP parse module in `lumenark-services` (mapping per design §4)
- [x] Hook into import: read sidecar `<filename>.xmp`, then embedded XMP
- [x] Ingest rating, label, keywords, caption, copyright, creator, GPS, capture time
- [x] Report foreign develop settings (`crs:`, `lr:`) in an import note
- [x] Tests: mapping round-trip, sidecar-vs-embedded precedence, foreign-settings note

### Phase B — Write metadata on export
- [x] Embed flat metadata (dc:subject, xmp:Rating, dc:description, dc:rights,
  dc:creator, exif:GPS*) into exported JPEG/TIFF/PNG/WebP/AVIF
- [x] Honour Metadata Control (all / none / custom); GPS exclusion
- [x] Do not embed the edit graph by default; DNG copies unchanged
- [x] Tests: keywords/rating present in output, GPS stripped when excluded

### Phase C — Optional sidecar write-back + explicit re-import
- [x] Settings toggle "Write XMP sidecars" (default off)
- [x] Write `<filename>.xmp` after successful catalog save (base variant only)
- [x] Custom `lumenark:` namespace for edit graph + `lumenark:VariantId`
- [x] Explicit per-image "Re-import metadata from sidecar" action
- [x] Tests: catalog-wins on newer foreign sidecar, explicit re-import overwrites,
  no mid-session override, base-variant-only write-back
