# Image Import Spec Changes

## ADDED Requirements

### Requirement: Custom Metadata Interchange Import

The interchange phase SHALL map explicitly supported custom field IDs and namespaces when reading
XMP metadata and SHALL preserve unknown XMP properties rather than discarding them.

#### Scenario: Unknown XMP preservation
- **WHEN** a sidecar contains custom or third-party XMP properties that Lumenark does not map
- **THEN** importing and later writing the sidecar SHALL preserve those properties
- **THEN** only explicitly mapped custom values SHALL be changed

#### Scenario: Stable-ID import conflicts
- **WHEN** an incoming field has the same stable ID as a catalog definition
- **THEN** the catalog definition SHALL win and a compatible value SHALL be imported with a
  definition-conflict report
- **WHEN** a different stable ID uses the same normalized name, namespace, and scope
- **THEN** the incoming entry SHALL be skipped and reported rather than assigned by name
- **THEN** valid entries and the new photo SHALL share one atomic catalog transaction

#### Scenario: Explicit custom-value re-import
- **WHEN** a user explicitly re-imports a base variant's sidecar
- **THEN** only custom entries present in that sidecar SHALL change
- **THEN** a present null SHALL clear a value and an absent field SHALL remain untouched
- **THEN** virtual copies SHALL NOT read or overwrite the base variant's sidecar values

#### Scenario: Unsupported envelope and source integrity
- **WHEN** the custom-metadata envelope has an unsupported version, malformed structure, or
  duplicate entries for a current stable ID
- **THEN** the affected entries SHALL be reported and the sidecar SHALL NOT be replaced
- **THEN** original photo and source sidecar bytes SHALL remain unchanged during import
