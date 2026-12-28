
## Phase 1 — global Lightroom/Camera Raw vertical slice

- [x] Supersede ADR-027's foreign-develop rule with ADR-047 and add the active OpenSpec change.
- [x] Add pure property-bag, provenance, compatibility-report, and Process-2012 global mapping types in `lumenark-core`.
- [x] Add namespace-aware XMP property extraction with duplicate, structured-value, and blank-value handling.
- [x] Add golden tests for every supported mapping, neutral/absent values, invalid and out-of-range values, duplicates, unsupported fields, and older/future process versions.
- [x] Apply supported mappings on initial import only when no native Lumenark graph exists; preserve catalog-wins and import-preset behavior.
- [x] Add serializable per-image compatibility summaries to current and resumed import reports and expose them in the application report.
- [x] Add explicit re-import previews with mapped before/after values, per-field issues, sidecar hashes, and current graph/metadata preflight.
- [x] Apply confirmed foreign mappings as field-level history transitions while preserving unrelated graph sections and virtual-copy rules.
- [x] Add the application confirmation dialog and stale-preview/cancellation behavior.
- [x] Test unsupported-field and unknown-namespace preservation, original photo/sidecar integrity, native graphs, explicit re-import, and stale previews.
- [x] Add an original Apache-2.0 synthetic fixture and fixture README; keep real-Adobe hand testing explicitly open.
- [x] Update human-readable roadmap/architecture documentation and run all required formatting, Clippy, workspace, OpenSpec, NOTICE, packaging, and diff checks.

## Later increments

- [ ] Map Lightroom geometry and local adjustments in separately reviewed increments.
- [ ] Map tone curves, additional color controls, and named white-balance presets only with independent semantic fixtures.
- [ ] Add a separate darktable history adapter.
- [ ] Review real, properly licensed Lightroom/Camera Raw fixtures and hand-test on Linux, Windows, and macOS.
