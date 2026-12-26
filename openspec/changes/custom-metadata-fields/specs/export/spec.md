# Export Spec Changes

## ADDED Requirements

### Requirement: Custom Metadata Export

The interchange phase SHALL support exporting all, none, or an explicitly selected set of custom
metadata fields. Export SHALL NOT modify original image files and SHALL preserve the variant scope
of custom values.

#### Scenario: Export selection
- **WHEN** a user chooses all, none, or selected custom fields for an export
- **THEN** only the chosen custom values SHALL be written to supported metadata destinations
- **THEN** unselected custom values SHALL NOT be emitted into a newly generated embedded export

#### Scenario: Unknown source properties
- **WHEN** an existing sidecar is updated after an export/metadata choice
- **THEN** unknown source XMP properties SHALL be preserved and only explicitly mapped properties SHALL change
- **WHEN** a new embedded export is generated
- **THEN** unknown source XMP SHALL NOT be copied, preserving the existing metadata-stripping privacy rule

#### Scenario: Virtual-copy export
- **WHEN** a virtual copy with a different custom value is exported
- **THEN** the exported metadata SHALL describe that variant
- **THEN** another variant's value SHALL NOT be substituted silently
