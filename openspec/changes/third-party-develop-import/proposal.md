## Summary

Add a versioned, explicitly supported import path for global Lightroom/Camera Raw develop settings stored in XMP. The first increment maps a small Process-2012 subset into Lumenark's existing edit graph, reports every unsupported or invalid property, and preserves the catalog-wins rule. Explicit re-import previews the mapped before/after values and unsupported fields before the user confirms.

This supersedes ADR-027's rule that foreign develop settings are never applied. It does not claim general Lightroom, Capture One, or darktable edit compatibility.

## Why

Photographers moving from Lightroom or Camera Raw currently keep their ratings and keywords but lose their basic develop adjustments. A conservative mapping lets them keep common exposure, tone, white-balance, color, sharpening, and noise-reduction controls without silently discarding catalog work or foreign XMP.

## Decisions

- **Versioned subset:** mapping version 1 accepts only the documented Process-2012 global fields listed in `design.md`. Unknown process versions fail closed. Geometry, local masks, curves, color mixer/grading, named white-balance presets, and darktable history are separate increments.
- **Catalog wins:** a native `lumenark:` edit graph is never replaced by a foreign mapping during initial import. Duplicate imports do not change an existing catalog entry. Existing catalog edits change only through the explicit, confirmed re-import workflow.
- **Explicit re-import:** the preview contains the source and mapping provenance, mapped before/after values, and per-field issues. Confirmation is bound to the sidecar content hash and current catalog graph and metadata; a stale preview is rejected before any write.
- **Field-level merging:** confirmed foreign mappings replace only the corresponding global controls. Unrelated layers, geometry, repairs, lens corrections, profiles, looks, and other catalog edits remain intact and the transition enters the existing history.
- **Honest compatibility:** valid fields can be applied while other fields are reported and skipped. Invalid numbers, duplicates, out-of-range values, and unsupported properties are never guessed or silently clamped. Parameter mapping is not a claim of pixel-identical rendering across applications.
- **Preservation:** import and later Lumenark sidecar writes leave unsupported properties, structured foreign XML, and unknown namespaces in the original sidecar. Original image bytes are never modified.
- **Provenance:** reports identify the source application, mapping version, process/application versions, and whether Process 2012 was assumed. Import-job summaries retain the report; no edit-graph format change is needed.
- **Fixtures:** golden fixtures are original synthetic XMP documents licensed under Apache-2.0, with independently calculated expected graphs. They are not represented as real Adobe output; testing with real Lightroom/Camera Raw files remains a separate hand-testing gate.

## Phase boundary

### Phase 1 — global Lightroom/Camera Raw vertical slice (this change)

ADR and specifications, property parser, mapping framework and compatibility reports, global mappings, initial-import integration, explicit re-import preview/confirmation, preservation and regression tests, and user-facing report/dialog text.

### Later increments

Lightroom geometry and local adjustments, tone curves and additional color mappings, named white-balance presets, a separate darktable adapter, real-application fixture review, and Linux/Windows/macOS hand testing.

## Out of scope for phase 1

- Automatic timestamp-based merging or background re-import.
- Overwriting an existing catalog graph without explicit confirmation.
- Geometry, crop, transforms, local masks, retouching, profiles/looks, curves, color mixer/grading, and darktable history.
- Writing Lumenark adjustments back into Adobe's `crs:` or `lr:` properties.
- Modifying original image files or deleting unsupported sidecar content.
