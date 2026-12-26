# Proposal: Capture-Time and Time-Zone Preservation

## Summary

Preserve the capture time reported by a camera or sidecar together with its numeric UTC offset,
optional named zone, source, and original value. Keep the existing effective local capture time for
sorting and compatibility, and let users inspect, correct, and reset the complete value without
modifying original files.

## Why

Cameras often store a local clock reading without a zone. Other files contain an offset or a named
zone, and the current import/export path discards that information. A later time correction can
therefore not be reset after a restart, and an export can silently turn an unknown zone into a
different one.

This change makes capture-time round-trips lossless where the source provides the information,
while keeping unknown zones explicitly unknown.

## Scope

- EXIF and XMP import of local time, numeric offset, zone name, provenance, and original raw value.
- An append-only catalog migration and backward-compatible serialized representation.
- Capture-time display, numeric-offset editing, reset to the original value, and undo/redo,
  including virtual copies. Edited values and reset details persist in the catalog across restarts;
- EXIF/XMP export of the effective value and Lumenark sidecar round-trip of the additional details.
- Matching-hash refresh of missing details for catalogs created by older versions.

## Out of scope

- Automatic time-zone conversion or DST rules based on a time-zone database.
- Changing original image files or their embedded metadata.
- Importing third-party develop settings or writing virtual-copy sidecars.
- Replacing the existing effective local `captured_at` with a second competing timestamp.

## Relationship to Edit Capture Times

This change supersedes the time-zone exclusion and the export rule that blanks known offsets in
`edit-capture-times`. Moving and aligning local times remain supported. DNG and original-file
export remain byte-preserving where they are copies of the original.
