# Design: Capture-Time and Time-Zone Preservation

## Effective value and details

Keep `ImageRef.captured_at: Option<NaiveDateTime>` as the single effective local value used by
sorting, filters, existing editors, and old catalog rows. Add optional `CaptureTimeDetails` beside
it rather than introducing a second effective timestamp.

```rust
CaptureTimeDetails {
    version: u32,                 // currently 1
    offset_seconds: Option<i32>, // numeric offset of the effective local value
    zone_name: Option<String>,   // display/round-trip only; no DST calculation
    provenance: CaptureTimeProvenance,
    original: Option<CaptureTimeOriginal>,
}

CaptureTimeOriginal {
    local: NaiveDateTime,
    offset_seconds: Option<i32>,
    zone_name: Option<String>,
    provenance: CaptureTimeProvenance,
    has_capture_time: bool,
    raw: String,
}

CaptureTimeProvenance = Exif | Xmp | FileModified | User | Legacy
```

`has_capture_time` remains the existing distinction between a stored capture time and an estimated
file-modification fallback. `None` details mean that an old row has not been enriched yet. Serde
defaults keep older serialized values readable. Unsupported detail versions and damaged catalog
JSON are errors; they are never silently replaced with fabricated zone information.

A numeric offset is authoritative for the represented instant. A named zone is preserved for
display and round-trip, but this increment does not resolve it through a time-zone database.
Invalid source offsets are treated as unknown while their raw value remains available.

## Catalog

Append migration 16 with nullable `images.capture_time_details TEXT` containing versioned JSON.
Do not alter earlier migrations. Include the column in every image insert/select and copy it to
virtual copies. Update it atomically with the effective local time in import refresh, metadata
replacement, capture-time editing, reset, and undo/redo paths.

Existing `captured_at` and `has_capture_time` columns remain authoritative for old rows. When a
matching-hash file is opened and details are missing:

- If the effective value equals the file value, adopt the file details.
- If the effective value was user-edited and differs, preserve that value and mark details as
  `User`; leave its effective offset and zone unknown, but retain the file value as `original` so
  reset becomes possible. Do not guess that the old file offset applies to the edited local time.
- Never overwrite a user-owned effective value during a file-metadata refresh.

Refresh is evaluated for every variant, and time, details, and camera metadata are associated only
when that row's hash equals the opened file's hash. A known legacy value is not replaced by an
mtime fallback. `User` provenance protects an effective value even when an older import did not set
the description-ownership flag. Background description enrichment verifies both the actual file
hash and the row hash inside the write transaction, adopts details only when their known/estimated
state is compatible with the row, and never replaces an existing capture value on a user-owned row
or one with `User` provenance, even if the older ownership flag is absent.
A user-owned details object whose `original` is `None` remains eligible for later matching-hash
enrichment: only a compatible original from the opened file is filled in, while the effective local
value, offset, zone, provenance, and known/estimated flag stay unchanged. An incompatible or missing
original remains unknown.

Replacement imports pass the actual replacement metadata to the catalog. Each variant independently
preserves a user-owned known or estimated value, preserves a known value when the replacement is
only estimated, or adopts the replacement value and its known/estimated state.

## Import and sidecars

The source that supplies the effective local time also supplies its offset, zone, provenance, and
raw original value; values from EXIF and XMP are not mixed into a hybrid timestamp. Existing
source precedence remains unchanged. EXIF `DateTimeOriginal`/`DateTime` and their corresponding
`OffsetTime*` fields are read together. XMP date values with numeric offsets are parsed without
converting the local reading to UTC.

A file-modification fallback is marked `FileModified`, remains not camera-known, and has no
asserted capture offset. Unknown offsets and zones stay unknown rather than becoming UTC.

For Lumenark XMP sidecars, write standard effective date/offset fields plus a versioned
`lumenark:CaptureTimeDetails` JSON extension containing the additional details and an estimated
flag. The extension envelope records the effective local value only to detect stale extension data;
it is not a second effective timestamp. If it disagrees with the standard date, ignore the extension
details and use the standard XMP value. Malformed extension data is reported and never treated as an
original value. Estimated values remain in XMP with their flag, and resetting one replaces stale
standard dates instead of leaving an edited value to be reimported as known. For legacy rows with
missing details, a same-value sidecar write adopts compatible richer details. A differing local
value preserves only the stored original for reset, with effective offset and zone unknown; an
unknown original remains absent rather than being fabricated. Same-value adoption also requires the
same known/estimated state, so a sidecar cannot reclassify a legacy catalog value. Other applications
can still read the standard fields.

## Editing, reset, display, and undo

Moving or aligning local times preserves the original value and marks the effective provenance as
`User`. Editing the numeric offset changes no local clock reading; it clears the effective named
zone because a fixed offset cannot validate that name. The original named zone remains stored in
`original`. Clearing an offset makes the zone explicitly unknown.

The capture-time dialog gains offset editing and a reset action when original details exist. Reset
restores the original local value, offset, zone, provenance, and known/estimated flag. Library and
Develop info views show the local value, numeric offset when known, named zone when present, and
an estimated/user-modified indication where applicable.

All variants of the same path move, change offset, and reset together. Each batch is one undo step
in the existing in-memory library history. Undo/redo restores the complete before/after value,
including details and known flag. The edited values and original details remain in the catalog
after a restart.

## Export

When capture metadata is included, write the effective local reading and its numeric offset when
known to supported EXIF and XMP fields. Existing EXIF `OffsetTime*` fields are replaced in place;
missing fields are not added because moving EXIF data could break manufacturer notes that refer to
positions. XMP carries the offset and full details in this case. Do not replace an unknown offset
with the machine's zone or UTC. Write the versioned Lumenark extension to XMP sidecars/exports when
additional details are available so zone, provenance, and original value can round-trip.

Estimated values, including user-edited offsets of an mtime fallback, are carried by XMP with an
explicit estimated flag. EXIF capture-date fields are omitted for them so export does not promote
them to camera-known values. Reimport preserves the estimated state.

DNG exports that copy the original and all original files remain byte-identical. Export never
writes back to an original tracked in the catalog.

## Verification

Add focused tests for EXIF/XMP offsets and unknown zones, file-mtime provenance, catalog migration
and damaged JSON, legacy matching-hash refresh, virtual copies, reset and undo/redo, restart-persistent
values, sidecar round-trip, export metadata, and original-file hash preservation. Finish with formatting,
workspace Clippy/tests, NOTICE and packaging checks, strict OpenSpec validation, and diff checks.
