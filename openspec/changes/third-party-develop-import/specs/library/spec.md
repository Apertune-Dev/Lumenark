## ADDED Requirements

### Requirement: Catalog Wins During Foreign Develop Import

The catalog SHALL remain the system of record when foreign develop settings are read. Native Lumenark graphs and existing catalog edits SHALL NOT be overwritten implicitly by sidecar content.

#### Scenario: Existing catalog work
- **WHEN** a sidecar contains foreign develop values that differ from the current catalog graph
- **THEN** the differences SHALL be shown in an explicit re-import preview
- **THEN** no difference SHALL be applied before confirmation and a current preflight check

#### Scenario: Report provenance survives import resume
- **WHEN** an import with foreign develop compatibility results is interrupted and resumed
- **THEN** the persisted import-job report SHALL retain the per-image source, mapping provenance, counts, and field issues
- **THEN** resuming SHALL NOT apply the foreign mapping a second time
