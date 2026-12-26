# Export Spec Changes

## MODIFIED Requirements

### Requirement: Metadata Control

The system SHALL allow controlling which metadata is included in exports:
all, none, or custom selection (EXIF, IPTC, XMP, GPS, camera info, etc.).

Exported files SHALL carry the catalog's current flat metadata (rating,
label, keywords, caption/title, copyright, creator, GPS, capture time) as
embedded XMP/IPTC, so that metadata travels with shared images. The Lumenark
edit graph SHALL NOT be embedded by default; it MAY be included under the
custom selection via the `lumenark:` namespace. DNG export copies the
original unchanged and SHALL NOT rewrite metadata.

#### Scenario: Strip GPS on export
- **WHEN** a user exports with "exclude GPS" enabled
- **THEN** the output file SHALL contain no GPS coordinates

#### Scenario: Keywords travel with the export
- **WHEN** a user exports an image that has keywords and rating in the catalog
- **THEN** the exported file SHALL contain those keywords in `dc:subject` and
  the rating in `xmp:Rating`
- **THEN** the catalog entry SHALL be unchanged by the export

#### Scenario: Edit graph not embedded by default
- **WHEN** a user exports with the default metadata selection
- **THEN** the output file SHALL NOT contain the Lumenark edit graph
