# Proposal: Hybrid Metadata Model — Catalog Wins, XMP at the Edges

## Summary

Specify the hybrid metadata architecture: the SQLite catalog is the single
system of record; XMP is read on import and written on export / optional
sidecar write-back. A binding conflict rule — **the database wins** — keeps
the two from diverging.

This refines ADR-005 (which chose "JSON in SQLite, optional XMP sidecar")
and the library spec's "XMP Sidecar Support" requirement, which currently
leave the conflict-resolution and mapping rules unspecified.

## Why

Without a specified model, two writable stores (catalog + sidecars) would
drift apart: orphaned sidecars after renames, no transactions, and
unpredictable timestamp merges. Users migrating from Lightroom/darktable
also need their flat metadata (ratings, keywords, labels) to survive the
move. The hybrid model gives both: a fast, queryable catalog and
portability/interop at the edges.

## The three XMP touchpoints

1. **Read on import** (one-way, into the catalog): flat metadata and any
   Lumenark edit graph are ingested when a file enters the catalog.
2. **Write on export** (embedded in the exported file): current metadata is
   written into exported JPEG/TIFF/PNG/etc., controlled by Metadata Control.
3. **Optional sidecar write-back** (Settings toggle, default off): a
   `<filename>.xmp` projection next to the original, written after catalog
   saves. A backup/portability copy, never a second master.

## Binding rule

**The database wins.** During a session the catalog is authoritative;
sidecars are read only at import. A newer foreign sidecar never silently
overrides catalog state — re-import is an explicit per-image user action.

## Out of scope

- Implementation (this change is specification only)
- Auto-merging / timestamp-based conflict resolution (deliberately rejected)
- Writing XMP into original RAW files (violates the non-destructive guarantee)
