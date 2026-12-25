# Library Spec Changes

## ADDED Requirements

### Requirement: ICC Files in Backups

Backups SHALL contain the ICC files that settings, settings profiles, and export presets refer to.
Restoring the settings of a backup SHALL add those that are not on the computer, and SHALL NOT
replace any.

#### Scenario: New computer
- **WHEN** a user restores a backup with its settings on a computer without the ICC files
- **THEN** exports and soft proofs SHALL use the same profiles as before

#### Scenario: Current settings stay
- **WHEN** a user restores a backup without its settings
- **THEN** no ICC files SHALL be added

#### Scenario: Damaged ICC file
- **WHEN** an ICC file in the backup is damaged
- **THEN** it SHALL NOT be added, and the application SHALL name it
