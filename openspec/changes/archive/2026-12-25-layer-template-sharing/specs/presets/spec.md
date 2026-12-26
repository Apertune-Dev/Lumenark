## ADDED Requirements

### Requirement: Layer Template File Export

The system SHALL export one or all saved layer templates to a versioned `.lumtemplate` file. Export SHALL validate every included template, fit the serialized size limit accepted by import, and write the complete file atomically.

#### Scenario: Export one template
- **WHEN** a user chooses **Export…** for one saved template
- **THEN** the file SHALL contain that template in the shared envelope

#### Scenario: Export all templates
- **WHEN** a user chooses **Export all…**
- **THEN** the file SHALL contain every saved template in insertion order

#### Scenario: Export fails
- **WHEN** validation, serialized size, or writing fails and the destination already exists
- **THEN** the previous destination SHALL NOT be truncated or partially replaced
- **THEN** the error SHALL be reported

### Requirement: Layer Template File Import

The system SHALL import one file containing one or many layer templates, including when the local store is empty. The complete file SHALL be validated before any local template changes.

#### Scenario: Import shared templates
- **WHEN** a user imports a valid `.lumtemplate` file
- **THEN** all its templates SHALL be added to the local store
- **THEN** they SHALL be available in Develop and the Library like locally saved templates

#### Scenario: Import is invalid
- **WHEN** any template or the envelope is invalid
- **THEN** no imported template SHALL be added
- **THEN** existing templates SHALL remain unchanged and the error SHALL identify the problem

### Requirement: Template Import Name Conflicts

Import SHALL NOT silently replace an existing template. Exact name conflicts with the local store or another imported template SHALL receive the first free `Name 2`, `Name 3`, and so on.

#### Scenario: Name already exists
- **WHEN** an imported template has the same name as a local template
- **THEN** the local template SHALL remain unchanged
- **THEN** the imported template SHALL be added with a free numbered name and the result SHALL be reported

### Requirement: Template File Validation

Template files SHALL have the supported format and outer version. Input size and expanded mask data SHALL be bounded. Inner edit graphs SHALL be parsed and validated eagerly, including their layers-only shape and mask data.

#### Scenario: Unsupported file
- **WHEN** the format or outer version is unsupported, including version 0 or a newer version
- **THEN** the file SHALL be rejected without changing the local store

#### Scenario: Excessive input
- **WHEN** the input or expanded mask data exceeds its documented limit
- **THEN** the file SHALL be rejected before the excessive data is processed

#### Scenario: Unsupported inner graph
- **WHEN** an inner edit graph cannot be upgraded or validated
- **THEN** the complete import SHALL fail and identify the affected template

### Requirement: Imported Template Mask Review

Importing SHALL preserve existing mask reprojection and review behavior. When imported templates contain painted or subject masks, the result SHALL tell the user to check their masks after application.

#### Scenario: Apply an imported template with painted masks
- **WHEN** a user applies an imported template containing painted or subject masks
- **THEN** the existing ⚠ review markers SHALL appear as for a local template
- **THEN** no original photo file SHALL be modified
