# Image Import Spec Changes

## ADDED Requirements

### Requirement: Custom Metadata Interchange Import

The interchange phase SHALL map explicitly supported custom field IDs and namespaces when reading
XMP metadata and SHALL preserve unknown XMP properties rather than discarding them.

#### Scenario: Unknown XMP preservation
- **WHEN** a sidecar contains custom or third-party XMP properties that Lumenark does not map
- **THEN** importing and later writing the sidecar SHALL preserve those properties
- **THEN** only explicitly mapped custom values SHALL be changed
