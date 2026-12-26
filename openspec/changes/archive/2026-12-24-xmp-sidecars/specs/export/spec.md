# Export Spec Changes

These requirements add to those in [hybrid-xmp](../../../2026-12-24-hybrid-xmp/specs/export/spec.md).

## ADDED Requirements

### Requirement: Consistent Export Metadata

Metadata in an exported file SHALL NOT contradict the catalog, and SHALL NOT contain excluded values
in any format. This includes metadata blocks inside of the EXIF data of the original.

#### Scenario: Location in several places
- **WHEN** a RAW file has a location in EXIF data and in XMP, and a user excludes the location
- **THEN** the exported file SHALL contain neither of them

#### Scenario: Changed creator
- **WHEN** the catalog has another creator than the EXIF data of the original
- **THEN** the exported file SHALL only contain the creator of the catalog

#### Scenario: Copy of the original
- **WHEN** a user chooses an export format that copies the original
- **THEN** the system SHALL say that the copy keeps all of its metadata
