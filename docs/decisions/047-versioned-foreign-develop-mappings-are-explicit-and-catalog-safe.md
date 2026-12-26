# ADR-047: Versioned Foreign Develop Mappings Are Explicit and Catalog-Safe

**Status:** Accepted
**Date:** 2026-12
**Amends:** ADR-027 (only its rule that foreign develop settings are never applied)

## Context
Users moving from Lightroom or Camera Raw need their basic global develop settings, but ADR-027
correctly prohibited silently replacing catalog work or destroying foreign XMP. A blanket
“never apply” rule leaves those users without a migration path, while a blanket importer could
misinterpret process versions, local corrections, or unknown future properties.

## Decision
1. **A versioned subset:** mapping version 1 supports only the documented Process-2012 global
   exposure, tone, white-balance, color, sharpening, and noise-reduction fields in
   `openspec/changes/third-party-develop-import/design.md`. Unknown process versions fail closed.
2. **Catalog wins:** native `lumenark:` graphs and existing catalog edits are never overwritten
   implicitly. Initial import maps foreign fields only when no native graph exists; duplicate
   imports leave catalog entries unchanged.
3. **Explicit confirmed re-import:** a preview lists mapped before/after values and every
   unsupported or invalid property. Confirmation is bound to the sidecar content hash and current
   catalog graph and standard/custom metadata; stale previews are rejected before writes. Confirmed
   mappings merge only their corresponding global controls and enter the existing history.
4. **Honest reports:** source, mapping version, process/application versions, and assumptions are
   reported. Invalid, duplicate, out-of-range, and unsupported fields are skipped per field and
   remain in the source XMP. Parameter mapping does not claim pixel-identical rendering.
5. **Preservation:** mapping never writes Adobe properties. Original images and source sidecars
   remain unchanged during import, and later Lumenark writes preserve unsupported properties,
   structured foreign XML, and unknown namespaces. Virtual-copy sidecar rules are unchanged.

## Rationale
- **Useful migration without silent loss:** common adjustments survive, while catalog work and
  unsupported foreign data remain protected.
- **Explicit semantics:** process versions and field-level reports make the limits visible instead
  of presenting an approximate conversion as full compatibility.
- **Small increments:** geometry, local masks, curves, additional color mappings, named WB presets,
  and darktable history have different semantics and require separate review.

## Alternatives Considered
- **Apply every recognizable `crs:` property:** Rejected — unknown process versions and approximate
  scales could silently change the meaning of a photo.
- **Replace the whole graph on re-import:** Rejected — unrelated layers and catalog work would be
  lost; only confirmed corresponding global fields may change.
- **Timestamp-based automatic merging:** Rejected — reaffirms ADR-027's predictable catalog-wins
  rule.
- **Write mapped values back to `crs:`/`lr:`:** Rejected — Lumenark does not claim Adobe
  compatibility and must not destroy foreign data.

## Consequences
- ADR-027's catalog, sidecar, and virtual-copy rules remain in force; only its foreign-develop
  prohibition is amended.
- The first mapping is intentionally incomplete and reports unsupported fields per property.
- Real Lightroom/Camera Raw fixtures and cross-platform hand testing remain required before broad
  compatibility claims. Geometry, local adjustments, additional color/curve mappings, and
  darktable require later ADRs or amendments and separate OpenSpec increments.
