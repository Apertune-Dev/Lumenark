# ADR-027: Hybrid Metadata — the Catalog Wins, XMP at the Edges

**Status:** Accepted, amended by ADR-047 (versioned foreign develop mappings)
**Date:** 2026-12
**Amends:** ADR-005 (the edit-graph storage decision is unchanged; this adds the conflict rule)

## Context
ADR-005 chose "edit graph as JSON in SQLite, optional XMP sidecar" and rejected
XMP-only, but left unspecified how the catalog and sidecars interact when both
exist. Two writable stores would diverge: orphaned sidecars after renames, no
transactions, and unpredictable timestamp merges. Users migrating from
Lightroom/darktable also need their flat metadata to survive the move.

## Decision
1. **The SQLite catalog is the single system of record** for all image state
   during a session. XMP files are projections read or written at defined
   edges, never a concurrent master.
2. **Three XMP touchpoints:**
   - **Read on import** (one-way, into the catalog): flat metadata and any
     `lumenark:` edit graph are ingested when a file enters the catalog.
   - **Write on export** (embedded in the exported file): current flat metadata
     travels with shared images, governed by Metadata Control.
   - **Optional sidecar write-back** (Settings toggle, default off): a
     `<filename>.xmp` projection written after a successful catalog save.
     Users can also write it for selected photos while this is off.
3. **Conflict rule — the database wins:**
   - During a session the catalog is authoritative; sidecars are never read to
     override catalog state.
   - Sidecars are read only at import.
   - No timestamp-based auto-merge; a newer foreign sidecar never silently
     overrides the catalog.
   - Changing existing catalog state from a sidecar requires an explicit
     per-image user action ("Re-import metadata from sidecar").
4. **Two fidelity tiers:** flat metadata (rating, label, keywords, caption,
   copyright, creator, GPS, capture time) round-trips through standard
   XMP/IPTC fields with other apps; the edit graph round-trips only through
   the custom `lumenark:` namespace (Lumenark-only fidelity). Foreign develop
   settings (`crs:`, `lr:`) are handled only through the versioned, explicit
   mapping subsets and conflict rules in ADR-047; unsupported settings are
   reported and preserved, never silently applied or written.
5. **Virtual copies:** sidecar write-back writes the base variant only;
   additional variants are catalog-only.

## Rationale
- **One master:** a single authoritative store cannot diverge from itself;
  projections cannot corrupt it
- **Predictability:** no automatic merge means no silent loss of catalog work
- **Migration:** reading flat metadata on import preserves users' existing
  ratings/keywords when they switch to Lumenark
- **Portability:** optional sidecar write-back lets originals + sidecars
  survive catalog loss and move between the user's own machines
- **Honest interop:** claiming full edit portability via XMP would be false —
  layer graphs do not map to other apps' develop models

## Alternatives Considered
- **Timestamp-based auto-merge:** Rejected — unpredictable, can silently
  discard the newer edit, and cannot merge layer graphs meaningfully
- **Sidecar as a second live master (two-way sync):** Rejected — two writable
  stores diverge (orphans after renames, no transactions, partial writes)
- **Writing XMP into original RAW files:** Rejected — violates the
  non-destructive guarantee
- **XMP-only (no database):** Rejected in ADR-005 — too limited for catalog
  features; reaffirmed here

## Consequences
- The full specification lives in `openspec/changes/archive/2026-12-24-hybrid-xmp/` (proposal,
  design, delta specs for the library and export domains)
- Implementation requires a pure-Rust XMP reader/writer dependency, to be
  added to `docs/dependencies.md` through that change
- Sidecar write-back of virtual copies is limited to the base variant
- The edit graph keeps its versioned JSON format in SQLite (ADR-005);
  `CURRENT_VERSION` rules are unchanged
