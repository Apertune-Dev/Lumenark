# Design: Hybrid Metadata Model

## 1. System of record

The SQLite catalog (`.lumcat`) is the **single source of truth** for all
image state — metadata, edit graphs, folders, keywords, projects, virtual
copies — for the duration of a session. XMP files are **projections** read
or written at well-defined edges, never a concurrent master.

This refines ADR-005 and ADR-002 without changing them: the edit graph stays
JSON in SQLite; XMP remains optional.

## 2. The three XMP touchpoints

### 2.1 Read on import (one-way, into the catalog)

When a file enters the catalog, Lumenark looks for XMP in two places, in
order:

1. A sidecar `<filename>.xmp` next to the original.
2. XMP embedded in the file itself (JPEG/TIFF/DNG; RAW formats that carry it).

Read and ingested into the catalog:
- **Flat metadata** (see mapping, §4): rating, color label, keywords,
  caption/title, copyright, creator, GPS, capture time.
- **Lumenark edit graph**, when present in the custom `lumenark:` namespace
  (a Lumenark-written sidecar moving between the user's own machines).

Read but **not** ingested:
- **Foreign develop settings** (`crs:`, `lr:` develop parameters from
  Lightroom/ACR). These cannot be mapped reliably onto Lumenark's layer
  graph, so they are surfaced in an import note ("develop settings from
  another app were found but not imported") rather than silently dropped or
  half-applied.

After import the catalog owns the data; the sidecar is not read again.

### 2.2 Write on export (embedded in the exported file)

Exported files (JPEG/TIFF/PNG/WebP/AVIF) carry the current flat metadata as
embedded XMP/IPTC, so it travels with shared images. What is included is
governed by the existing **Metadata Control** requirement (all / none /
custom selection of EXIF, IPTC, XMP, GPS). The Lumenark edit graph is
**not** embedded by default (it is large and useless to other apps); it can
be included under the custom selection.

DNG export copies the original file unchanged, so no metadata is rewritten
there.

### 2.3 Optional sidecar write-back (Settings toggle, default off)

When the user enables "Write XMP sidecars", then after edits are saved to
the catalog Lumenark also writes `<filename>.xmp` next to the original
containing the flat metadata and the Lumenark edit graph. This is a
**backup / portability projection**:

- It lets a folder of originals + sidecars survive catalog loss or move
  between the user's own machines with edits intact.
- It is written **after** the catalog save succeeds; if the catalog write
  fails, no sidecar is written (the catalog stays authoritative).
- It is never read back mid-session (see §3).

## 3. Conflict rule — the database wins (binding)

1. **During a session the catalog is authoritative.** Sidecars are never
   read to override in-memory/catalog state.
2. **Sidecars are read only at import** (when a file first enters the
   catalog).
3. **No automatic merge.** If a sidecar is newer than the catalog entry
   (e.g. edited by another app while Lumenark was closed), the catalog still
   wins by default. Timestamps are not used to auto-merge — that is
   unpredictable and can silently discard catalog work.
4. **Re-import is explicit.** The user may choose, per image, "Re-import
   metadata from sidecar", a deliberate action that overwrites the catalog
   entry's metadata from the sidecar. This is the only path by which a
   sidecar changes existing catalog state.

### Rejected alternatives

- **Timestamp-based auto-merge:** rejected — unpredictable, can silently
  discard the newer of two edits, and cannot merge layer graphs meaningfully.
- **Sidecar as a second live master (two-way sync):** rejected — two
  writable stores diverge (orphaned sidecars after renames/moves, no
  transactions, partial writes).
- **Writing XMP into original RAW files:** rejected — violates the
  non-destructive guarantee (originals stay byte-identical).

## 4. Metadata mapping

| Lumenark concept | XMP / IPTC field | Round-trips with other apps? |
|---|---|---|
| Star rating (0–5) | `xmp:Rating` | Yes |
| Reject flag | `xmp:Rating = -1` (convention) | Mostly (LR/darktable) |
| Pick flag | custom `lumenark:Pick` | No (no universal standard) |
| Color label | `xmp:Label` ("Red", "Yellow", …) | Yes (name-based) |
| Keywords (flat) | `dc:subject` (rdf:Bag) | Yes |
| Keywords (hierarchical) | `lr:hierarchicalSubject` | Lightroom; others vary |
| Caption / description | `dc:description` (rdf:Alt) | Yes |
| Title | `dc:title` (rdf:Alt) | Yes |
| Copyright | `dc:rights` (rdf:Alt) | Yes |
| Creator | `dc:creator` (rdf:Seq) | Yes |
| GPS | `exif:GPSLatitude` / `exif:GPSLongitude` | Yes |
| Capture time | `xmp:CreateDate` / `photoshop:DateCreated` | Yes |
| **Edit graph** (layers, masks, blends) | custom `lumenark:EditGraph` | **No** — Lumenark-only fidelity |
| Virtual-copy identity | custom `lumenark:VariantId` | No |
| Folders / smart folders / projects / collections | — | **Catalog only**, never in XMP |
| Foreign develop settings (`crs:`, `lr:`) | read-only | Reported on import, never written |

Two fidelity tiers follow from this table:
- **Tier 1 — flat metadata:** full, standards-based round-trip with
  Lightroom, darktable, Bridge, etc.
- **Tier 2 — edit graph:** Lumenark-only round-trip via the custom
  namespace. Other applications ignore it; it exists for backup and for
  moving between the user's own Lumenark installations.

## 5. Virtual copies and sidecar collision

Several virtual copies share one original file, but one `<filename>.xmp`
can hold only one edit graph. Rule:

- Sidecar write-back writes the **base (first) variant only**.
- Additional virtual copies are **catalog-only**; their edits do not get
  sidecars (a known limitation, recorded in the roadmap).
- Each variant carries a custom `lumenark:VariantId` so a re-import can
  tell variants apart and avoid collapsing them onto one another.

## 6. Crate placement (for the eventual implementation)

- XMP parse/serialize and the field mapping: a focused module in
  `lumenark-services` (workflow logic, per ADR-011), using a pure-Rust XMP
  reader/writer.
- Flat metadata types already live in `lumenark-core` (`PhotoFilter`,
  `ColorLabel`, `Flag`, keyword tree); the edit graph in `edit_graph.rs`.
- The import hook belongs to the existing import workflow; the export hook
  to `export.rs` / `encode_image`; the sidecar toggle to app Settings.
- New dependency (XMP library) must be added to `docs/dependencies.md` and
  approved through this change before implementation.
