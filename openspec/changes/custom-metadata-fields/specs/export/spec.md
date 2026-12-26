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

#### Scenario: All none and selected custom fields
- **WHEN** metadata choice is All
- **THEN** every present custom value SHALL be emitted, including intentional empty strings
- **WHEN** metadata choice is None
- **THEN** no custom definition or value SHALL be emitted
- **WHEN** metadata choice is Custom
- **THEN** only enabled fields whose stable IDs are selected SHALL be emitted
- **THEN** unknown values and unselected stable IDs SHALL NOT be emitted

#### Scenario: Original-copy export
- **WHEN** export format is DNG or another original-copy path
- **THEN** source and destination bytes SHALL be identical regardless of metadata selection
- **THEN** custom metadata choices SHALL NOT rewrite the copy or the original
