# Library Spec Changes

## MODIFIED Requirements

### Requirement: XMP Sidecar Support

The system SHALL optionally read from and write to XMP sidecar files alongside
originals, enabling portability with other applications (Lightroom, darktable).
XMP is a projection of catalog state, never a concurrent master: the catalog
remains the single system of record (see "Metadata Conflict Resolution").

Reading SHALL occur only at import. Writing SHALL occur only as an optional
sidecar write-back (default off) after a successful catalog save, and as
embedded metadata on export (see the export spec).

#### Scenario: Write sidecar
- **WHEN** XMP sidecar writing is enabled and a user edits an image
- **THEN** the edit settings SHALL be written to `<filename>.xmp` alongside the original
- **THEN** the sidecar SHALL be written only after the catalog save succeeds

#### Scenario: Read sidecar
- **WHEN** a user imports an image that has an existing XMP sidecar
- **THEN** compatible flat metadata (rating, label, keywords, caption,
  copyright, creator, GPS, capture time) SHALL be imported into the catalog
- **THEN** a Lumenark edit graph in the custom `lumenark:` namespace SHALL be
  imported when present
- **THEN** foreign develop settings (`crs:`, `lr:`) SHALL be reported in an
  import note and SHALL NOT be applied to the edit graph

#### Scenario: Sidecar write-back scope
- **WHEN** sidecar writing is enabled and an image has several virtual copies
- **THEN** only the base (first) variant SHALL be written to `<filename>.xmp`
- **THEN** additional virtual copies SHALL remain catalog-only

## ADDED Requirements

### Requirement: Metadata Conflict Resolution

The system SHALL resolve conflicts between the catalog and XMP sidecars with
the rule **the database wins**:

1. During a session the catalog SHALL be authoritative; sidecars SHALL NOT be
   read to override catalog state.
2. Sidecars SHALL be read only at import, when a file first enters the catalog.
3. The system SHALL NOT auto-merge based on timestamps; a newer foreign
   sidecar SHALL NOT silently override the catalog entry.
4. Changing existing catalog state from a sidecar SHALL require an explicit
   per-image user action ("Re-import metadata from sidecar").

#### Scenario: Newer foreign sidecar
- **WHEN** a sidecar was modified by another application after the image was
  imported into the catalog
- **THEN** the catalog entry SHALL remain unchanged on the next session
- **THEN** the catalog value SHALL be kept unless the user explicitly
  re-imports from the sidecar

#### Scenario: Explicit re-import
- **WHEN** a user chooses "Re-import metadata from sidecar" for an image
- **THEN** the catalog entry's metadata SHALL be overwritten from the sidecar
- **THEN** the edit graph SHALL be replaced only if the sidecar carries a
  `lumenark:` edit graph

#### Scenario: No mid-session override
- **WHEN** a sidecar changes on disk while the image is open in Lumenark
- **THEN** the open session and the catalog SHALL NOT change
