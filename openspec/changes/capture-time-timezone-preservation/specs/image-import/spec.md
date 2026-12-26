## ADDED Requirements

### Requirement: Capture Time Metadata Preservation

Import SHALL preserve the source of the effective local capture time together with its numeric
offset, optional named zone, provenance, and original raw value. Import SHALL NOT modify original
image contents.

#### Scenario: EXIF offset
- **WHEN** an image contains EXIF `DateTimeOriginal` and `OffsetTimeOriginal`
- **THEN** the local reading and numeric offset SHALL be stored together
- **THEN** the original lexical value and EXIF provenance SHALL be retained for reset and round-trip

#### Scenario: XMP offset and zone
- **WHEN** an XMP sidecar supplies a capture date with a numeric offset and Lumenark zone details
- **THEN** the effective local reading SHALL NOT be converted to UTC
- **THEN** the offset, zone name, XMP provenance, and original value SHALL be preserved

#### Scenario: Unknown source zone
- **WHEN** EXIF or XMP contains no numeric offset or named zone
- **THEN** the offset and zone SHALL remain unknown
- **THEN** import SHALL NOT substitute UTC or the host machine's time zone

#### Scenario: Invalid source offset
- **WHEN** a source offset cannot be parsed
- **THEN** the effective offset SHALL be treated as unknown and the raw source value retained
- **THEN** the image import SHALL continue

#### Scenario: File modification fallback
- **WHEN** neither EXIF nor XMP supplies a capture time
- **THEN** the file modification fallback SHALL be marked `FileModified` and not camera-known
- **THEN** no capture offset SHALL be asserted from the host machine

#### Scenario: Hash mismatch
- **WHEN** the file at a catalog path has a different content hash from the catalog row
- **THEN** its capture time, details, and camera metadata SHALL NOT be associated with the old row
- **THEN** background enrichment SHALL leave the row available for a later matching-file retry

#### Scenario: XMP-only replacement
- **WHEN** a replacement file supplies a known capture time only through XMP or its sidecar
- **THEN** that local value, offset, provenance, and original details SHALL be adopted for the new file identity
- **THEN** an estimated replacement value SHALL NOT overwrite an existing known value
- **THEN** each variant SHALL independently preserve a user-owned estimated value or adopt the replacement's estimated value, as applicable

#### Scenario: Original remains unchanged
- **WHEN** capture-time metadata is imported or refreshed
- **THEN** the original file's content hash SHALL remain unchanged
