## ADDED Requirements

### Requirement: Catalog Schema Upgrades

The system SHALL upgrade older catalogs to the current schema when they are
opened, and SHALL refuse to open catalogs created by a newer schema version.

#### Scenario: Older catalog
- **WHEN** a catalog with an older schema version is opened
- **THEN** all pending migrations and the version update SHALL be applied atomically

#### Scenario: Newer catalog
- **WHEN** a catalog with a newer, unsupported schema version is opened
- **THEN** the system SHALL report an error and leave the catalog unchanged
