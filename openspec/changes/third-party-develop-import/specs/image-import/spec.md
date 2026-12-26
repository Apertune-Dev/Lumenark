## ADDED Requirements

### Requirement: Versioned Foreign Develop Import

The system SHALL import only an explicitly versioned subset of global Lightroom/Camera Raw develop settings from XMP. The mapping SHALL record source, mapping-version, process-version, and application-version provenance. Unsupported process versions SHALL fail closed, and unsupported fields SHALL be reported per property rather than guessed.

#### Scenario: Supported global settings on initial import
- **WHEN** a new photo has Camera Raw Process-2012 global settings and no native Lumenark edit graph
- **THEN** every supported valid field SHALL be mapped into the new photo's edit graph as an import history transition
- **THEN** the import report SHALL identify the mapping provenance and each unsupported or invalid field

#### Scenario: Single photo opened directly
- **WHEN** a new photo is opened directly instead of through a batch import
- **THEN** the same supported global mapping and catalog-wins rules SHALL apply
- **THEN** the application SHALL show the same per-field compatibility report

#### Scenario: Native Lumenark graph exists
- **WHEN** the selected XMP source contains a native Lumenark edit graph and foreign develop settings
- **THEN** the native graph SHALL be used and the foreign mapping SHALL NOT be applied
- **THEN** the foreign settings SHALL remain in the source XMP and be reported as not applied

#### Scenario: Older or unknown process version
- **WHEN** a sidecar declares a process version outside the supported mapping subset
- **THEN** no foreign develop value SHALL be applied
- **THEN** the compatibility report SHALL identify the process-version issue

#### Scenario: Duplicate import of a catalog photo
- **WHEN** a photo already in the catalog is imported again without an explicit re-import action
- **THEN** its catalog metadata and edit graph SHALL remain unchanged
- **THEN** no foreign setting SHALL silently overwrite catalog work

### Requirement: Explicit Re-import Preview and Confirmation

The system SHALL show mapped before/after values and per-field compatibility issues before an explicit sidecar re-import changes foreign develop settings. Confirmation SHALL be bound to the previewed sidecar content, catalog graph, and standard/custom catalog metadata.

#### Scenario: Preview before confirmation
- **WHEN** a user requests re-import for a photo with supported and unsupported foreign develop fields
- **THEN** the confirmation view SHALL list each mapped before/after value and each unsupported or invalid property
- **THEN** cancelling SHALL leave the catalog, original photo, and sidecar unchanged

#### Scenario: Confirmed field-level merge
- **WHEN** the user confirms a current preview for a photo without a native sidecar graph
- **THEN** only the supported mapped global controls SHALL change in the catalog graph
- **THEN** unrelated layers, geometry, repairs, lens corrections, profiles, looks, and other edits SHALL be preserved
- **THEN** the change SHALL be recorded in the existing edit history

#### Scenario: Stale preview
- **WHEN** the sidecar content, current catalog graph, standard catalog metadata, or custom metadata values or definitions change after the preview and before confirmation
- **THEN** the confirmed action SHALL be rejected before any selected photo is changed
- **THEN** the user SHALL be asked to preview the re-import again

### Requirement: Foreign XMP and Original-File Preservation

Third-party develop import SHALL NOT modify original image files or remove unsupported foreign XMP. Later Lumenark sidecar writes SHALL preserve foreign properties and unknown namespaces.

#### Scenario: Unsupported content survives import and write-back
- **WHEN** a sidecar contains unsupported fields, structured foreign XML, and an unknown namespace
- **THEN** import SHALL leave the original photo and source sidecar bytes unchanged
- **THEN** a later Lumenark sidecar write SHALL preserve the unsupported fields, structured XML, and unknown namespace

#### Scenario: Virtual copy re-import
- **WHEN** a user requests sidecar re-import for a virtual copy
- **THEN** the virtual copy SHALL retain its own catalog graph and values
- **THEN** no base-variant sidecar mapping SHALL be collapsed into that virtual copy
