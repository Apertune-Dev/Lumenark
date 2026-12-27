# Tasks: Custom Metadata Fields and Templates

## Phase 1 — core/catalog/services

- [x] Add stable field/template IDs, text definitions, normalized value/update types, and validation in `lumenark-core`.
- [x] Append migration 17 with definitions, values, templates, and template-value tables.
- [x] Append migration 18 with a conservative, database-visible historical reference guard.
- [x] Append migration 20 with sidecar pending triggers for custom values and definitions.
- [x] Implement definition CRUD, normalized value reads/writes, validation, and rename/delete protection.
- [x] Implement template CRUD with stable field-ID references and rename/delete behavior.
- [x] Copy values to virtual copies and include values in removal/restoration journaling.
- [x] Add custom-field values to catalog undo/redo without changing the session-only Library history model.
- [x] Add service APIs for batch partial failure and template application that fills only unknown values.
- [x] Add migration, validation, rename/delete, variant, journal, template, batch, persistence, and undo tests.
- [x] Verify two-connection restore, historical clear/delete/undo/redo, missing-definition errors, and migration 18 regressions.
- [x] Run formatting, workspace Clippy/tests, NOTICE and packaging checks, strict OpenSpec validation, and final diff review.

## Phase 2 — application workflows

- [x] Add Library/custom-value loading and batch editor integration with the existing undo stack.
- [ ] Add definition/template rename and delete operations to the existing session undo model, including UI refreshes when no photo value changes.
- [ ] Add multiple-template UI and import-preset references using stable template/field IDs.
- [x] Add a page to create, rename, and delete fields, and edit their values next to the photos.
- [x] Find custom values and field names with the Unicode text search, also in smart folders and over MCP.
- [ ] Add filters and smart-folder rules for one specific field.
- [ ] Test batch partial failure in the UI workflow, Unicode search, template application, and session undo/redo.

## Phase 3 — interchange

- [x] Add versioned XMP sidecar and embedded-export mapping with explicit field IDs/namespaces and owned-property replacement rather than namespace-wide deletion.
- [x] Preserve unknown XMP properties in sidecars, retain embedded-export metadata stripping, and implement export all/none/custom behavior including DNG/original-copy rules.
- [x] Add export metadata controls and MCP definition/value DTOs and tools with audited batch writes.
- [x] Define and test base-variant-only sidecar behavior without collapsing variant-scoped values.
- [x] Test unknown-XMP preservation, stable-ID conflicts, explicit re-import, source integrity, and export all/none/custom behavior.

## Final validation

- [x] Run the complete workspace, NOTICE, packaging, diff, and strict OpenSpec verification for phase 3.
- [x] Obtain independent phase-3 reviews; duplicate-ID preservation and valid-no-op audit findings were fixed, and both reviewers then reported no blockers.
- [ ] Check by hand with real catalogs, virtual copies, templates, and sidecars on Linux, Windows, and macOS.
- [x] Obtain a follow-up independent code-review result for the historical-guard and undo fixes; no blockers found.
