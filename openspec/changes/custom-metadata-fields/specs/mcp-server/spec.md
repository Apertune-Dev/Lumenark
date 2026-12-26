# MCP Server Spec Changes

## ADDED Requirements

### Requirement: Custom Metadata Tools

The MCP server SHALL expose custom-field definitions and variant-scoped values using stable field
UUIDs. Reads SHALL distinguish unknown values (`null`) from intentionally cleared empty strings.
Writes SHALL validate each item, apply the valid subset atomically for one variant, return
before/after changes and per-item failures, and record success, partial, or error audit outcomes.
Audit details SHALL NOT contain custom value text.

#### Scenario: Read definitions and values
- **WHEN** a client lists custom fields or gets custom metadata for an image variant
- **THEN** the response SHALL include stable field IDs, names, namespaces, types, scopes, and that
  variant's values
- **THEN** another variant's values SHALL NOT be substituted

#### Scenario: Batch write with partial failure
- **WHEN** a client sets between 1 and 100 explicit JSON string-or-null values and some field IDs
  or values are invalid
- **THEN** the valid subset SHALL be applied atomically and each invalid item SHALL be returned
- **THEN** a mixed result SHALL be audited as partial without logging custom value text
- **THEN** a valid no-op SHALL count as accepted when determining partial versus error outcomes
- **WHEN** a value is null
- **THEN** the present catalog value SHALL be cleared rather than treated as a missing request field
